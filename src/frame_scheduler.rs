use gtk::prelude::*;
use gtk::{gdk, glib};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

const OUTPUT_TO_FRAME_TIME_RATIO: u32 = 4;
const MIN_OUTPUT_PER_FRAME: Duration = Duration::from_millis(16);
const MAX_OUTPUT_PER_FRAME: Duration = Duration::from_millis(60);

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

#[derive(Default)]
pub struct OutputPacer {
    unseen: bool,
    parsed: Duration,
    frame_requested_at: Option<Instant>,
    frame_cost: Duration,
}

impl OutputPacer {
    pub fn frame_due(
        &mut self,
        slice: std::ops::Range<Instant>,
        activity: crate::workspace::OutputActivity,
    ) -> bool {
        if let Some(requested_at) = self.frame_requested_at.take() {
            self.frame_cost = slice.start.saturating_duration_since(requested_at);
        }
        self.unseen |= activity.visible;
        self.parsed += slice.end - slice.start;
        let output_per_frame = (self.frame_cost * OUTPUT_TO_FRAME_TIME_RATIO)
            .clamp(MIN_OUTPUT_PER_FRAME, MAX_OUTPUT_PER_FRAME);
        if !self.unseen || (activity.pending && self.parsed < output_per_frame) {
            return false;
        }
        *self = Self {
            frame_requested_at: activity.pending.then_some(slice.end),
            frame_cost: self.frame_cost,
            ..Self::default()
        };
        true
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
    use crate::workspace::OutputActivity;

    const FLOOD: OutputActivity = OutputActivity {
        visible: true,
        pending: true,
    };
    const SETTLED: OutputActivity = OutputActivity {
        visible: true,
        pending: false,
    };

    #[test]
    fn settled_output_is_drawn_immediately_and_hidden_output_never() {
        let now = Instant::now();
        let mut pacer = OutputPacer::default();
        assert!(pacer.frame_due(now..now, SETTLED));
        assert!(!pacer.frame_due(now..now, OutputActivity::default()));
    }

    #[test]
    fn floods_spend_most_time_on_output_even_when_frames_are_slow() {
        let slice = Duration::from_millis(4);
        for frame_cost in [1, 10, 30].map(Duration::from_millis) {
            let mut pacer = OutputPacer::default();
            let mut now = Instant::now();
            let (mut parsing, mut drawing) = (Duration::ZERO, Duration::ZERO);
            while parsing < Duration::from_secs(2) {
                let due = pacer.frame_due(now..now + slice, FLOOD);
                now += slice;
                parsing += slice;
                if due {
                    now += frame_cost;
                    drawing += frame_cost;
                }
            }
            assert!(!drawing.is_zero());
            assert!(parsing >= drawing * 19 / 10, "{parsing:?} {drawing:?}");
        }
    }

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
