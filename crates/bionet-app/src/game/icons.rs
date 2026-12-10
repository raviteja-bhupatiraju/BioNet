//! Painted game icons (plan section 14.9), same conventions as `crate::icons`: pure shape builders inside
//! an s x s box around the centre, no glyphs. Stars use `Icon::Star` (filled) plus `star_outline`.
use crate::theme::Tokens;
use egui::epaint::{CircleShape, PathShape};
use egui::{vec2, Color32, Painter, Pos2, Shape, Stroke};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameIcon {
    Map,
    Flask,
    Brain,
    Bolt,
    Synapse,
    Gate,
    Wave,
    Tree,
    Spiral,
    Crown,
    LockOpen,
    LockClosed,
    Flame,
    Snowflake,
    Shield,
    Hexagon,
    BookBadge,
    Medal,
    Trophy,
    Chevron,
    AvatarNeuron,
    AvatarSynapse,
    AvatarAxon,
    AvatarSpike,
    AvatarStar,
    AvatarWave,
}

pub const ALL: [GameIcon; 26] = [
    GameIcon::Map,
    GameIcon::Flask,
    GameIcon::Brain,
    GameIcon::Bolt,
    GameIcon::Synapse,
    GameIcon::Gate,
    GameIcon::Wave,
    GameIcon::Tree,
    GameIcon::Spiral,
    GameIcon::Crown,
    GameIcon::LockOpen,
    GameIcon::LockClosed,
    GameIcon::Flame,
    GameIcon::Snowflake,
    GameIcon::Shield,
    GameIcon::Hexagon,
    GameIcon::BookBadge,
    GameIcon::Medal,
    GameIcon::Trophy,
    GameIcon::Chevron,
    GameIcon::AvatarNeuron,
    GameIcon::AvatarSynapse,
    GameIcon::AvatarAxon,
    GameIcon::AvatarSpike,
    GameIcon::AvatarStar,
    GameIcon::AvatarWave,
];

/// World file icon names -> icon.
pub fn from_name(name: &str) -> GameIcon {
    match name {
        "flask" => GameIcon::Flask,
        "brain" => GameIcon::Brain,
        "bolt" => GameIcon::Bolt,
        "synapse" => GameIcon::Synapse,
        "gate" => GameIcon::Gate,
        "wave" => GameIcon::Wave,
        "tree" => GameIcon::Tree,
        "spiral" => GameIcon::Spiral,
        "crown" => GameIcon::Crown,
        _ => GameIcon::Map,
    }
}

pub fn avatar(shape: &str) -> GameIcon {
    match shape {
        "synapse" => GameIcon::AvatarSynapse,
        "axon" => GameIcon::AvatarAxon,
        "spike" => GameIcon::AvatarSpike,
        "star" => GameIcon::AvatarStar,
        "wave" => GameIcon::AvatarWave,
        _ => GameIcon::AvatarNeuron,
    }
}

fn line(pts: Vec<Pos2>, w: f32, col: Color32) -> Shape {
    Shape::Path(PathShape::line(pts, Stroke::new(w, col)))
}
fn closed(pts: Vec<Pos2>, w: f32, col: Color32) -> Shape {
    Shape::Path(PathShape::closed_line(pts, Stroke::new(w, col)))
}
fn filled(pts: Vec<Pos2>, col: Color32) -> Shape {
    Shape::convex_polygon(pts, col, Stroke::NONE)
}
fn ring(c: Pos2, r: f32, w: f32, col: Color32) -> Shape {
    Shape::Circle(CircleShape::stroke(c, r, Stroke::new(w, col)))
}
fn dot(c: Pos2, r: f32, col: Color32) -> Shape {
    Shape::Circle(CircleShape::filled(c, r, col))
}

/// Regular polygon points (n corners, radius r, first corner at angle a0).
fn poly(c: Pos2, r: f32, n: usize, a0: f32) -> Vec<Pos2> {
    (0..n).map(|i| {
        let a = a0 + i as f32 * std::f32::consts::TAU / n as f32;
        c + vec2(a.cos(), a.sin()) * r
    }).collect()
}

