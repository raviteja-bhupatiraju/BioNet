//! Stable UI-local ids. Monotonic from 1, never reused within a session.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PopId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProjId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NeuronRef {
    pub pop: PopId,
    pub index: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SelItem {
    Pop(PopId),
    Proj(ProjId),
}

#[derive(Clone, Debug, Default)]
pub struct IdAllocator {
    next_pop: u32,
    next_proj: u32,
}

impl IdAllocator {
    pub fn new() -> Self {
        IdAllocator { next_pop: 1, next_proj: 1 }
    }
    /// Each counter becomes the max of both (so ids are never reused after an undo).
    pub fn max_with(&mut self, other: &IdAllocator) {
        self.next_pop = self.next_pop.max(other.next_pop);
        self.next_proj = self.next_proj.max(other.next_proj);
    }
    pub fn pop(&mut self) -> PopId {
        if self.next_pop == 0 {
            self.next_pop = 1;
        }
        let id = PopId(self.next_pop);
        self.next_pop += 1;
        id
    }
    pub fn proj(&mut self) -> ProjId {
        if self.next_proj == 0 {
            self.next_proj = 1;
        }
        let id = ProjId(self.next_proj);
        self.next_proj += 1;
        id
    }
}

fn parse_prefixed(s: &str, prefix: char) -> Option<u32> {
    let rest = s.strip_prefix(prefix)?;
    if rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    rest.parse().ok()
}

impl PopId {
    pub fn engine_id(self) -> String {
        format!("p{}", self.0)
    }
    pub fn from_engine(s: &str) -> Option<PopId> {
        parse_prefixed(s, 'p').map(PopId)
    }
    pub fn egui_id(self) -> egui::Id {
        egui::Id::unique(("pop", self.0))
    }
}

impl ProjId {
    pub fn engine_id(self) -> String {
        format!("j{}", self.0)
    }
    pub fn from_engine(s: &str) -> Option<ProjId> {
        parse_prefixed(s, 'j').map(ProjId)
    }
    pub fn egui_id(self) -> egui::Id {
        egui::Id::unique(("proj", self.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alloc_monotonic() {
        let mut a = IdAllocator::new();
        assert_eq!(a.pop(), PopId(1));
        assert_eq!(a.pop(), PopId(2));
        assert_eq!(a.pop(), PopId(3));
        assert_eq!(a.proj(), ProjId(1));
    }

    #[test]
    fn engine_roundtrip() {
        assert_eq!(PopId(12).engine_id(), "p12");
        assert_eq!(PopId::from_engine("p12"), Some(PopId(12)));
        assert_eq!(PopId::from_engine("j3"), None);
        assert_eq!(PopId::from_engine("px"), None);
        assert_eq!(PopId::from_engine(""), None);
        assert_eq!(ProjId::from_engine("j3"), Some(ProjId(3)));
    }
}
