//! Widget kind `diagram`: an original SVG with hover hotspots, optional keyframe animation with a scrub slider,
//! optional editable graph with its adjacency matrix, optional explorer underneath.
use super::spec::Diagram;
use super::svg::{self, SvgDoc};
use super::{WidgetCtx, WidgetOut};
use crate::theme;
use crate::widgets::{self, Kind, Status};
use egui::{pos2, vec2, Color32, Rect, Sense, Stroke, Ui};
use std::collections::BTreeSet;

/// Paper colour: original drawings use dark ink, so they sit on a light card in every theme.
pub const PAPER: Color32 = Color32::from_rgb(0xFB, 0xF8, 0xF1);

#[derive(Clone, Debug, Default)]
pub struct State {
    pub doc: Option<Result<SvgDoc, String>>,
    /// Animation time in seconds and whether it plays.
    pub t_s: f64,
    pub playing: bool,
    pub play_from: f64,
    pub edges: Option<Vec<[String; 2]>>,
    pub pick: Option<String>,
}

/// Ids hidden at time `t` (keyframes applied in order up to t).
pub fn hidden_at(w: &Diagram, t: f64) -> (BTreeSet<String>, Option<String>) {
    let mut hidden = BTreeSet::new();
    let mut caption = None;
    if let Some(a) = &w.animation {
        // everything a keyframe will show starts hidden
        for k in &a.keyframes {
            for id in &k.show {
                hidden.insert(id.clone());
            }
        }
        for k in a.keyframes.iter().filter(|k| k.t_s <= t + 1e-9) {
            for id in &k.show {
                hidden.remove(id);
            }
            for id in &k.hide {
                hidden.insert(id.clone());
            }
            if k.caption.is_some() {
                caption = k.caption.clone();
            }
        }
    }
    (hidden, caption)
}