/// Five-point star outline (points up).
pub fn star_points(c: Pos2, r: f32) -> Vec<Pos2> {
    (0..10)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            let rr = if i % 2 == 0 { r } else { r * 0.45 };
            c + vec2(a.cos(), a.sin()) * rr
        })
        .collect()
}

pub fn star_outline(c: Pos2, s: f32, col: Color32) -> Shape {
    closed(star_points(c, s * 0.5), (s * 0.08).max(1.0), col)
}

/// Filled star as a fan of convex triangles (the star itself is not convex).
pub fn star_filled(c: Pos2, s: f32, col: Color32) -> Vec<Shape> {
    let p = star_points(c, s * 0.5);
    let mut v: Vec<Shape> = (0..10).map(|i| filled(vec![c, p[i], p[(i + 1) % 10]], col)).collect();
    v.push(closed(p, 1.0, col));
    v
}

pub fn paint_star(p: &Painter, c: Pos2, s: f32, earned: bool, on: Color32, off: Color32) {
    if earned {
        p.extend(star_filled(c, s, on));
    } else {
        p.add(star_outline(c, s, off));
    }
}

pub fn shapes(icon: GameIcon, c: Pos2, s: f32, col: Color32) -> Vec<Shape> {
    let h = s * 0.5;
    let w = (s * 0.09).max(1.2);
    let at = |x: f32, y: f32| c + vec2(x * h, y * h);
    match icon {
        GameIcon::Map => vec![closed(vec![at(-0.9, -0.7), at(-0.3, -0.9), at(0.3, -0.7), at(0.9, -0.9), at(0.9, 0.7), at(0.3, 0.9), at(-0.3, 0.7), at(-0.9, 0.9)], w, col), line(vec![at(-0.3, -0.9), at(-0.3, 0.7)], w, col), line(vec![at(0.3, -0.7), at(0.3, 0.9)], w, col)],
        GameIcon::Flask => vec![closed(vec![at(-0.25, -0.9), at(0.25, -0.9), at(0.25, -0.3), at(0.8, 0.8), at(-0.8, 0.8), at(-0.25, -0.3)], w, col), line(vec![at(-0.5, 0.3), at(0.5, 0.3)], w, col)],
        GameIcon::Brain => vec![ring(at(-0.35, 0.0), h * 0.55, w, col), ring(at(0.35, 0.0), h * 0.55, w, col), line(vec![at(0.0, -0.5), at(0.0, 0.5)], w, col)],
        GameIcon::Bolt => vec![closed(vec![at(0.2, -0.95), at(-0.55, 0.15), at(-0.05, 0.15), at(-0.2, 0.95), at(0.55, -0.15), at(0.05, -0.15)], w, col)],
        GameIcon::Synapse => vec![closed(vec![at(-0.9, -0.5), at(-0.2, -0.5), at(-0.2, 0.5), at(-0.9, 0.5)], w, col), line(vec![at(0.25, -0.7), at(0.25, 0.7)], w, col), dot(at(0.0, -0.2), h * 0.1, col), dot(at(0.0, 0.2), h * 0.1, col), line(vec![at(0.25, 0.0), at(0.9, 0.0)], w, col)],
        GameIcon::Gate => vec![line(vec![at(-0.8, 0.9), at(-0.8, -0.6), at(-0.2, -0.6), at(-0.2, 0.9)], w, col), line(vec![at(0.2, 0.9), at(0.2, -0.6), at(0.8, -0.6), at(0.8, 0.9)], w, col), line(vec![at(-0.2, -0.2), at(0.2, -0.6)], w, col)],
        GameIcon::Wave => vec![line((0..=16).map(|i| { let x = -0.9 + i as f32 * 0.1125; at(x, -0.5 * (x * 3.5).sin()) }).collect(), w, col)],
        GameIcon::Tree => vec![line(vec![at(0.0, 0.9), at(0.0, -0.1)], w, col), line(vec![at(0.0, 0.2), at(-0.6, -0.5)], w, col), line(vec![at(0.0, -0.1), at(0.6, -0.7)], w, col), line(vec![at(-0.3, -0.15), at(-0.3, -0.85)], w, col)],
        GameIcon::Spiral => vec![line((0..=30).map(|i| { let a = i as f32 * 0.42; let r = 0.1 + i as f32 * 0.027; at(r * a.cos(), r * a.sin()) }).collect(), w, col)],
        GameIcon::Crown => vec![closed(vec![at(-0.85, 0.6), at(-0.85, -0.4), at(-0.4, 0.05), at(0.0, -0.7), at(0.4, 0.05), at(0.85, -0.4), at(0.85, 0.6)], w, col)],
        GameIcon::LockOpen => vec![closed(vec![at(-0.6, -0.05), at(0.6, -0.05), at(0.6, 0.85), at(-0.6, 0.85)], w, col), line(vec![at(0.35, -0.05), at(0.35, -0.55), at(0.05, -0.85), at(-0.3, -0.85), at(-0.5, -0.6)], w, col)],
        GameIcon::LockClosed => vec![filled(vec![at(-0.6, -0.05), at(0.6, -0.05), at(0.6, 0.85), at(-0.6, 0.85)], col), line(vec![at(-0.35, -0.05), at(-0.35, -0.55), at(-0.1, -0.85), at(0.1, -0.85), at(0.35, -0.55), at(0.35, -0.05)], w, col)],
        GameIcon::Flame => vec![closed(vec![at(0.0, -0.95), at(0.5, -0.2), at(0.6, 0.35), at(0.3, 0.85), at(-0.3, 0.85), at(-0.6, 0.35), at(-0.4, -0.15), at(-0.15, 0.1)], w, col)],
        GameIcon::Snowflake => (0..3).map(|i| { let a = i as f32 * std::f32::consts::PI / 3.0; line(vec![c + vec2(a.cos(), a.sin()) * h * 0.9, c - vec2(a.cos(), a.sin()) * h * 0.9], w, col) }).collect(),
        GameIcon::Shield => vec![closed(vec![at(0.0, -0.9), at(0.8, -0.6), at(0.7, 0.2), at(0.0, 0.9), at(-0.7, 0.2), at(-0.8, -0.6)], w, col)],
        GameIcon::Hexagon => vec![closed(poly(c, h * 0.9, 6, -std::f32::consts::FRAC_PI_2), w, col)],
        GameIcon::BookBadge => vec![closed(vec![at(-0.85, -0.7), at(0.0, -0.5), at(0.85, -0.7), at(0.85, 0.75), at(0.0, 0.9), at(-0.85, 0.75)], w, col), line(vec![at(0.0, -0.5), at(0.0, 0.9)], w, col)],
        GameIcon::Medal => vec![line(vec![at(-0.4, -0.9), at(0.0, -0.2), at(0.4, -0.9)], w, col), dot(at(0.0, 0.3), h * 0.55, col)],
        GameIcon::Trophy => vec![closed(vec![at(-0.6, -0.85), at(0.6, -0.85), at(0.45, 0.0), at(-0.45, 0.0)], w, col), line(vec![at(0.0, 0.0), at(0.0, 0.6)], w, col), line(vec![at(-0.45, 0.85), at(0.45, 0.85)], w, col)],
        GameIcon::Chevron => vec![line(vec![at(-0.7, 0.2), at(0.0, -0.5), at(0.7, 0.2)], w * 1.4, col), line(vec![at(-0.7, 0.7), at(0.0, 0.0), at(0.7, 0.7)], w * 1.4, col)],
        GameIcon::AvatarNeuron => vec![dot(c, h * 0.4, col), line(vec![at(0.4, 0.0), at(0.95, 0.0)], w, col), line(vec![at(-0.3, -0.3), at(-0.8, -0.8)], w, col), line(vec![at(-0.3, 0.3), at(-0.8, 0.8)], w, col)],
        GameIcon::AvatarSynapse => vec![ring(at(-0.4, 0.0), h * 0.4, w, col), dot(at(0.5, 0.0), h * 0.35, col)],
        GameIcon::AvatarAxon => vec![line(vec![at(-0.9, 0.0), at(0.9, 0.0)], w, col), dot(at(-0.5, 0.0), h * 0.2, col), dot(at(0.0, 0.0), h * 0.2, col), dot(at(0.5, 0.0), h * 0.2, col)],
        GameIcon::AvatarSpike => vec![line(vec![at(-0.9, 0.5), at(-0.3, 0.5), at(-0.1, -0.9), at(0.1, 0.8), at(0.3, 0.5), at(0.9, 0.5)], w, col)],
        GameIcon::AvatarStar => star_filled(c, s * 0.9, col),
        GameIcon::AvatarWave => vec![line((0..=16).map(|i| { let x = -0.9 + i as f32 * 0.1125; at(x, 0.4 * (x * 5.0).cos()) }).collect(), w, col)],
    }
}

