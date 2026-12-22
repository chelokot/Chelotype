use crate::selection::SelectionRange;
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Copy)]
enum Step {
    Older,
    Newer,
}

#[derive(Default)]
struct Matches {
    ranges: Vec<SelectionRange>,
    current: Option<usize>,
}

impl Matches {
    fn update(&mut self, ranges: Vec<SelectionRange>) {
        let anchor = self
            .range()
            .map(|range| (range.start.row, range.start.column));
        self.current = ranges.len().checked_sub(1).map(|newest| {
            let not_newer = ranges.partition_point(|range| {
                anchor.is_none_or(|anchor| (range.start.row, range.start.column) <= anchor)
            });
            not_newer.saturating_sub(1).min(newest)
        });
        self.ranges = ranges;
    }

    fn step(&mut self, step: Step) {
        let count = self.ranges.len();
        self.current = self.current.map(|current| match step {
            Step::Older => (current + count - 1) % count,
            Step::Newer => (current + 1) % count,
        });
    }

    fn range(&self) -> Option<SelectionRange> {
        self.current.map(|current| self.ranges[current])
    }

    fn status(&self) -> String {
        match self.current {
            Some(current) => format!("{} of {}", current + 1, self.ranges.len()),
            None => "No results".to_owned(),
        }
    }
}

type SearchHistory = dyn Fn(&str) -> Vec<SelectionRange>;

#[derive(Clone)]
pub struct SearchBar {
    root: gtk::Box,
    entry: gtk::SearchEntry,
    status: gtk::Label,
    focus: gtk::EventControllerFocus,
    matches: Rc<RefCell<Matches>>,
    search: Rc<SearchHistory>,
    show: Rc<dyn Fn(Option<SelectionRange>)>,
    closed: Rc<dyn Fn()>,
}

impl SearchBar {
    pub fn new(
        search: impl Fn(&str) -> Vec<SelectionRange> + 'static,
        show: impl Fn(Option<SelectionRange>) + 'static,
        closed: impl Fn() + 'static,
    ) -> Self {
        let entry = gtk::SearchEntry::builder()
            .placeholder_text("Find in history")
            .width_chars(24)
            .build();
        let status = gtk::Label::builder()
            .width_chars(12)
            .css_classes(["dim-label", "numeric"])
            .build();
        let button = |icon: &str, tooltip: &str| {
            gtk::Button::builder()
                .icon_name(icon)
                .tooltip_text(tooltip)
                .css_classes(["flat"])
                .focus_on_click(false)
                .build()
        };
        let older = button("go-up-symbolic", "Older match (Enter)");
        let newer = button("go-down-symbolic", "Newer match (Shift+Enter)");
        let root = gtk::Box::builder()
            .spacing(6)
            .css_classes(["toolbar", "osd"])
            .halign(gtk::Align::End)
            .valign(gtk::Align::Start)
            .margin_top(12)
            .margin_end(12)
            .visible(false)
            .build();
        root.append(&entry);
        root.append(&status);
        root.append(&older);
        root.append(&newer);
        let focus = gtk::EventControllerFocus::new();
        root.add_controller(focus.clone());

        let bar = Self {
            root,
            entry,
            status,
            focus,
            matches: Rc::default(),
            search: Rc::new(search),
            show: Rc::new(show),
            closed: Rc::new(closed),
        };
        for (button, step) in [(older, Step::Older), (newer, Step::Newer)] {
            let bar = bar.clone();
            button.connect_clicked(move |_| bar.step(step));
        }
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        keys.connect_key_pressed({
            let bar = bar.clone();
            move |_, key, _, state| {
                if !matches!(key, gtk::gdk::Key::Return | gtk::gdk::Key::KP_Enter) {
                    return gtk::glib::Propagation::Proceed;
                }
                bar.step(if state.contains(gtk::gdk::ModifierType::SHIFT_MASK) {
                    Step::Newer
                } else {
                    Step::Older
                });
                gtk::glib::Propagation::Stop
            }
        });
        bar.entry.add_controller(keys);
        bar.entry.connect_changed({
            let bar = bar.clone();
            move |_| {
                bar.find();
                bar.present();
            }
        });
        bar.entry.connect_stop_search({
            let bar = bar.clone();
            move |_| bar.close()
        });
        bar
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    pub fn focus_controller(&self) -> &gtk::EventControllerFocus {
        &self.focus
    }

    pub fn open(&self) {
        *self.matches.borrow_mut() = Matches::default();
        self.root.set_visible(true);
        self.entry.grab_focus();
        self.entry.select_region(0, -1);
        self.find();
        self.present();
    }

    pub fn close(&self) {
        if self.root.is_visible() {
            self.root.set_visible(false);
            (self.closed)();
        }
    }

    fn step(&self, step: Step) {
        self.find();
        self.matches.borrow_mut().step(step);
        self.present();
    }

    fn find(&self) {
        let ranges = (self.search)(&self.entry.text());
        self.matches.borrow_mut().update(ranges);
    }

    fn present(&self) {
        let matches = self.matches.borrow();
        let searching = !self.entry.text().is_empty();
        self.status.set_label(&if searching {
            matches.status()
        } else {
            String::new()
        });
        (self.show)(matches.range());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::selection::GridPoint;

    fn ranges(rows: &[usize]) -> Vec<SelectionRange> {
        rows.iter()
            .map(|row| {
                let start = GridPoint {
                    row: *row,
                    column: 0,
                };
                SelectionRange::new(start, start.next_cell())
            })
            .collect()
    }

    fn current_row(matches: &Matches) -> Option<usize> {
        matches.range().map(|range| range.start.row)
    }

    #[test]
    fn starts_at_the_newest_match_and_wraps_around() {
        let mut matches = Matches::default();
        matches.update(ranges(&[2, 5, 9]));
        assert_eq!(matches.status(), "3 of 3");
        matches.step(Step::Older);
        assert_eq!(current_row(&matches), Some(5));
        matches.step(Step::Newer);
        matches.step(Step::Newer);
        assert_eq!(current_row(&matches), Some(2));
        matches.step(Step::Older);
        assert_eq!(current_row(&matches), Some(9));
    }

    #[test]
    fn stays_near_the_current_match_while_the_query_or_history_changes() {
        let mut matches = Matches::default();
        matches.update(ranges(&[2, 5, 9]));
        matches.step(Step::Older);
        matches.update(ranges(&[2, 5, 9, 12]));
        assert_eq!(current_row(&matches), Some(5));
        matches.update(ranges(&[2, 9]));
        assert_eq!(current_row(&matches), Some(2));
        matches.update(ranges(&[7, 9]));
        assert_eq!(current_row(&matches), Some(7));
        matches.update(Vec::new());
        assert_eq!(matches.status(), "No results");
        matches.step(Step::Older);
        assert_eq!(current_row(&matches), None);
    }
}
