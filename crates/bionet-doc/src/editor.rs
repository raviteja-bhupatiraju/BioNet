//! Editor: owns a document plus the undo/redo log.
use crate::{catalog::Catalog, command::Command, error::DocError, model::Document};

/// Maximum undo entries kept.
pub const MAX_UNDO: usize = 10_000;

/// Result of `Editor::execute`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// New log entry.
    Applied,
    /// Merged into the previous log entry.
    Merged,
    /// Command changed nothing; not logged.
    NoOp,
}

#[derive(Clone, Debug)]
struct LogEntry {
    forward: Command,
    inverse: Command,
}

/// Document plus command log.
#[derive(Clone, Debug)]
pub struct Editor {
    doc: Document,
    undo: Vec<LogEntry>,
    redo: Vec<LogEntry>,
    sealed: bool,
}

impl Editor {
    /// Wraps a document; the first command never merges.
    pub fn new(doc: Document) -> Self {
        Editor { doc, undo: Vec::new(), redo: Vec::new(), sealed: true }
    }

    /// The document.
    pub fn doc(&self) -> &Document {
        &self.doc
    }

    /// Consumes the editor, returning the document.
    pub fn into_document(self) -> Document {
        self.doc
    }

    /// Content hash of the document.
    pub fn hash(&self) -> String {
        self.doc.content_hash()
    }

    /// Applies a command and logs it.
    pub fn execute(&mut self, cmd: Command, cat: &Catalog) -> Result<Outcome, DocError> {
        let inverse = cmd.apply(&mut self.doc, cat)?;
        if inverse == cmd {
            return Ok(Outcome::NoOp);
        }
        self.redo.clear();
        let key = cmd.merge_key();
        let mergeable = !self.sealed
            && key.is_some()
            && self.undo.last().is_some_and(|l| l.forward.merge_key() == key);
        let outcome = if mergeable {
            if let Some(last) = self.undo.last_mut() {
                last.forward = cmd;
            }
            Outcome::Merged
        } else {
            self.undo.push(LogEntry { forward: cmd, inverse });
            if self.undo.len() > MAX_UNDO {
                self.undo.remove(0);
            }
            Outcome::Applied
        };
        self.sealed = false;
        Ok(outcome)
    }

    /// Undoes the last entry; `Ok(false)` if there is nothing to undo.
    pub fn undo(&mut self, cat: &Catalog) -> Result<bool, DocError> {
        let Some(e) = self.undo.pop() else {
            return Ok(false);
        };
        match e.inverse.apply(&mut self.doc, cat) {
            Err(x) => {
                self.undo.push(e);
                Err(x)
            }
            Ok(_) => {
                self.redo.push(e);
                self.sealed = true;
                Ok(true)
            }
        }
    }

    /// Redoes the last undone entry; `Ok(false)` if there is nothing to redo.
    pub fn redo(&mut self, cat: &Catalog) -> Result<bool, DocError> {
        let Some(e) = self.redo.pop() else {
            return Ok(false);
        };
        match e.forward.apply(&mut self.doc, cat) {
            Err(x) => {
                self.redo.push(e);
                Err(x)
            }
            Ok(new_inv) => {
                self.undo.push(LogEntry { forward: e.forward, inverse: new_inv });
                self.sealed = true;
                Ok(true)
            }
        }
    }

    /// Stops the next command from merging into the previous one.
    pub fn seal(&mut self) {
        self.sealed = true;
    }

    /// True if there is something to undo.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// True if there is something to redo.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Number of undo entries.
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    /// Number of redo entries.
    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }

    /// Forward commands, oldest first (replay script).
    pub fn history(&self) -> Vec<&Command> {
        self.undo.iter().map(|e| &e.forward).collect()
    }

    /// Label of the next undo.
    pub fn undo_label(&self) -> Option<String> {
        self.undo.last().map(|e| e.forward.describe())
    }

    /// Label of the next redo.
    pub fn redo_label(&self) -> Option<String> {
        self.redo.last().map(|e| e.forward.describe())
    }
}
