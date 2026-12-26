//! Undo and redo. After every finished action the program compares the settings and the photo list
//! with the last known state; when something differs, the old state becomes one step back. Whoever
//! changes something therefore needs no undo code of their own.

use crate::model::{Item, ItemStatus, JobSettings};
use crate::presets::Preset;

/// Most steps back.
const MAX_STEPS: usize = 100;
/// Most photos remembered in all steps together, so huge lists don't fill the memory.
const MAX_PHOTOS: usize = 100_000;

#[derive(Clone)]
pub struct State {
    pub job: JobSettings,
    pub presets: Vec<Preset>,
    pub items: Vec<Item>,
}

impl State {
    /// Only what a person changes counts; loading and printing are no steps.
    fn same(&self, job: &JobSettings, presets: &[Preset], items: &[Item]) -> bool {
        self.job == *job
            && self.presets == presets
            && self.items.len() == items.len()
            && self.items.iter().zip(items).all(|(a, b)| a.id == b.id && a.checked == b.checked && a.fine == b.fine && a.own == b.own)
    }

    fn equals(&self, o: &State) -> bool {
        self.same(&o.job, &o.presets, &o.items)
    }

    /// The list of this state. Photos still in the list keep what is known about them by now
    /// (size, whether they were printed); photos removed since then come back.
    pub fn items_with(&self, live: &[Item]) -> Vec<Item> {
        let by_id: std::collections::HashMap<u64, &Item> = live.iter().map(|i| (i.id, i)).collect();
        self.items
            .iter()
            .map(|old| match by_id.get(&old.id) {
                Some(now) => Item { checked: old.checked, own: old.own.clone(), fine: old.fine, ..(*now).clone() },
                None => {
                    let status = if old.status == ItemStatus::Printing { ItemStatus::Waiting } else { old.status };
                    Item { selected: false, status, ..old.clone() }
                }
            })
            .collect()
    }
}

pub struct History {
    last: State,
    undo: Vec<State>,
    redo: Vec<State>,
}

