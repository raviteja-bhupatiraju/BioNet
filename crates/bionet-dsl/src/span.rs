//! Source spans: byte offsets plus the 1-based line/column of the start.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub line: u32,
    pub col: u32,
}

impl Span {
    /// Start/line/col of `self`, end of `other`.
    pub fn join(self, other: Span) -> Span {
        Span { start: self.start, end: other.end.max(self.start), line: self.line, col: self.col }
    }
}
