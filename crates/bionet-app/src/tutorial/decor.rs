//! Course-map decoration input for the game layer (docs/plans/game.md §15.1). The tutorial draws it; the game fills
//! it (`TutorialState.decor`). With `None` or `show == false` the map looks exactly as tutorial §10.2 specifies.
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub struct CourseDecor {
    /// Lesson id (short `t02_05_if_neuron` or full `bionet.tutorial.…`) -> row decoration.
    pub rows: BTreeMap<String, RowDecor>,
    /// Unit number -> header decoration.
    pub units: BTreeMap<u8, UnitDecor>,
    pub show: bool,
}

#[derive(Clone, Debug, Default)]
pub struct RowDecor {
    /// 0..=3 stars.
    pub stars: Option<u8>,
    /// Boss title shown as an extra row after this lesson (click emits `TutorialOut::OpenGameLevel`).
    pub boss_after: Option<String>,
    /// Boss level id for that row (defaults to the title).
    pub boss_id: Option<String>,
    pub chip: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct UnitDecor {
    pub world_title: Option<String>,
    /// (earned, max) stars.
    pub stars: (u32, u32),
}

impl CourseDecor {
    pub fn row(&self, short_id: &str) -> Option<&RowDecor> {
        if !self.show {
            return None;
        }
        self.rows.get(short_id).or_else(|| self.rows.get(&super::data::full_id(short_id)))
    }
    pub fn unit(&self, n: u32) -> Option<&UnitDecor> {
        if !self.show {
            return None;
        }
        self.units.get(&(n as u8))
    }
}
