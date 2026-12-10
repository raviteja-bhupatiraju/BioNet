//! Host-side timed protocols (book-gap D5, CONTRACT A5): `SetParam` at exact steps by slicing `Step`.
//!
//! Timing rule: a step with time `at_ms` gets the stamp `k = step_at(at_ms, dt_ms)`. Its `SetParam` is sent while
//! the engine sits at step `k` (after frame `k`, before the update from k to k+1); frame `k` shows the old value,
//! frame `k + 1` is the first one computed with the new value. This is the engine's own stamping rule
//! (julia `ParamChange(sim.n)`, host `ReplayLog`).
//!
//! A `Step` after a backward `Seek` (or after a restart that resumed at an earlier checkpoint) branches the engine
//! and drops parameter changes stamped later; call `rewind` with the new step so those entries are sent again when
//! playback reaches them. Re-sending an entry at exactly the rewind step is harmless (SetParam is idempotent).
use crate::record::{step_at, ProtocolStep};
use bionet_proto::Command;

#[derive(Clone, Debug)]
pub struct ProtocolCursor {
    /// (stamp, command), stable-sorted by stamp (input order kept for equal stamps).
    entries: Vec<(u64, Command)>,
    next: usize,
}

impl ProtocolCursor {
    pub fn new(steps: &[ProtocolStep], dt_ms: f64) -> Self {
        let mut entries: Vec<(u64, Command)> = steps
            .iter()
            .map(|s| {
                let cmd = Command::SetParam { pop: s.target.clone(), name: s.name.clone(), value: s.value };
                (step_at(s.at_ms, dt_ms), cmd)
            })
            .collect();
        entries.sort_by_key(|e| e.0);
        ProtocolCursor { entries, next: 0 }
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// All stamps, sorted.
    pub fn stamps(&self) -> Vec<u64> {
        self.entries.iter().map(|e| e.0).collect()
    }

    /// Unsent commands with stamp <= `current_step`, in order; marks them sent.
    pub fn due(&mut self, current_step: u64) -> Vec<Command> {
        let mut out = Vec::new();
        while let Some((stamp, cmd)) = self.entries.get(self.next) {
            if *stamp > current_step {
                break;
            }
            out.push(cmd.clone());
            self.next += 1;
        }
        out
    }

    /// Stamp of the next unsent entry.
    pub fn next_stamp(&self) -> Option<u64> {
        self.entries.get(self.next).map(|e| e.0)
    }

    /// The next due entry becomes the first one with stamp >= `step`.
    pub fn rewind(&mut self, step: u64) {
        self.next = self.entries.iter().position(|e| e.0 >= step).unwrap_or(self.entries.len());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(at: f64, v: f64) -> ProtocolStep {
        ProtocolStep { at_ms: at, target: "exc".into(), name: "p".into(), value: v }
    }

    fn vals(cmds: &[Command]) -> Vec<f64> {
        cmds.iter()
            .map(|c| match c {
                Command::SetParam { value, .. } => *value,
                other => panic!("{other:?}"),
            })
            .collect()
    }

    #[test]
    fn due_in_stamp_order_with_ties() {
        let mut c = ProtocolCursor::new(&[st(20.0, 3.0), st(10.0, 1.0), st(10.0, 2.0), st(0.0, 0.5)], 1.0);
        assert_eq!(c.stamps(), vec![0, 10, 10, 20]);
        assert_eq!(vals(&c.due(0)), vec![0.5]);
        assert_eq!(c.next_stamp(), Some(10));
        assert!(c.due(9).is_empty());
        assert_eq!(vals(&c.due(10)), vec![1.0, 2.0]);
        assert!(c.due(10).is_empty());
        assert_eq!(vals(&c.due(100)), vec![3.0]);
        assert_eq!(c.next_stamp(), None);
    }

    #[test]
    fn stamps_use_dt() {
        let c = ProtocolCursor::new(&[st(100.0, 1.0), st(0.25, 1.0)], 0.1);
        assert_eq!(c.stamps(), vec![3, 1000]);
    }

    #[test]
    fn rewind_resends() {
        let mut c = ProtocolCursor::new(&[st(10.0, 1.0), st(20.0, 2.0), st(30.0, 3.0)], 1.0);
        assert_eq!(vals(&c.due(25)), vec![1.0, 2.0]);
        c.rewind(20);
        assert_eq!(c.next_stamp(), Some(20));
        assert_eq!(vals(&c.due(20)), vec![2.0]);
        c.rewind(15);
        assert_eq!(c.next_stamp(), Some(20));
        c.rewind(0);
        assert_eq!(vals(&c.due(10)), vec![1.0]);
        c.rewind(31);
        assert_eq!(c.next_stamp(), None);
        assert!(!c.is_empty());
        assert!(ProtocolCursor::new(&[], 1.0).is_empty());
    }
}
