use std::collections::VecDeque;
use std::io::{Error, ErrorKind, Result};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

const READ_CHUNK_BYTES: usize = 64 * 1024;
const INCOMING_LIMIT_BYTES: usize = 1024 * 1024;

#[derive(Clone)]
pub struct EventSignal(Arc<OwnedFd>);

impl EventSignal {
    pub fn new() -> Result<Self> {
        let fd = unsafe { libc::eventfd(0, libc::EFD_CLOEXEC | libc::EFD_NONBLOCK) };
        if fd < 0 {
            return Err(Error::last_os_error());
        }
        Ok(Self(Arc::new(unsafe { OwnedFd::from_raw_fd(fd) })))
    }

    pub fn raise(&self) {
        let value = 1u64;
        unsafe {
            libc::write(
                self.as_raw_fd(),
                (&raw const value).cast(),
                size_of::<u64>(),
            );
        }
    }

    pub fn clear(&self) {
        let mut value = 0u64;
        unsafe {
            libc::read(self.as_raw_fd(), (&raw mut value).cast(), size_of::<u64>());
        }
    }
}

impl AsRawFd for EventSignal {
    fn as_raw_fd(&self) -> RawFd {
        self.0.as_raw_fd()
    }
}

#[derive(Default)]
struct Transfer {
    incoming: Vec<u8>,
    outgoing: VecDeque<u8>,
    closed: bool,
    shutdown: bool,
}

pub struct PtyIo {
    master: Arc<OwnedFd>,
    transfer: Arc<Mutex<Transfer>>,
    wake: EventSignal,
    thread: Option<JoinHandle<()>>,
}

impl PtyIo {
    pub fn start(master: RawFd, output_ready: EventSignal) -> Result<Self> {
        let master = duplicate_nonblocking(master)?;
        let transfer = Arc::new(Mutex::new(Transfer::default()));
        let wake = EventSignal::new()?;
        let thread = std::thread::Builder::new().name("pty-io".into()).spawn({
            let master = master.clone();
            let transfer = transfer.clone();
            let wake = wake.clone();
            move || run(&master, &transfer, &wake, &output_ready)
        })?;
        Ok(Self {
            master,
            transfer,
            wake,
            thread: Some(thread),
        })
    }

    pub fn write(&self, data: &[u8]) -> Result<()> {
        let mut transfer = self.transfer.lock().expect("pty transfer");
        if transfer.closed || transfer.shutdown {
            return Err(ErrorKind::BrokenPipe.into());
        }
        let written = if transfer.outgoing.is_empty() {
            write_available(&self.master, data)?
        } else {
            0
        };
        if written < data.len() {
            transfer.outgoing.extend(&data[written..]);
            self.wake.raise();
        }
        Ok(())
    }

    pub fn take_incoming(&self, buffer: &mut Vec<u8>) {
        buffer.clear();
        let mut transfer = self.transfer.lock().expect("pty transfer");
        let reader_paused = transfer.incoming.len() >= INCOMING_LIMIT_BYTES;
        std::mem::swap(&mut transfer.incoming, buffer);
        if reader_paused {
            self.wake.raise();
        }
    }

    pub fn shutdown(&mut self) {
        self.transfer.lock().expect("pty transfer").shutdown = true;
        self.wake.raise();
        if let Some(thread) = self.thread.take() {
            thread.join().expect("pty io thread");
        }
    }
}

fn run(
    master: &OwnedFd,
    transfer: &Mutex<Transfer>,
    wake: &EventSignal,
    output_ready: &EventSignal,
) {
    let mut chunk = vec![0; READ_CHUNK_BYTES];
    loop {
        let (reading, writing) = {
            let transfer = transfer.lock().expect("pty transfer");
            if transfer.shutdown {
                return;
            }
            (
                transfer.incoming.len() < INCOMING_LIMIT_BYTES,
                !transfer.outgoing.is_empty(),
            )
        };
        let mut poll_fds = [
            libc::pollfd {
                fd: wake.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: if reading || writing {
                    master.as_raw_fd()
                } else {
                    -1
                },
                events: if reading { libc::POLLIN } else { 0 }
                    | if writing { libc::POLLOUT } else { 0 },
                revents: 0,
            },
        ];
        let ready =
            unsafe { libc::poll(poll_fds.as_mut_ptr(), poll_fds.len() as libc::nfds_t, -1) };
        if ready < 0 && Error::last_os_error().kind() != ErrorKind::Interrupted {
            break;
        }
        if poll_fds[0].revents != 0 {
            wake.clear();
        }
        let events = poll_fds[1].revents;
        if events & libc::POLLOUT != 0 && flush_outgoing(master, transfer).is_err() {
            break;
        }
        if reading && events & (libc::POLLIN | libc::POLLHUP | libc::POLLERR) != 0 {
            match read_available(master, &mut chunk) {
                Ok(0) => {}
                Ok(length) => {
                    let mut transfer = transfer.lock().expect("pty transfer");
                    let first = transfer.incoming.is_empty();
                    transfer.incoming.extend_from_slice(&chunk[..length]);
                    drop(transfer);
                    if first {
                        output_ready.raise();
                    }
                }
                Err(_) => break,
            }
        }
    }
    transfer.lock().expect("pty transfer").closed = true;
    output_ready.raise();
}

fn flush_outgoing(master: &OwnedFd, transfer: &Mutex<Transfer>) -> Result<()> {
    let mut transfer = transfer.lock().expect("pty transfer");
    let written = write_available(master, transfer.outgoing.as_slices().0)?;
    transfer.outgoing.drain(..written);
    Ok(())
}

fn duplicate_nonblocking(fd: RawFd) -> Result<Arc<OwnedFd>> {
    let duplicate = unsafe { libc::fcntl(fd, libc::F_DUPFD_CLOEXEC, 0) };
    if duplicate < 0 {
        return Err(Error::last_os_error());
    }
    let duplicate = unsafe { OwnedFd::from_raw_fd(duplicate) };
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
    if flags < 0 || unsafe { libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) } < 0 {
        return Err(Error::last_os_error());
    }
    Ok(Arc::new(duplicate))
}

fn write_available(master: &OwnedFd, data: &[u8]) -> Result<usize> {
    let mut written = 0;
    while written < data.len() {
        let remaining = &data[written..];
        let result = unsafe {
            libc::write(
                master.as_raw_fd(),
                remaining.as_ptr().cast(),
                remaining.len(),
            )
        };
        match transferred(result)? {
            Some(0) | None => break,
            Some(length) => written += length,
        }
    }
    Ok(written)
}

fn read_available(master: &OwnedFd, chunk: &mut [u8]) -> Result<usize> {
    let mut filled = 0;
    while filled < chunk.len() {
        let free = &mut chunk[filled..];
        let result =
            unsafe { libc::read(master.as_raw_fd(), free.as_mut_ptr().cast(), free.len()) };
        match transferred(result) {
            Ok(Some(0)) if filled == 0 => return Err(ErrorKind::UnexpectedEof.into()),
            Ok(Some(0) | None) => break,
            Ok(Some(length)) => filled += length,
            Err(error) if filled == 0 => return Err(error),
            Err(_) => break,
        }
    }
    Ok(filled)
}

fn transferred(result: isize) -> Result<Option<usize>> {
    if let Ok(length) = usize::try_from(result) {
        return Ok(Some(length));
    }
    let error = Error::last_os_error();
    match error.kind() {
        ErrorKind::WouldBlock | ErrorKind::Interrupted => Ok(None),
        _ => Err(error),
    }
}
