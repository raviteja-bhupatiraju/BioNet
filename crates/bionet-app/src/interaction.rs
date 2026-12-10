//! Pure canvas interaction state machine. No egui context access: `canvas.rs` converts input and applies actions.
use crate::hit::{Hit, Scene};
use crate::ids::{NeuronRef, PopId, SelItem};
use crate::selection::Selection;
use crate::snap::{PortRef, SnapTarget};
use bionet_core::ports::PortDir;
use egui::{Pos2, Rect, Vec2};

pub const DRAG_THRESHOLD_PX: f32 = 4.0;
pub const WHEEL_ZOOM_K: f32 = 0.0015;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mods {
    pub shift: bool,
    pub command: bool,
    pub alt: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanButton {
    Middle,
    Secondary,
    AltPrimary,
}

#[derive(Clone, Debug, Default)]
pub struct CanvasInput {
    pub pointer: Option<Pos2>,
    pub over_canvas: bool,
    pub primary_pressed: bool,
    pub primary_released: bool,
    pub middle_pressed: bool,
    pub middle_released: bool,
    pub secondary_pressed: bool,
    pub secondary_released: bool,
    pub scroll_y: f32,
    pub zoom_factor: f32,
    pub mods: Mods,
    pub escape: bool,
}

pub trait SceneQuery {
    fn origin(&self) -> Pos2;
    fn zoom(&self) -> f32;
    fn s2w(&self, s: Pos2) -> Pos2;
    fn hit(&self, s: Pos2) -> Hit;
    fn snap(&self, from: &PortRef, s: Pos2) -> Option<SnapTarget>;
    fn pops_in_rect(&self, world: Rect) -> Vec<PopId>;
    fn selected_pops(&self) -> Vec<PopId>;
    fn is_selected(&self, it: SelItem) -> bool;
}

/// Hit-test scene plus the current selection: the production `SceneQuery`.
pub struct SelScene<'a> {
    pub scene: Scene<'a>,
    pub selection: &'a Selection,
}