pub fn paint(p: &Painter, c: Pos2, s: f32, icon: GameIcon, col: Color32) {
    p.extend(shapes(icon, c, s, col));
}

/// Bronze medal fill (plan section 14.8): the only new colour; used next to the word "Bronze" only.
pub const BRONZE: Color32 = crate::theme::hex(0xB0763A);

pub fn medal_color(m: bionet_game_data::data::Medal, t: &Tokens) -> Color32 {
    match m {
        bionet_game_data::data::Medal::Bronze => if t.name == "high_contrast" { crate::theme::hex(0xFFB000) } else { BRONZE },
        bionet_game_data::data::Medal::Silver => t.kind_other,
        bionet_game_data::data::Medal::Gold => t.warning,
    }
}

/// World colour token by name (world files name ui-polish tokens).
pub fn world_color(name: &str, t: &Tokens) -> Color32 {
    match name {
        "kind_neuron" => t.kind_neuron,
        "info" => t.info,
        "kind_synapse" => t.kind_synapse,
        "kind_input" => t.kind_input,
        "tab_docs" => t.tab_docs,
        "success" => t.success,
        "warning" => t.warning,
        _ => t.accent,
    }
}

/// Category shape of a badge (campaign shield, practice flame, codex book, discovery hexagon).
pub fn badge_icon(c: bionet_game_data::data::BadgeCategory) -> GameIcon {
    use bionet_game_data::data::BadgeCategory as B;
    match c {
        B::Campaign => GameIcon::Shield,
        B::Practice => GameIcon::Flame,
        B::Codex => GameIcon::BookBadge,
        B::Discovery => GameIcon::Hexagon,
    }
}

