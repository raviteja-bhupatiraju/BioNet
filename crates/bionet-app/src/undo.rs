//! App-local snapshot undo over `NetworkModel`.
use crate::ids::{PopId, ProjId};
use crate::model::NetworkModel;

pub const UNDO_MAX: usize = 200;

#[derive(Clone, Debug, PartialEq)]
pub enum UndoKey {
    Param(PopId, String),
    ProjParam(ProjId, String),
    Weight(ProjId),
    Delay(ProjId),
    Size(PopId),
    Rename(PopId),
    Dt,
    LessonControl(String, String),
}

#[derive(Clone, Debug)]
pub struct UndoEntry {
    pub label: String,
    pub model: NetworkModel,
}

#[derive(Clone, Debug, Default)]
pub struct UndoStack {
    past: Vec<UndoEntry>,
    future: Vec<UndoEntry>,
    last_key: Option<UndoKey>,
    sealed: bool,
    /// Bumps on every record, undo and redo; documents compare it with the revision they were saved at.
    pub rev: u64,
}

impl UndoStack {
    /// Call BEFORE mutating, with the model as it is now. If !sealed and key.is_some() and key == last_key,
    /// nothing is pushed (coalesced); else push the snapshot, clear the future, drop the oldest entry beyond
    /// UNDO_MAX. Then last_key = key, sealed = false, rev += 1.
    pub fn record(&mut self, label: &str, key: Option<UndoKey>, before: &NetworkModel) {
        let coalesce = !self.sealed && key.is_some() && key == self.last_key;
        if !coalesce {
            self.past.push(UndoEntry { label: label.to_string(), model: before.clone() });
            self.future.clear();
            if self.past.len() > UNDO_MAX {
                self.past.remove(0);
            }
        }
        self.last_key = key;
        self.sealed = false;
        self.rev += 1;
    }

    pub fn seal(&mut self) {
        self.sealed = true;
    }

    /// Swap the current model with the newest past entry. Returns the undone label.
    pub fn undo(&mut self, current: &mut NetworkModel) -> Option<String> {
        let e = self.past.pop()?;
        self.future.push(UndoEntry { label: e.label.clone(), model: current.clone() });
        Self::swap_in(current, e.model);
        self.sealed = true;
        self.rev += 1;
        Some(e.label)
    }

    pub fn redo(&mut self, current: &mut NetworkModel) -> Option<String> {
        let e = self.future.pop()?;
        self.past.push(UndoEntry { label: e.label.clone(), model: current.clone() });
        Self::swap_in(current, e.model);
        self.sealed = true;
        self.rev += 1;
        Some(e.label)
    }

    fn swap_in(current: &mut NetworkModel, mut m: NetworkModel) {
        m.alloc.max_with(&current.alloc);
        *current = m;
    }

    pub fn clear(&mut self) {
        self.past.clear();
        self.future.clear();
        self.last_key = None;
        self.sealed = false;
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
    pub fn undo_len(&self) -> usize {
        self.past.len()
    }
    pub fn undo_label(&self) -> Option<&str> {
        self.past.last().map(|e| e.label.as_str())
    }
    pub fn redo_label(&self) -> Option<&str> {
        self.future.last().map(|e| e.label.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Catalog;

    #[test]
    fn record_and_undo() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::demo(&c);
        let mut u = UndoStack::default();
        u.record("Change tau_m", None, &m);
        m.set_param(PopId(2), "tau_m", 33.0);
        assert_eq!(u.undo_label(), Some("Change tau_m"));
        assert_eq!(u.undo(&mut m).as_deref(), Some("Change tau_m"));
        assert_eq!(m.param(PopId(2), "tau_m"), Some(20.0));
        assert_eq!(u.redo_label(), Some("Change tau_m"));
        assert_eq!(u.redo(&mut m).as_deref(), Some("Change tau_m"));
        assert_eq!(m.param(PopId(2), "tau_m"), Some(33.0));
        assert!(!u.can_redo() && u.can_undo());
    }

    #[test]
    fn coalesce_same_key() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let mut u = UndoStack::default();
        let k = || Some(UndoKey::Param(PopId(2), "tau_m".into()));
        for _ in 0..3 {
            u.record("x", k(), &m);
        }
        assert_eq!(u.undo_len(), 1);
        u.seal();
        u.record("x", k(), &m);
        assert_eq!(u.undo_len(), 2);
    }

    #[test]
    fn different_key_pushes() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let mut u = UndoStack::default();
        u.record("a", Some(UndoKey::Param(PopId(2), "tau_m".into())), &m);
        u.record("b", Some(UndoKey::Param(PopId(2), "c_m".into())), &m);
        u.record("c", None, &m);
        u.record("d", None, &m);
        assert_eq!(u.undo_len(), 4);
    }

    #[test]
    fn cap_200() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let mut u = UndoStack::default();
        for _ in 0..205 {
            u.record("x", None, &m);
        }
        assert_eq!(u.undo_len(), UNDO_MAX);
    }

    #[test]
    fn ids_never_reused() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::demo(&c);
        let mut u = UndoStack::default();
        u.record("Add", None, &m);
        let p = m.add_pop(&c, "bionet.lif", egui::pos2(0.0, 0.0)).unwrap();
        assert_eq!(p, PopId(4));
        u.undo(&mut m);
        let p = m.add_pop(&c, "bionet.lif", egui::pos2(0.0, 0.0)).unwrap();
        assert_eq!(p, PopId(5));
    }
}
