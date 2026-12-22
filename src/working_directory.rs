use gtk::glib;

#[derive(Debug, Default)]
pub struct WorkingDirectory {
    launched_host: Option<String>,
    path: Option<String>,
}

impl WorkingDirectory {
    pub fn report(&mut self, uri: &str) {
        self.path = glib::filename_from_uri(uri).ok().and_then(|(path, host)| {
            let host = host.map(String::from).unwrap_or_default();
            let is_launched_host = *self.launched_host.get_or_insert_with(|| host.clone()) == host;
            is_launched_host
                .then(|| path.into_os_string().into_string().ok())
                .flatten()
        });
    }

    pub fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_launched_shell_and_ignores_remote_hosts() {
        let mut directory = WorkingDirectory::default();
        assert_eq!(directory.path(), None);

        directory.report("file://laptop/home/dev/My%20Project");
        assert_eq!(directory.path(), Some("/home/dev/My Project"));

        directory.report("file://remote-server/srv/app");
        assert_eq!(directory.path(), None);

        directory.report("file://laptop/tmp");
        assert_eq!(directory.path(), Some("/tmp"));
    }
}
