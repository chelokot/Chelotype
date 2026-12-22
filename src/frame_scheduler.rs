use gtk::prelude::*;
use gtk::{gdk, glib};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FrameDemand {
    Idle,
    WakeIn(Duration),
    Continuous,
}

impl FrameDemand {
    pub fn sooner(self, other: Self) -> Self {
        match (self, other) {
            (Self::Continuous, _) | (_, Self::Continuous) => Self::Continuous,
            (Self::WakeIn(left), Self::WakeIn(right)) => Self::WakeIn(left.min(right)),
            (Self::Idle, demand) | (demand, Self::Idle) => demand,
        }
    }
}

type FrameHandler = Box<dyn Fn(&gdk::FrameClock) -> FrameDemand>;

#[derive(Default)]
struct SchedulerState {
    target: RefCell<Option<(glib::WeakRef<gtk::Widget>, FrameHandler)>>,
    ticking: Cell<bool>,
    requested: Cell<bool>,
    wakeup: RefCell<Option<glib::SourceId>>,
}

#[derive(Clone, Default)]
pub struct FrameScheduler(Rc<SchedulerState>);

impl FrameScheduler {
    pub fn attach(
        &self,
        widget: &impl IsA<gtk::Widget>,
        handler: impl Fn(&gdk::FrameClock) -> FrameDemand + 'static,
    ) {
        *self.0.target.borrow_mut() = Some((widget.as_ref().downgrade(), Box::new(handler)));
        self.request();
    }

    pub fn request(&self) {
        self.0.requested.set(true);
        if self.0.ticking.get() {
            return;
        }
        let Some(widget) = self
            .0
            .target
            .borrow()
            .as_ref()
            .and_then(|(widget, _)| widget.upgrade())
        else {
            return;
        };
        if let Some(wakeup) = self.0.wakeup.borrow_mut().take() {
            wakeup.remove();
        }
        self.0.ticking.set(true);
        let scheduler = self.clone();
        widget.add_tick_callback(move |_, clock| scheduler.tick(clock));
    }

    fn tick(&self, clock: &gdk::FrameClock) -> glib::ControlFlow {
        self.0.requested.set(false);
        let demand = self
            .0
            .target
            .borrow()
            .as_ref()
            .map_or(FrameDemand::Idle, |(_, handler)| handler(clock));
        if self.0.requested.get() || demand == FrameDemand::Continuous {
            return glib::ControlFlow::Continue;
        }
        self.0.ticking.set(false);
        if let FrameDemand::WakeIn(delay) = demand {
            let scheduler = self.clone();
            let wakeup = glib::timeout_add_local_once(delay, move || {
                scheduler.0.wakeup.borrow_mut().take();
                scheduler.request();
            });
            *self.0.wakeup.borrow_mut() = Some(wakeup);
        }
        glib::ControlFlow::Break
    }
}

#[derive(Clone, Default)]
pub struct FrameFlag {
    raised: Rc<Cell<bool>>,
    scheduler: FrameScheduler,
}

impl FrameFlag {
    pub fn new(scheduler: &FrameScheduler) -> Self {
        Self {
            raised: Rc::default(),
            scheduler: scheduler.clone(),
        }
    }

    pub fn raise(&self) {
        self.raised.set(true);
        self.scheduler.request();
    }

    pub fn take(&self) -> bool {
        self.raised.replace(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sooner_demand_wins() {
        let short = FrameDemand::WakeIn(Duration::from_millis(5));
        let long = FrameDemand::WakeIn(Duration::from_millis(50));
        assert_eq!(FrameDemand::Idle.sooner(long), long);
        assert_eq!(long.sooner(short), short);
        assert_eq!(
            short.sooner(FrameDemand::Continuous),
            FrameDemand::Continuous
        );
    }
}