/// Okabe-Ito population palette for avatars (ui-polish section 4.5).
pub fn avatar_color(i: u8) -> Color32 {
    const OKABE: [u32; 8] = [0xE69F00, 0x56B4E9, 0x009E73, 0xF0E442, 0x0072B2, 0xD55E00, 0xCC79A7, 0x999999];
    crate::theme::hex(OKABE[(i as usize) % 8])
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, Rect};

    #[test]
    fn every_game_icon_has_shapes() {
        let c = pos2(50.0, 50.0);
        let lim = Rect::from_center_size(c, vec2(16.0, 16.0)).expand(3.0);
        for icon in ALL {
            let sh = shapes(icon, c, 16.0, Color32::WHITE);
            assert!(!sh.is_empty(), "{icon:?}");
            let mut r = Rect::NOTHING;
            for s in &sh {
                r = r.union(s.visual_bounding_rect());
            }
            assert!(lim.contains_rect(r), "{icon:?}: {r:?}");
        }
        let r = star_outline(c, 16.0, Color32::WHITE).visual_bounding_rect();
        assert!(lim.contains_rect(r));
    }

    #[test]
    fn world_names_map_to_icons() {
        for n in bionet_game_data::data::WORLD_ICONS {
            assert!(*n == "map" || from_name(n) != GameIcon::Map, "{n}");
        }
    }

    #[test]
    fn medal_contrast() {
        // Non-text contrast >= 3:1 against bg_raised (plan section 14.8: Dark 4.37, Light 3.82).
        for (t, want) in [(Tokens::DARK, 4.37), (Tokens::LIGHT, 3.82)] {
            let r = crate::contrast::contrast_ratio(BRONZE, t.bg_raised);
            assert!(r >= 3.0, "{} {r}", t.name);
            assert!((r - want).abs() < 0.1, "{} {r} vs {want}", t.name);
        }
        let hc = Tokens::HIGH_CONTRAST;
        assert!(crate::contrast::contrast_ratio(medal_color(bionet_game_data::data::Medal::Bronze, &hc), hc.bg_raised) >= 3.0);
    }
}