impl SceneQuery for SelScene<'_> {
    fn origin(&self) -> Pos2 {
        self.scene.origin
    }
    fn zoom(&self) -> f32 {
        self.scene.view.zoom
    }
    fn s2w(&self, s: Pos2) -> Pos2 {
        self.scene.view.s2w(self.scene.origin, s)
    }
    fn hit(&self, s: Pos2) -> Hit {
        crate::hit::hit_test(&self.scene, s)
    }
    fn snap(&self, from: &PortRef, s: Pos2) -> Option<SnapTarget> {
        crate::snap::snap(&self.scene, from, s)
    }
    fn pops_in_rect(&self, world: Rect) -> Vec<PopId> {
        crate::hit::pops_in_rect(self.scene.model, world)
    }
    fn selected_pops(&self) -> Vec<PopId> {
        self.selection.pops()
    }
    fn is_selected(&self, it: SelItem) -> bool {
        self.selection.contains(it)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum InteractionState {
    #[default]
    Idle,
    PressedOnItem { press_screen: Pos2, hit: Hit, additive: bool },
    DraggingPops { ids: Vec<PopId>, last_screen: Pos2, total_world: Vec2 },
    Panning { last_screen: Pos2, button: PanButton },
    BoxSelecting { start_world: Pos2, current_world: Pos2, additive: bool, start_screen: Pos2 },
    DraggingLink { from: PortRef, cursor_screen: Pos2, snap: Option<SnapTarget> },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    SelectOnly(SelItem),
    ToggleSelect(SelItem),
    ClearSelection,
    SetSelection { pops: Vec<PopId>, additive: bool },
    FocusNeuron(NeuronRef),
    BringToFront(PopId),
    MovePops { ids: Vec<PopId>, delta_world: Vec2 },
    /// Hook for undo (doc lane); apply is a no-op.
    CommitMove { ids: Vec<PopId>, total_world: Vec2 },
    Pan(Vec2),
    ZoomAt { anchor: Pos2, factor: f32 },
    CreateProjection { from: PortRef, to: PortRef, synapse: String },
    RejectLink { reason: String },
}

/// Last known pointer position of the running gesture (for releases while the pointer is outside the window).
pub fn last_pointer(state: &InteractionState) -> Option<Pos2> {
    match state {
        InteractionState::Idle | InteractionState::BoxSelecting { .. } => None,
        InteractionState::PressedOnItem { press_screen, .. } => Some(*press_screen),
        InteractionState::DraggingPops { last_screen, .. } => Some(*last_screen),
        InteractionState::Panning { last_screen, .. } => Some(*last_screen),
        InteractionState::DraggingLink { cursor_screen, .. } => Some(*cursor_screen),
    }
}

fn click_actions(hit: &Hit, additive: bool) -> Vec<Action> {
    match hit {
        Hit::Pop(x) => {
            let first = if additive { Action::ToggleSelect(SelItem::Pop(*x)) } else { Action::SelectOnly(SelItem::Pop(*x)) };
            vec![first, Action::BringToFront(*x)]
        }
        Hit::Neuron(n) => vec![Action::SelectOnly(SelItem::Pop(n.pop)), Action::FocusNeuron(*n), Action::BringToFront(n.pop)],
        Hit::Link(j) => {
            vec![if additive { Action::ToggleSelect(SelItem::Proj(*j)) } else { Action::SelectOnly(SelItem::Proj(*j)) }]
        }
        _ => vec![],
    }
}

pub fn step(state: &mut InteractionState, input: &CanvasInput, scene: &dyn SceneQuery) -> Vec<Action> {
    let mut out = Vec::new();
    // 1. zoom (any state)
    if input.over_canvas {
        if let Some(anchor) = input.pointer {
            let zf = if input.zoom_factor > 0.0 { input.zoom_factor } else { 1.0 };
            let factor = zf * (input.scroll_y * WHEEL_ZOOM_K).exp();
            if (factor - 1.0).abs() > 1e-6 {
                out.push(Action::ZoomAt { anchor, factor });
            }
        }
    }
    // 2. pointer
    let Some(p) = input.pointer.or(last_pointer(state)) else {
        if input.primary_released && matches!(state, InteractionState::BoxSelecting { .. }) {
            *state = InteractionState::Idle;
        }
        return out;
    };
    let additive = input.mods.shift || input.mods.command;
    let zoom = scene.zoom();
    let w = scene.s2w(p);

    // 3. transitions
    let press_from_idle = input.primary_pressed && matches!(state, InteractionState::Idle);
    match std::mem::take(state) {
        InteractionState::Idle => {
            if input.escape {
                out.push(Action::ClearSelection);
            } else if input.over_canvas && input.middle_pressed {
                *state = InteractionState::Panning { last_screen: p, button: PanButton::Middle };
            } else if input.over_canvas && input.secondary_pressed {
                *state = InteractionState::Panning { last_screen: p, button: PanButton::Secondary };
            } else if input.over_canvas && input.primary_pressed && input.mods.alt {
                *state = InteractionState::Panning { last_screen: p, button: PanButton::AltPrimary };
            } else if input.over_canvas && input.primary_pressed {
                match scene.hit(p) {
                    Hit::Port(pr) if pr.dir == PortDir::Out => {
                        let snap = scene.snap(&pr, p);
                        *state = InteractionState::DraggingLink { from: pr, cursor_screen: p, snap };
                    }
                    Hit::Port(pr) => {
                        *state = InteractionState::PressedOnItem { press_screen: p, hit: Hit::Pop(pr.pop), additive };
                    }
                    Hit::Background => {
                        *state = InteractionState::BoxSelecting { start_world: w, current_world: w, additive, start_screen: p };
                    }
                    hit => {
                        *state = InteractionState::PressedOnItem { press_screen: p, hit, additive };
                    }
                }
            }
        }
        InteractionState::PressedOnItem { press_screen, hit, additive: add } => {
            let moved = (p - press_screen).length() >= DRAG_THRESHOLD_PX;
            if input.escape {
                // back to Idle
            } else if input.primary_released {
                out.extend(click_actions(&hit, add));
            } else if moved {
                match &hit {
                    Hit::Pop(_) | Hit::Neuron(_) => {
                        let x = match &hit {
                            Hit::Pop(x) => *x,
                            Hit::Neuron(n) => n.pop,
                            _ => unreachable!(),
                        };
                        let item = SelItem::Pop(x);
                        let mut ids = scene.selected_pops();
                        if !scene.is_selected(item) {
                            if add {
                                out.push(Action::ToggleSelect(item));
                                ids.push(x);
                            } else {
                                out.push(Action::SelectOnly(item));
                                ids = vec![x];
                            }
                        }
                        ids.sort();
                        ids.dedup();
                        out.push(Action::BringToFront(x));
                        let d = (p - press_screen) / zoom;
                        out.push(Action::MovePops { ids: ids.clone(), delta_world: d });
                        *state = InteractionState::DraggingPops { ids, last_screen: p, total_world: d };
                    }
                    Hit::Link(_) => {
                        *state = InteractionState::BoxSelecting {
                            start_world: scene.s2w(press_screen),
                            current_world: w,
                            additive: add,
                            start_screen: press_screen,
                        };
                    }
                    _ => *state = InteractionState::PressedOnItem { press_screen, hit, additive: add },
                }
            } else {
                *state = InteractionState::PressedOnItem { press_screen, hit, additive: add };
            }
        }
        InteractionState::DraggingPops { ids, last_screen, total_world } => {
            if input.escape {
                out.push(Action::MovePops { ids, delta_world: -total_world });
            } else if input.primary_released {
                out.push(Action::CommitMove { ids, total_world });
            } else if p != last_screen {
                let d = (p - last_screen) / zoom;
                out.push(Action::MovePops { ids: ids.clone(), delta_world: d });
                *state = InteractionState::DraggingPops { ids, last_screen: p, total_world: total_world + d };
            } else {
                *state = InteractionState::DraggingPops { ids, last_screen, total_world };
            }
        }
        InteractionState::Panning { last_screen, button } => {
            let released = match button {
                PanButton::Middle => input.middle_released,
                PanButton::Secondary => input.secondary_released,
                PanButton::AltPrimary => input.primary_released,
            };
            if !released {
                if p != last_screen {
                    out.push(Action::Pan(p - last_screen));
                }
                *state = InteractionState::Panning { last_screen: p, button };
            }
        }
        InteractionState::BoxSelecting { start_world, current_world, additive: add, start_screen } => {
            if input.escape {
                // Idle
            } else if input.primary_released {
                let d = p - start_screen;
                if d.x.abs() < DRAG_THRESHOLD_PX && d.y.abs() < DRAG_THRESHOLD_PX {
                    if !add {
                        out.push(Action::ClearSelection);
                    }
                } else {
                    out.push(Action::SetSelection { pops: scene.pops_in_rect(Rect::from_two_pos(start_world, w)), additive: add });
                }
            } else {
                let _ = current_world;
                *state = InteractionState::BoxSelecting { start_world, current_world: w, additive: add, start_screen };
            }
        }
        InteractionState::DraggingLink { from, cursor_screen, snap } => {
            let _ = (cursor_screen, snap);
            if input.escape {
                // Idle
            } else if input.primary_released {
                match scene.snap(&from, p) {
                    Some(SnapTarget::Valid { to, synapse }) => out.push(Action::CreateProjection { from, to, synapse }),
                    Some(SnapTarget::Invalid { reason, .. }) => out.push(Action::RejectLink { reason }),
                    None => {}
                }
            } else {
                let snap = scene.snap(&from, p);
                *state = InteractionState::DraggingLink { from, cursor_screen: p, snap };
            }
        }
    }
    // a fast click presses and releases within one frame: finish the gesture the press just started
    if press_from_idle && input.primary_released && !matches!(state, InteractionState::Idle) {
        let release = CanvasInput { primary_pressed: false, scroll_y: 0.0, zoom_factor: 1.0, ..input.clone() };
        out.extend(step(state, &release, scene));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, vec2};
    use std::collections::BTreeSet;

    /// A click whose press and release land in the same frame never leaves a box selection (or a press) behind.
    #[test]
    fn same_frame_click_finishes() {
        let sc = FakeScene::new(1.0).with_hit(pos2(100.0, 100.0), 20.0, Hit::Pop(P1));
        let click = |p| CanvasInput { pointer: Some(p), over_canvas: true, primary_pressed: true, primary_released: true, zoom_factor: 1.0, ..Default::default() };
        let mut st = InteractionState::Idle;
        let a = step(&mut st, &click(pos2(400.0, 400.0)), &sc);
        assert!(matches!(st, InteractionState::Idle), "{st:?}");
        assert_eq!(a, vec![Action::ClearSelection]);
        let a = step(&mut st, &click(pos2(100.0, 100.0)), &sc);
        assert!(matches!(st, InteractionState::Idle), "{st:?}");
        assert_eq!(a, vec![Action::SelectOnly(pop_item(P1)), Action::BringToFront(P1)]);
    }

    struct FakeScene {
        zoom: f32,
        hits: Vec<(Rect, Hit)>,
        selected: BTreeSet<SelItem>,
        rect_result: Vec<PopId>,
        snap_result: Option<SnapTarget>,
    }
    impl FakeScene {
        fn new(zoom: f32) -> Self {
            FakeScene { zoom, hits: vec![], selected: BTreeSet::new(), rect_result: vec![], snap_result: None }
        }
        fn with_hit(mut self, center: Pos2, r: f32, h: Hit) -> Self {
            self.hits.push((Rect::from_center_size(center, vec2(2.0 * r, 2.0 * r)), h));
            self
        }
    }
    impl SceneQuery for FakeScene {
        fn origin(&self) -> Pos2 {
            pos2(0.0, 0.0)
        }
        fn zoom(&self) -> f32 {
            self.zoom
        }
        fn s2w(&self, s: Pos2) -> Pos2 {
            (s.to_vec2() / self.zoom).to_pos2()
        }
        fn hit(&self, s: Pos2) -> Hit {
            self.hits.iter().find(|(r, _)| r.contains(s)).map(|(_, h)| h.clone()).unwrap_or(Hit::Background)
        }
        fn snap(&self, _from: &PortRef, _s: Pos2) -> Option<SnapTarget> {
            self.snap_result.clone()
        }
        fn pops_in_rect(&self, _w: Rect) -> Vec<PopId> {
            self.rect_result.clone()
        }
        fn selected_pops(&self) -> Vec<PopId> {
            self.selected.iter().filter_map(|i| if let SelItem::Pop(p) = i { Some(*p) } else { None }).collect()
        }
        fn is_selected(&self, it: SelItem) -> bool {
            self.selected.contains(&it)
        }
    }
    fn inp() -> CanvasInput {
        CanvasInput { over_canvas: true, zoom_factor: 1.0, ..Default::default() }
    }
    fn at(p: Pos2) -> CanvasInput {
        CanvasInput { pointer: Some(p), ..inp() }
    }
    fn press(p: Pos2) -> CanvasInput {
        CanvasInput { primary_pressed: true, ..at(p) }
    }
    fn release(p: Pos2) -> CanvasInput {
        CanvasInput { primary_released: true, ..at(p) }
    }
    const P1: PopId = PopId(1);
    const P2: PopId = PopId(2);
    const P3: PopId = PopId(3);
    fn pop_item(p: PopId) -> SelItem {
        SelItem::Pop(p)
    }

    #[test]
    fn click_pop() {
        let sc = FakeScene::new(1.0).with_hit(pos2(100.0, 100.0), 20.0, Hit::Pop(P1));
        let mut st = InteractionState::Idle;
        assert!(step(&mut st, &press(pos2(100.0, 100.0)), &sc).is_empty());
        assert!(matches!(st, InteractionState::PressedOnItem { .. }));
        let a = step(&mut st, &release(pos2(101.0, 100.0)), &sc);
        assert_eq!(a, vec![Action::SelectOnly(pop_item(P1)), Action::BringToFront(P1)]);
        assert_eq!(st, InteractionState::Idle);
    }

    #[test]
    fn drag_pop_unselected_zoom2() {
        let sc = FakeScene::new(2.0).with_hit(pos2(100.0, 100.0), 20.0, Hit::Pop(P1));
        let mut st = InteractionState::Idle;
        step(&mut st, &press(pos2(100.0, 100.0)), &sc);
        let a = step(&mut st, &at(pos2(110.0, 100.0)), &sc);
        assert_eq!(
            a,
            vec![Action::SelectOnly(pop_item(P1)), Action::BringToFront(P1), Action::MovePops { ids: vec![P1], delta_world: vec2(5.0, 0.0) }]
        );
        assert!(matches!(st, InteractionState::DraggingPops { .. }));
        let a = step(&mut st, &at(pos2(120.0, 100.0)), &sc);
        assert_eq!(a, vec![Action::MovePops { ids: vec![P1], delta_world: vec2(5.0, 0.0) }]);
        let a = step(&mut st, &release(pos2(120.0, 100.0)), &sc);
        assert_eq!(a, vec![Action::CommitMove { ids: vec![P1], total_world: vec2(10.0, 0.0) }]);
    }

    #[test]
    fn drag_multi_selected() {
        let mut sc = FakeScene::new(1.0).with_hit(pos2(100.0, 100.0), 20.0, Hit::Pop(P2));
        sc.selected = [pop_item(P1), pop_item(P2)].into_iter().collect();
        let mut st = InteractionState::Idle;
        step(&mut st, &press(pos2(100.0, 100.0)), &sc);
        let a = step(&mut st, &at(pos2(110.0, 100.0)), &sc);
        assert_eq!(a, vec![Action::BringToFront(P2), Action::MovePops { ids: vec![P1, P2], delta_world: vec2(10.0, 0.0) }]);
    }

    #[test]
    fn box_select() {
        let mut sc = FakeScene::new(1.0);
        sc.rect_result = vec![P2, P3];
        let mut st = InteractionState::Idle;
        step(&mut st, &press(pos2(10.0, 10.0)), &sc);
        assert!(matches!(st, InteractionState::BoxSelecting { start_world, .. } if start_world == pos2(10.0, 10.0)));
        step(&mut st, &at(pos2(200.0, 150.0)), &sc);
        let a = step(&mut st, &release(pos2(200.0, 150.0)), &sc);
        assert_eq!(a, vec![Action::SetSelection { pops: vec![P2, P3], additive: false }]);
        assert_eq!(st, InteractionState::Idle);
    }

    #[test]
    fn tiny_box_clears() {
        let sc = FakeScene::new(1.0);
        let mut st = InteractionState::Idle;
        step(&mut st, &press(pos2(10.0, 10.0)), &sc);
        assert_eq!(step(&mut st, &release(pos2(10.0, 10.0)), &sc), vec![Action::ClearSelection]);
        let shift = Mods { shift: true, ..Default::default() };
        step(&mut st, &CanvasInput { mods: shift, ..press(pos2(10.0, 10.0)) }, &sc);
        assert!(step(&mut st, &CanvasInput { mods: shift, ..release(pos2(10.0, 10.0)) }, &sc).is_empty());
    }

    #[test]
    fn escape_reverts_drag() {
        let sc = FakeScene::new(1.0).with_hit(pos2(100.0, 100.0), 20.0, Hit::Pop(P1));
        let mut st = InteractionState::Idle;
        step(&mut st, &press(pos2(100.0, 100.0)), &sc);
        let a = step(&mut st, &at(pos2(140.0, 100.0)), &sc);
        assert!(a.contains(&Action::MovePops { ids: vec![P1], delta_world: vec2(40.0, 0.0) }));
        let a = step(&mut st, &CanvasInput { escape: true, ..at(pos2(140.0, 100.0)) }, &sc);
        assert_eq!(a, vec![Action::MovePops { ids: vec![P1], delta_world: vec2(-40.0, 0.0) }]);
        assert_eq!(st, InteractionState::Idle);
    }

    fn port_out() -> PortRef {
        PortRef { pop: P1, port: "spikes".into(), dir: PortDir::Out }
    }

    #[test]
    fn link_valid() {
        let to = PortRef { pop: P2, port: "i_syn".into(), dir: PortDir::In };
        let target = SnapTarget::Valid { to: to.clone(), synapse: "bionet.exp_cond".into() };
        let mut sc = FakeScene::new(1.0).with_hit(pos2(50.0, 50.0), 8.0, Hit::Port(port_out()));
        sc.snap_result = Some(target.clone());
        let mut st = InteractionState::Idle;
        step(&mut st, &press(pos2(50.0, 50.0)), &sc);
        assert!(matches!(st, InteractionState::DraggingLink { .. }));
        step(&mut st, &at(pos2(300.0, 100.0)), &sc);
        assert!(matches!(&st, InteractionState::DraggingLink { snap: Some(s), .. } if *s == target));
        let a = step(&mut st, &release(pos2(300.0, 100.0)), &sc);
        assert_eq!(a, vec![Action::CreateProjection { from: port_out(), to, synapse: "bionet.exp_cond".into() }]);
    }

    #[test]
    fn link_invalid() {
        let to = PortRef { pop: P2, port: "v_cmd".into(), dir: PortDir::In };
        let reason = "no synapse converts Spikes to Voltage".to_string();
        let mut sc = FakeScene::new(1.0).with_hit(pos2(50.0, 50.0), 8.0, Hit::Port(port_out()));
        sc.snap_result = Some(SnapTarget::Invalid { to, reason: reason.clone() });
        let mut st = InteractionState::Idle;
        step(&mut st, &press(pos2(50.0, 50.0)), &sc);
        step(&mut st, &at(pos2(300.0, 100.0)), &sc);
        let a = step(&mut st, &release(pos2(300.0, 100.0)), &sc);
        assert_eq!(a, vec![Action::RejectLink { reason }]);
    }

    #[test]
    fn pan_secondary() {
        let sc = FakeScene::new(1.0);
        let mut st = InteractionState::Idle;
        step(&mut st, &CanvasInput { secondary_pressed: true, ..at(pos2(50.0, 50.0)) }, &sc);
        assert!(matches!(st, InteractionState::Panning { button: PanButton::Secondary, .. }));
        let a = step(&mut st, &at(pos2(70.0, 40.0)), &sc);
        assert_eq!(a, vec![Action::Pan(vec2(20.0, -10.0))]);
        let a = step(&mut st, &CanvasInput { secondary_released: true, ..at(pos2(70.0, 40.0)) }, &sc);
        assert!(a.is_empty());
        assert_eq!(st, InteractionState::Idle);
    }

    #[test]
    fn wheel_zoom() {
        let sc = FakeScene::new(1.0);
        let mut st = InteractionState::Idle;
        let a = step(&mut st, &CanvasInput { scroll_y: 100.0, ..at(pos2(400.0, 300.0)) }, &sc);
        match a.as_slice() {
            [Action::ZoomAt { anchor, factor }] => {
                assert_eq!(*anchor, pos2(400.0, 300.0));
                assert!((factor - 1.161834).abs() < 1e-5);
            }
            other => panic!("{other:?}"),
        }
        let a = step(&mut st, &CanvasInput { scroll_y: 100.0, over_canvas: false, ..at(pos2(400.0, 300.0)) }, &sc);
        assert!(a.is_empty());
    }

    #[test]
    fn shift_click_toggles() {
        let sc = FakeScene::new(1.0).with_hit(pos2(100.0, 100.0), 20.0, Hit::Pop(P1));
        let shift = Mods { shift: true, ..Default::default() };
        let mut st = InteractionState::Idle;
        step(&mut st, &CanvasInput { mods: shift, ..press(pos2(100.0, 100.0)) }, &sc);
        let a = step(&mut st, &CanvasInput { mods: shift, ..release(pos2(100.0, 100.0)) }, &sc);
        assert_eq!(a, vec![Action::ToggleSelect(pop_item(P1)), Action::BringToFront(P1)]);
    }

    #[test]
    fn click_neuron() {
        let n = NeuronRef { pop: P2, index: 7 };
        let sc = FakeScene::new(1.0).with_hit(pos2(100.0, 100.0), 3.0, Hit::Neuron(n));
        let mut st = InteractionState::Idle;
        step(&mut st, &press(pos2(100.0, 100.0)), &sc);
        let a = step(&mut st, &release(pos2(100.0, 100.0)), &sc);
        assert_eq!(a, vec![Action::SelectOnly(pop_item(P2)), Action::FocusNeuron(n), Action::BringToFront(P2)]);
    }

    #[test]
    fn press_outside_canvas() {
        let sc = FakeScene::new(1.0).with_hit(pos2(100.0, 100.0), 20.0, Hit::Pop(P1));
        let mut st = InteractionState::Idle;
        let a = step(&mut st, &CanvasInput { over_canvas: false, ..press(pos2(100.0, 100.0)) }, &sc);
        assert!(a.is_empty());
        assert_eq!(st, InteractionState::Idle);
    }

    #[test]
    fn in_port_is_body() {
        let pr = PortRef { pop: P1, port: "i_syn".into(), dir: PortDir::In };
        let sc = FakeScene::new(1.0).with_hit(pos2(100.0, 100.0), 8.0, Hit::Port(pr));
        let mut st = InteractionState::Idle;
        step(&mut st, &press(pos2(100.0, 100.0)), &sc);
        let a = step(&mut st, &release(pos2(100.0, 100.0)), &sc);
        assert_eq!(a, vec![Action::SelectOnly(pop_item(P1)), Action::BringToFront(P1)]);
    }

    #[test]
    fn click_link() {
        let j = crate::ids::ProjId(1);
        let sc = FakeScene::new(1.0).with_hit(pos2(100.0, 100.0), 5.0, Hit::Link(j));
        let mut st = InteractionState::Idle;
        step(&mut st, &press(pos2(100.0, 100.0)), &sc);
        let a = step(&mut st, &release(pos2(100.0, 100.0)), &sc);
        assert_eq!(a, vec![Action::SelectOnly(SelItem::Proj(j))]);
    }

    #[test]
    fn release_without_pointer() {
        let sc = FakeScene::new(1.0);
        let mut st = InteractionState::DraggingPops { ids: vec![P1], last_screen: pos2(10.0, 10.0), total_world: vec2(3.0, 4.0) };
        let a = step(&mut st, &CanvasInput { primary_released: true, ..inp() }, &sc);
        assert_eq!(a, vec![Action::CommitMove { ids: vec![P1], total_world: vec2(3.0, 4.0) }]);
        assert_eq!(st, InteractionState::Idle);
    }
}