pub fn ui(ui: &mut Ui, st: &mut State, w: &Diagram, cx: &WidgetCtx, now_s: f64, reduce_motion: bool) -> (Vec<WidgetOut>, Option<f64>) {
    let mut out = Vec::new();
    let mut anim_until = None;
    let t = theme::tokens(ui.ctx());
    if st.doc.is_none() {
        st.doc = Some(match cx.assets.get(&w.svg) {
            Some(src) => svg::parse(src),
            None => Err(format!("{} is not there yet", w.svg)),
        });
    }
    // animation clock
    if let Some(a) = &w.animation {
        if st.playing {
            st.t_s = (now_s - st.play_from).max(0.0);
            if st.t_s >= a.duration_s {
                if a.looped && !reduce_motion {
                    st.play_from = now_s;
                    st.t_s = 0.0;
                } else {
                    st.t_s = a.duration_s;
                    st.playing = false;
                }
            }
            if st.playing {
                anim_until = Some(now_s + 0.1);
            }
        }
    }
    let (hidden, caption) = hidden_at(w, st.t_s);
    let mut hovered: Option<&super::spec::Hotspot> = None;
    match st.doc.as_ref().unwrap() {
        Ok(doc) => {
            let width = ui.available_width().max(200.0);
            let vb = doc.view_box;
            let h = (width * vb.height() / vb.width().max(1.0)).clamp(120.0, 420.0);
            let (rect, resp) = ui.allocate_exact_size(vec2(width, h), Sense::click());
            let p = ui.painter_at(rect);
            p.rect_filled(rect, theme::R_MD, PAPER);
            let inner = rect.shrink(6.0);
            let hover_pos = resp.hover_pos();
            let xf = svg::to_screen(doc, inner);
            for hs in &w.hotspots {
                if let (Some(bb), Some(q)) = (svg::bbox(doc, &hs.svg_id), hover_pos) {
                    if xf.transform_rect(bb).expand(3.0).contains(q) && !hidden.contains(&hs.svg_id) {
                        hovered = Some(hs);
                    }
                }
            }
            svg::paint(&p, doc, inner, &hidden, hovered.map(|h| h.svg_id.as_str()), t.accent);
            if let Some(g) = &w.graph {
                let edges = st.edges.get_or_insert_with(|| g.edges.clone());
                let pos = |id: &str| g.nodes.iter().find(|n| n.id == id).map(|n| xf.transform_pos(pos2(n.x as f32, n.y as f32)));
                for [a, b] in edges.iter() {
                    if let (Some(pa), Some(pb)) = (pos(a), pos(b)) {
                        let d = (pb - pa).normalized();
                        let (s, e) = (pa + d * 14.0, pb - d * 14.0);
                        p.line_segment([s, e], Stroke::new(2.0, Color32::from_rgb(0x33, 0x33, 0x44)));
                        let n = vec2(-d.y, d.x);
                        p.add(egui::Shape::convex_polygon(vec![e, e - d * 8.0 + n * 4.0, e - d * 8.0 - n * 4.0], Color32::from_rgb(0x33, 0x33, 0x44), Stroke::NONE));
                    }
                }
                for n in &g.nodes {
                    let c = xf.transform_pos(pos2(n.x as f32, n.y as f32));
                    let sel = st.pick.as_deref() == Some(n.id.as_str());
                    p.circle_filled(c, 12.0, if sel { t.accent } else { Color32::WHITE });
                    p.circle_stroke(c, 12.0, Stroke::new(2.0, Color32::from_rgb(0x33, 0x33, 0x44)));
                    p.text(c, egui::Align2::CENTER_CENTER, &n.label, egui::FontId::proportional(12.0), Color32::from_rgb(0x1A, 0x20, 0x2C));
                }
                if g.editable && resp.clicked() {
                    if let Some(q) = resp.interact_pointer_pos() {
                        if let Some(n) = g.nodes.iter().find(|n| xf.transform_pos(pos2(n.x as f32, n.y as f32)).distance(q) < 14.0) {
                            match st.pick.take() {
                                None => st.pick = Some(n.id.clone()),
                                Some(a) if a == n.id => {}
                                Some(a) => {
                                    let e = [a, n.id.clone()];
                                    if let Some(i) = edges.iter().position(|x| *x == e) {
                                        edges.remove(i);
                                    } else {
                                        edges.push(e);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if let Some(hs) = hovered {
                let text = format!("{}{}", hs.label, hs.text.as_ref().map(|t| format!("\n{t}")).unwrap_or_default());
                resp.on_hover_text(text);
            }
        }
        Err(e) => {
            widgets::callout(ui, Status::Info, &format!("The drawing arrives in a later update ({e})."));
            for hs in &w.hotspots {
                ui.horizontal_wrapped(|ui| {
                    ui.label(theme::b(&hs.label));
                    if let Some(tx) = &hs.text {
                        ui.label(theme::muted(tx, &t));
                    }
                });
            }
        }
    }
    if let Some(hs) = hovered {
        if let Some(g) = &hs.glossary {
            if widgets::button_small(ui, Kind::Ghost, Some(crate::icons::Icon::Book), &format!("What is \u{201C}{g}\u{201D}?"), true).clicked() {
                out.push(WidgetOut::Glossary(g.clone()));
            }
        }
    }
    if let Some(a) = &w.animation {
        ui.horizontal(|ui| {
            let (icon, label) = if st.playing { (crate::icons::Icon::Pause, "Pause") } else { (crate::icons::Icon::Play, "Play") };
            if widgets::button_small(ui, Kind::Secondary, Some(icon), label, true).clicked() {
                if st.playing {
                    st.playing = false;
                } else {
                    if st.t_s >= a.duration_s {
                        st.t_s = 0.0;
                    }
                    st.playing = true;
                    st.play_from = now_s - st.t_s;
                    if reduce_motion {
                        st.playing = false;
                        st.t_s = a.duration_s;
                    }
                }
            }
            if a.scrub {
                let mut v = st.t_s;
                if ui.add(egui::Slider::new(&mut v, 0.0..=a.duration_s).suffix(" s")).changed() {
                    st.t_s = v;
                    st.playing = false;
                }
            }
        });
        if let Some(c) = caption {
            ui.add(egui::Label::new(theme::muted(c, &t)).wrap());
        }
    }
    if let (Some(g), Some(edges)) = (&w.graph, &st.edges) {
        if g.show_matrix {
            ui.label(theme::muted("Adjacency matrix (row = from, column = to)", &t));
            egui::Grid::new(("adj", &w.id)).spacing([8.0, 2.0]).show(ui, |ui| {
                ui.label("");
                for n in &g.nodes {
                    ui.label(theme::b(&n.label));
                }
                ui.end_row();
                for a in &g.nodes {
                    ui.label(theme::b(&a.label));
                    for b in &g.nodes {
                        let on = edges.iter().any(|e| e[0] == a.id && e[1] == b.id);
                        ui.label(egui::RichText::new(if on { "1" } else { "0" }).monospace());
                    }
                    ui.end_row();
                }
            });
        }
    }
    let _ = Rect::NOTHING;
    (out, anim_until)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyframes_show_and_hide() {
        let src = r#"{"schema":1,"kind":"diagram","id":"w_d","title":"D","svg":"assets/a.svg","credit":"Original drawing",
            "animation":{"duration_s":3,"keyframes":[{"t_s":0,"caption":"start"},{"t_s":1,"show":["b"],"caption":"b appears"},{"t_s":2,"hide":["a"]}]}}"#;
        let super::super::spec::Widget::Diagram(w) = super::super::spec::parse(src).unwrap() else { panic!() };
        let (h, c) = hidden_at(&w, 0.5);
        assert!(h.contains("b") && !h.contains("a") && c.as_deref() == Some("start"));
        let (h, c) = hidden_at(&w, 1.5);
        assert!(!h.contains("b") && c.as_deref() == Some("b appears"));
        let (h, _) = hidden_at(&w, 2.5);
        assert!(h.contains("a"));
    }
}
