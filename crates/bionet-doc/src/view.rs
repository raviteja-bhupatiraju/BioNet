//! View state (positions, zoom, pan, collapse). Never part of the document or its hash.
//!
//! On-disk convention: `<name>.bionet.json` holds the document and `<name>.bionet-view.json` holds
//! the view. This crate does no file I/O; it only provides the strings.
use crate::{canon, error::{DocError, LoadError}, model::Document};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Schema version of the view file.
pub const VIEW_SCHEMA_VERSION: u32 = 1;

/// Layout of one node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeView {
    /// Canvas position.
    pub pos: [f64; 2],
    /// Collapsed flag.
    pub collapsed: bool,
    /// Layout only (never hashed, never in the document): ports mirrored left-right.
    #[serde(default, skip_serializing_if = "is_false")]
    pub flipped: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// Canvas view state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewState {
    /// Schema version.
    pub schema_version: u32,
    /// Zoom factor.
    pub zoom: f64,
    /// Pan offset.
    pub pan: [f64; 2],
    /// Per-node layout by entity id.
    pub nodes: BTreeMap<String, NodeView>,
}

impl Default for ViewState {
    fn default() -> Self {
        ViewState { schema_version: VIEW_SCHEMA_VERSION, zoom: 1.0, pan: [0.0, 0.0], nodes: BTreeMap::new() }
    }
}

impl ViewState {
    /// Canonical JSON.
    pub fn to_json(&self) -> String {
        canon::to_canonical_json(self)
    }

    /// Parses a view; rejects files from newer versions and nonpositive zoom factors.
    pub fn from_json(s: &str) -> Result<ViewState, LoadError> {
        let v: ViewState = serde_json::from_str(s).map_err(|e| LoadError::Json(e.to_string()))?;
        if v.schema_version > VIEW_SCHEMA_VERSION {
            return Err(LoadError::TooNew { found: v.schema_version, supported: VIEW_SCHEMA_VERSION });
        }
        if v.zoom <= 0.0 {
            return Err(LoadError::Invalid(DocError::InvalidValue {
                what: "view.zoom".to_string(),
                reason: "must be > 0".to_string(),
            }));
        }
        Ok(v)
    }

    /// Drops nodes whose id is not in the document.
    pub fn prune(&mut self, doc: &Document) {
        self.nodes.retain(|id, _| doc.contains_id(id));
    }

    /// Sets a node position, inserting the node if absent.
    pub fn set_pos(&mut self, id: &str, pos: [f64; 2]) {
        self.nodes
            .entry(id.to_string())
            .and_modify(|n| n.pos = pos)
            .or_insert(NodeView { pos, collapsed: false, flipped: false });
    }

    /// Sets a node's collapsed flag, inserting the node if absent.
    pub fn set_collapsed(&mut self, id: &str, collapsed: bool) {
        self.nodes
            .entry(id.to_string())
            .and_modify(|n| n.collapsed = collapsed)
            .or_insert(NodeView { pos: [0.0, 0.0], collapsed, flipped: false });
    }

    /// Sets a node's flipped flag, inserting the node if absent.
    pub fn set_flipped(&mut self, id: &str, flipped: bool) {
        self.nodes
            .entry(id.to_string())
            .and_modify(|n| n.flipped = flipped)
            .or_insert(NodeView { pos: [0.0, 0.0], collapsed: false, flipped });
    }
}
