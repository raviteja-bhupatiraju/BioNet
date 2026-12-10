//! Component catalog passed into `apply` and `compile`.
use bionet_core::ir::ComponentIr;
use std::collections::BTreeMap;

/// Map from component id to its IR.
#[derive(Clone, Debug, Default)]
pub struct Catalog {
    components: BTreeMap<String, ComponentIr>,
}

impl Catalog {
    /// Empty catalog.
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts a component, replacing any entry with the same id.
    pub fn insert(&mut self, c: ComponentIr) {
        self.components.insert(c.id.clone(), c);
    }

    /// Looks up a component by id.
    pub fn get(&self, id: &str) -> Option<&ComponentIr> {
        self.components.get(id)
    }

    /// All component ids in sorted order.
    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.components.keys().map(|s| s.as_str())
    }
}