impl History {
    pub fn new(job: &JobSettings, presets: &[Preset]) -> Self {
        Self { last: State { job: job.clone(), presets: presets.to_vec(), items: Vec::new() }, undo: Vec::new(), redo: Vec::new() }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Remember a finished action. False when there was none.
    pub fn note(&mut self, job: &JobSettings, presets: &[Preset], items: &[Item]) -> bool {
        if self.last.same(job, presets, items) {
            return false;
        }
        let now = State { job: job.clone(), presets: presets.to_vec(), items: items.to_vec() };
        self.undo.push(std::mem::replace(&mut self.last, now));
        self.redo.clear();
        let mut photos = 0;
        let keep = self.undo.iter().rev().take(MAX_STEPS).take_while(|s| { photos += s.items.len(); photos <= MAX_PHOTOS }).count();
        // The latest step is always kept.
        self.undo.drain(..self.undo.len() - keep.max(1));
        true
    }

    pub fn undo(&mut self) -> Option<&State> {
        let s = self.undo.pop()?;
        self.redo.push(std::mem::replace(&mut self.last, s));
        Some(&self.last)
    }

    pub fn redo(&mut self) -> Option<&State> {
        let s = self.redo.pop()?;
        self.undo.push(std::mem::replace(&mut self.last, s));
        Some(&self.last)
    }

    /// Photos that were printed and taken off the list are gone for good: a print can't be undone,
    /// and bringing them back would only print them twice.
    pub fn forget(&mut self, gone: &[u64]) {
        if gone.is_empty() {
            return;
        }
        let gone: std::collections::HashSet<u64> = gone.iter().copied().collect();
        for s in self.undo.iter_mut().chain(&mut self.redo).chain([&mut self.last]) {
            s.items.retain(|i| !gone.contains(&i.id));
        }
        for list in [&mut self.undo, &mut self.redo] {
            list.dedup_by(|a, b| a.equals(b));
            while list.last().is_some_and(|s| s.equals(&self.last)) {
                list.pop();
            }
        }
    }

    /// A photo that could not be opened is unticked by the program, not by the person.
    pub fn unticked(&mut self, id: u64) {
        if let Some(i) = self.last.items.iter_mut().find(|i| i.id == id) {
            i.checked = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct App {
        h: History,
        job: JobSettings,
        items: Vec<Item>,
    }

    impl App {
        fn new(names: &[&str]) -> App {
            let job = JobSettings::default();
            let mut a = App { h: History::new(&job, &[]), job, items: names.iter().map(|n| Item::new(n.into())).collect() };
            a.note();
            a
        }
        fn note(&mut self) {
            self.h.note(&self.job, &[], &self.items);
        }
        fn go(&mut self, back: bool) -> bool {
            let s = if back { self.h.undo() } else { self.h.redo() };
            let Some(s) = s else { return false };
            self.items = s.items_with(&self.items);
            self.job = s.job.clone();
            self.note(); // the next picture must not count as a new step
            true
        }
        fn names(&self) -> String {
            self.items.iter().map(|i| i.name.as_str()).collect()
        }
    }

    #[test]
    fn back_and_forth() {
        let mut a = App::new(&["a", "b", "c"]);
        a.items.remove(1);
        a.note();
        a.job.cols = 2;
        a.note();
        a.note(); // nothing happened: no step
        a.items[0].fine = Some((0.2, 0.5));
        a.note();
        assert!(a.go(true));
        assert_eq!((a.items[0].fine, a.job.cols), (None, 2));
        assert!(a.go(true));
        assert_eq!((a.names().as_str(), a.job.cols), ("ac", 1));
        assert!(a.go(true));
        assert_eq!(a.names(), "abc", "removed photo is back in its place");
        assert!(a.go(false) && a.go(false) && a.go(false));
        assert_eq!((a.names().as_str(), a.items[0].fine, a.job.cols), ("ac", Some((0.2, 0.5)), 2));
        assert!(!a.go(false));
        a.go(true);
        a.job.rows = 3;
        a.note();
        assert!(!a.h.can_redo(), "a new action ends the way forward");
    }

    #[test]
    fn loading_and_printing_are_no_steps() {
        let mut a = App::new(&["a", "b"]);
        a.items[0].px = (100, 50);
        a.items[0].status = ItemStatus::Printed;
        a.items[1].selected = true;
        a.note();
        a.job.cols = 3;
        a.note();
        assert!(a.go(true));
        assert_eq!((a.items[0].px, a.items[0].status), ((100, 50), ItemStatus::Printed), "still known after undo");
        assert_eq!(a.items.len(), 2);
    }

    #[test]
    fn printed_photos_do_not_come_back() {
        let mut a = App::new(&["a", "b", "c"]);
        a.items.remove(2);
        a.note();
        let gone = a.items.remove(0).id;
        a.h.forget(&[gone]);
        a.note();
        assert_eq!(a.names(), "b");
        assert!(a.go(true));
        assert_eq!(a.names(), "bc", "removed by hand: back, printed: gone");
        while a.go(true) {}
        assert!(!a.names().contains('a'));
    }

    #[test]
    fn memory_stays_bounded() {
        let mut a = App::new(&[]);
        for i in 0..MAX_STEPS as i32 * 3 {
            a.job.photo.look.brightness = i;
            a.note();
        }
        assert_eq!(a.h.undo.len(), MAX_STEPS);
        a.items = vec![Item::new("x".into()); MAX_PHOTOS + 1];
        a.note();
        a.items[0].checked = false;
        a.note();
        assert_eq!(a.h.undo.len(), 1, "only the latest step of a huge list");
    }

    #[test]
    fn unreadable_photos_are_no_step() {
        let mut a = App::new(&["a"]);
        while a.go(true) {}
        a.go(false);
        a.items[0].checked = false;
        a.h.unticked(a.items[0].id);
        assert!(a.h.last.same(&a.job, &[], &a.items));
    }
}
