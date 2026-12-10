//! Examples gallery. Files follow docs/plans/content.md: examples/<slug>/{network.json, example.json, view.json}.
use bionet_doc::{Document, ViewState};
use crate::icons::{self, Icon};
use crate::theme;
use crate::widgets;
use egui::Rect;
use serde::Deserialize;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ExampleMeta {
    pub title: String,
    pub one_line: String,
    pub difficulty: u8,
    pub tags: Vec<String>,
    pub what_to_watch: String,
    pub try_this: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct ExampleEntry {
    pub slug: String,
    pub meta: ExampleMeta,
    pub doc: Result<Document, String>,
    pub view: Option<ViewState>,
}

pub fn load_examples() -> Vec<ExampleEntry> {
    crate::embedded::example_sources()
        .iter()
        .map(|e| {
            let mut meta: ExampleMeta = e.meta.and_then(|m| serde_json::from_str(m).ok()).unwrap_or_default();
            if meta.title.is_empty() {
                meta.title = e.slug.to_string();
            }
            ExampleEntry {
                slug: e.slug.to_string(),
                meta,
                doc: Document::from_json(e.network).map_err(|err| err.to_string()),
                view: e.view.and_then(|v| ViewState::from_json(v).ok()),
            }
        })
        .collect()
}

/// Narrowest gallery (two columns); the modal grows with the window (P2-18).
pub const GALLERY_W: f32 = 744.0;
/// Height of everything above the card grid (title, hint, search, topics, count, margins).
pub const GALLERY_CHROME_H: f32 = 270.0;
/// Widest gallery.
pub const GALLERY_MAX_W: f32 = 1520.0;
pub const CARD_W: f32 = 366.0;
pub const CARD_H: f32 = 176.0;
pub const CARD_GAP: f32 = 12.0;

/// Number of card columns that fit in `GALLERY_W`.
pub fn gallery_columns() -> usize {
    columns_for(GALLERY_W)
}

/// Number of card columns that fit in a grid `w` wide.
pub fn columns_for(w: f32) -> usize {
    (((w + CARD_GAP) / (CARD_W + CARD_GAP)).floor() as usize).max(1)
}

/// Width of the gallery's card grid in a window `screen_w` wide: as many whole columns as fit in 90 % of it.
pub fn gallery_width(screen_w: f32) -> f32 {
    let room = (screen_w * 0.9 - 40.0).clamp(GALLERY_W, GALLERY_MAX_W);
    let cols = columns_for(room);
    (cols as f32 * (CARD_W + CARD_GAP) - CARD_GAP).max(GALLERY_W)
}

/// Distinct components of an example (populations, then synapses), at most `max`.
pub fn example_components(ex: &ExampleEntry, max: usize) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    if let Ok(doc) = &ex.doc {
        for p in doc.populations.values() {
            if !v.contains(&p.component) {
                v.push(p.component.clone());
            }
        }
        for j in doc.projections.values() {
            if !v.contains(&j.synapse) {
                v.push(j.synapse.clone());
            }
        }
    }
    v.truncate(max);
    v
}

fn elided(p: &egui::Painter, text: &str, font: egui::FontId, color: egui::Color32, max_w: f32, rows: usize) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::single_section(text.to_string(), egui::TextFormat::simple(font, color));
    job.wrap = egui::text::TextWrapping { max_width: max_w, max_rows: rows, break_anywhere: false, overflow_character: Some('\u{2026}') };
    p.layout_job(job)
}

/// Search text and tag filter of the gallery (kept in egui memory between frames).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GalleryFilter {
    pub text: String,
    pub tag: Option<String>,
}

/// A tag as people read it: `firing_patterns` -> `firing patterns`.
pub fn tag_label(tag: &str) -> String {
    match tag {
        "f_i_curve" => "f-I curve".into(),
        "synapses" => "links".into(),
        "oscillation" => "rhythm".into(),
        _ => tag.replace('_', " "),
    }
}

/// The topics a newcomer knows from the Path, shown first in this order (DN17): single neuron, links, timing,
/// rhythm, learning.
const PLAIN_TOPICS: [&str; 5] = ["single_neuron", "synapses", "timing", "oscillation", "learning"];

/// Does `ex` match the filter? Text matches title, one-liner, tags and slug (case-insensitive, every word).
pub fn matches(ex: &ExampleEntry, f: &GalleryFilter) -> bool {
    if let Some(t) = &f.tag {
        if !ex.meta.tags.iter().any(|x| x == t) {
            return false;
        }
    }
    let tags = ex.meta.tags.iter().map(|t| format!("{} {}", tag_label(t), t.replace('_', " "))).collect::<Vec<_>>().join(" ");
    let hay = format!("{} {} {tags} {}", ex.meta.title, ex.meta.one_line, ex.slug.replace('_', " ")).to_lowercase();
    f.text.split_whitespace().all(|w| hay.contains(&w.to_lowercase()))
}

/// Tags with how many examples use them: the plain topics first, then the others by use (most used first, then by
/// name).
pub fn tags_by_use(examples: &[ExampleEntry]) -> Vec<(String, usize)> {
    let mut m: std::collections::BTreeMap<String, usize> = Default::default();
    for e in examples {
        for t in &e.meta.tags {
            *m.entry(t.clone()).or_default() += 1;
        }
    }
    let mut v: Vec<(String, usize)> = m.into_iter().collect();
    let plain = |t: &str| PLAIN_TOPICS.iter().position(|p| *p == t).unwrap_or(PLAIN_TOPICS.len());
    v.sort_by(|a, b| plain(&a.0).cmp(&plain(&b.0)).then(b.1.cmp(&a.1)).then(a.0.cmp(&b.0)));
    v
}

/// Some(i) = Open clicked. A centred opaque modal with a dimmed backdrop, sized to the window, with a search box
/// and tag filters (P2-18).
pub fn gallery_window(ctx: &egui::Context, open: &mut bool, examples: &[ExampleEntry]) -> Option<usize> {
    let mut picked = None;
    let t = theme::tokens(ctx);
    let screen = ctx.content_rect();
    let fid = egui::Id::unique("examples_gallery_filter");
    let mut filter: GalleryFilter = ctx.data(|d| d.get_temp(fid)).unwrap_or_default();
    let grid_w = gallery_width(screen.width());
    let frame = egui::Frame::new()
        .fill(t.bg_raised)
        .stroke(if t.name == "high_contrast" { egui::Stroke::new(1.5, t.line_strong) } else { egui::Stroke::new(1.0, t.line) })
        .corner_radius(egui::CornerRadius::same(theme::R_LG))
        .inner_margin(egui::Margin::same(20))
        .shadow(theme::window_shadow(&t));
    let modal = egui::Modal::new(egui::Id::unique("examples_gallery")).backdrop_color(egui::Color32::from_black_alpha(150)).frame(frame);
    let resp = modal.show(ctx, |ui| {
        ui.set_width(grid_w);
        ui.horizontal(|ui| {
            ui.label(theme::b("Examples").size(18.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::icon_button(ui, Icon::Close, "Close", true, false).clicked() {
                    *open = false;
                }
            });
        });
        ui.label(theme::muted("Pick a network to open. You can change anything you like.", &t));
        ui.add_space(theme::SP_M);
        if examples.is_empty() {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::hover());
                icons::paint(ui.painter(), r.center(), 24.0, Icon::Book, t.text_muted);
                ui.label("No examples yet.");
            });
            return;
        }
        filter_bar(ui, &mut filter, examples);
        ui.add_space(theme::SP_M);
        let shown: Vec<usize> = (0..examples.len()).filter(|i| matches(&examples[*i], &filter)).collect();
        ui.label(theme::muted(if shown.len() == examples.len() { format!("{} examples", examples.len()) } else { format!("{} of {} examples", shown.len(), examples.len()) }, &t));
        ui.add_space(theme::SP_S);
        if shown.is_empty() {
            ui.label("No example matches. Try another word or pick All topics.");
            return;
        }
        let grid_h = grid_height(shown.len(), grid_w);
        // the grid takes the rest of 85 % of the window (the modal does not grow on its own)
        let max_h = (screen.height() * 0.85 - GALLERY_CHROME_H).max(CARD_H + 20.0);
        egui::ScrollArea::vertical().max_height(max_h).min_scrolled_height(max_h.min(grid_h)).auto_shrink([false, true]).show(ui, |ui| {
            if let Some(i) = card_grid(ui, &t, examples, &shown, grid_w, Some(widgets::Kind::Primary)) {
                picked = Some(i);
            }
        });
    });
    ctx.data_mut(|d| d.insert_temp(fid, filter));
    if resp.should_close() {
        *open = false;
    }
    if picked.is_some() {
        *open = false;
    }
    picked
}

/// The search box and topic filters of the gallery.
pub fn filter_bar(ui: &mut egui::Ui, filter: &mut GalleryFilter, examples: &[ExampleEntry]) {
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut filter.text).hint_text("Search examples: words from the title or a topic").desired_width(320.0));
        if !filter.text.is_empty() && widgets::button_small(ui, widgets::Kind::Ghost, None, "Clear", true).clicked() {
            filter.text.clear();
        }
    });
    ui.add_space(theme::SP_S);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
        if ui.selectable_label(filter.tag.is_none(), "All topics").clicked() {
            filter.tag = None;
        }
        for (tag, n) in tags_by_use(examples) {
            let on = filter.tag.as_deref() == Some(tag.as_str());
            if ui.selectable_label(on, format!("{} ({n})", tag_label(&tag))).clicked() {
                filter.tag = if on { None } else { Some(tag.clone()) };
            }
        }
    });
}

/// Height of a card grid of `n` cards in `grid_w`.
pub fn grid_height(n: usize, grid_w: f32) -> f32 {
    (n.div_ceil(columns_for(grid_w)) as f32 * (CARD_H + CARD_GAP) - CARD_GAP).max(0.0)
}

/// The cards of `shown` (indices into `examples`) in a grid `grid_w` wide; Some(i) = Open clicked.
/// Every part of the example runs on the built-in engine.
pub fn runs_on_ref(ex: &ExampleEntry) -> bool {
    ex.doc.is_ok() && example_components(ex, usize::MAX).iter().all(|c| crate::problems::REF_SUPPORTED.contains(&c.as_str()))
}

/// Shown on an example card's disabled Open while only the built-in engine runs.
pub const NEEDS_FULL_ENGINE: &str = "Needs the full engine";

pub fn card_grid(ui: &mut egui::Ui, t: &theme::Tokens, examples: &[ExampleEntry], shown: &[usize], grid_w: f32, open: Option<widgets::Kind>) -> Option<usize> {
    let cols = columns_for(grid_w);
    let (grid, _) = ui.allocate_exact_size(egui::vec2(grid_w, grid_height(shown.len(), grid_w)), egui::Sense::hover());
    let mut picked = None;
    for (k, i) in shown.iter().enumerate() {
        let (col, row) = (k % cols, k / cols);
        let card = Rect::from_min_size(grid.min + egui::vec2(col as f32 * (CARD_W + CARD_GAP), row as f32 * (CARD_H + CARD_GAP)), egui::vec2(CARD_W, CARD_H));
        if ui.is_rect_visible(card) && card_ui(ui, t, card, &examples[*i], open) {
            picked = Some(*i);
        }
    }
    picked
}

/// `open` None: the card can't open here (its parts need the full engine); a plain badge stands where Open is.
fn card_ui(ui: &mut egui::Ui, t: &theme::Tokens, card: Rect, ex: &ExampleEntry, open: Option<widgets::Kind>) -> bool {
    let p = ui.painter().clone();
    let fill = if t.dark { t.bg_sunken } else { t.bg_base };
    let r = egui::CornerRadius::same(theme::R_LG);
    p.rect(card, r, fill, egui::Stroke::new(1.0, t.line), egui::StrokeKind::Inside);
    let comps = example_components(ex, 4);
    let inner = card.shrink(14.0);
    // component tiles, top right
    let mut tiles_w = 0.0;
    for (k, c) in comps.iter().enumerate().rev() {
        let ic = icons::comp_icon(c, bionet_core::ir::Kind::Neuron);
        let rect = Rect::from_min_size(egui::pos2(inner.max.x - 16.0 - tiles_w, inner.min.y + 4.0), egui::vec2(16.0, 16.0));
        icons::paint_comp_tile(&p, rect, ic, ic.kind(), t, false);
        tiles_w += 20.0;
        let _ = k;
    }
    // titles get two lines (P2-18); the one-liner follows the title
    let title_w = inner.width() - tiles_w - 4.0;
    let tg = elided(&p, &ex.meta.title, egui::FontId::new(15.0, theme::bold()), t.text, title_w, 2);
    let th = tg.size().y;
    p.galley(egui::pos2(inner.min.x, inner.min.y + 2.0), tg, t.text);
    let one_rows = if th > 24.0 { 1 } else { 2 };
    let og = elided(&p, &ex.meta.one_line, egui::FontId::proportional(13.0), t.text_muted, inner.width(), one_rows);
    p.galley(egui::pos2(inner.min.x, inner.min.y + 6.0 + th), og, t.text_muted);
    paint_difficulty(&p, egui::pos2(inner.min.x, inner.min.y + 85.0), ex.meta.difficulty, t);
    // tags (shown as words): at most 2 rows, leaving room for the Open button
    let max_w = inner.width() - 84.0;
    let font = egui::FontId::new(12.0, theme::bold());
    let (mut x, mut y, mut row) = (0.0f32, inner.min.y + 100.0, 0);
    let mut shown = 0;
    for (k, tag) in ex.meta.tags.iter().enumerate() {
        let w = p.layout_no_wrap(tag_label(tag), font.clone(), t.text_muted).size().x + 16.0;
        if x + w > max_w && x > 0.0 {
            row += 1;
            x = 0.0;
            y += 24.0;
        }
        let remaining = ex.meta.tags.len() - k;
        let more_w = 36.0;
        if row >= 2 || (row == 1 && x + w + more_w > max_w && remaining > 1) {
            let rect = Rect::from_min_size(egui::pos2(inner.min.x + x, y), egui::vec2(more_w, 20.0));
            p.rect(rect, egui::CornerRadius::same(10), t.bg_sunken, egui::Stroke::new(1.0, t.line), egui::StrokeKind::Inside);
            p.text(rect.center(), egui::Align2::CENTER_CENTER, format!("+{remaining}"), font.clone(), t.text_muted);
            break;
        }
        let rect = Rect::from_min_size(egui::pos2(inner.min.x + x, y), egui::vec2(w, 20.0));
        p.rect(rect, egui::CornerRadius::same(10), t.bg_sunken, egui::Stroke::new(1.0, t.line), egui::StrokeKind::Inside);
        p.text(rect.center(), egui::Align2::CENTER_CENTER, tag_label(tag), font.clone(), t.text_muted);
        x += w + 6.0;
        shown += 1;
    }
    let _ = shown;
    // Open button at the card's bottom-right
    let Some(open) = open else {
        let f = egui::FontId::new(12.0, theme::bold());
        let w = p.layout_no_wrap(NEEDS_FULL_ENGINE.into(), f.clone(), t.text_muted).size().x + 16.0;
        let rect = Rect::from_min_size(inner.right_bottom() - egui::vec2(w, 22.0), egui::vec2(w, 22.0));
        p.rect(rect, egui::CornerRadius::same(11), t.bg_sunken, egui::Stroke::new(1.0, t.line), egui::StrokeKind::Inside);
        p.text(rect.center(), egui::Align2::CENTER_CENTER, NEEDS_FULL_ENGINE, f, t.text_muted);
        return false;
    };
    let mut clicked = false;
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::bottom_up(egui::Align::Max)));
    let r = widgets::button(&mut child, open, None, "Open", ex.doc.is_ok());
    let r = match &ex.doc {
        Err(e) => r.on_disabled_hover_text(format!("This example has a mistake: {e}")),
        Ok(_) => r,
    };
    if r.clicked() {
        clicked = true;
    }
    clicked
}

/// The one difficulty scale of Home (examples and challenges): three dots and Easy / Medium / Hard, left-centred at
/// `at`. Anything above 3 reads as Hard.
pub fn paint_difficulty(p: &egui::Painter, at: egui::Pos2, level: u8, t: &theme::Tokens) {
    let d = level.clamp(1, 3) as usize;
    for k in 0..3 {
        let c = egui::pos2(at.x + 4.0 + k as f32 * 14.0, at.y);
        if k < d {
            p.circle_filled(c, 4.0, t.text_muted);
        } else {
            p.circle_stroke(c, 3.5, egui::Stroke::new(1.5, t.input_border));
        }
    }
    p.text(egui::pos2(at.x + 48.0, at.y), egui::Align2::LEFT_CENTER, ["Easy", "Medium", "Hard"][d - 1], egui::FontId::proportional(12.0), t.text);
}

/// "What to watch" note at the canvas's right-top corner.
pub fn what_to_watch_note(ctx: &egui::Context, canvas: Rect, ex: &ExampleEntry, open: &mut bool) {
    let t = theme::tokens(ctx);
    egui::Area::new(egui::Id::unique("watch_note"))
        .order(egui::Order::Foreground)
        .pivot(egui::Align2::RIGHT_TOP)
        .fixed_pos(canvas.right_top() + egui::vec2(-12.0, 12.0))
        .show(ctx, |ui| {
            widgets::overlay_frame(&t).show(ui, |ui| {
                ui.set_max_width(300.0);
                ui.horizontal(|ui| {
                    ui.label(theme::b("What to watch"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::icon_button_sized(ui, Icon::Close, "Hide this note", true, false, 24.0, 12.0).clicked() {
                            *open = false;
                        }
                    });
                });
                ui.label(&ex.meta.what_to_watch);
                if !ex.meta.try_this.is_empty() {
                    ui.label(theme::b("Try this:"));
                    for tt in &ex.meta.try_this {
                        ui.label(format!("\u{2022} {tt}"));
                    }
                }
            });
        });
}

#[cfg(all(test, feature = "mock"))]
mod tests {
    use super::*;

    #[test]
    fn gallery_grows_with_the_window_and_filters() {
        assert_eq!(columns_for(gallery_width(1024.0)), 2);
        assert!(columns_for(gallery_width(1600.0)) >= 3, "{}", gallery_width(1600.0));
        assert!(gallery_width(1600.0) <= 1600.0 * 0.9);
        let ex = load_examples();
        if ex.is_empty() {
            return;
        }
        let all = GalleryFilter::default();
        assert_eq!(ex.iter().filter(|e| matches(e, &all)).count(), ex.len());
        let (tag, n) = tags_by_use(&ex)[0].clone();
        let by_tag = GalleryFilter { tag: Some(tag.clone()), ..Default::default() };
        assert_eq!(ex.iter().filter(|e| matches(e, &by_tag)).count(), n);
        let word = ex[0].meta.title.split_whitespace().max_by_key(|w| w.len()).unwrap().to_uppercase();
        let by_text = GalleryFilter { text: word.clone(), ..Default::default() };
        let hits: Vec<&ExampleEntry> = ex.iter().filter(|e| matches(e, &by_text)).collect();
        assert!(hits.iter().any(|e| e.slug == ex[0].slug), "{word}");
        assert!(hits.len() < ex.len(), "a title word narrows the list");
        assert_eq!(tag_label("firing_patterns"), "firing patterns");
        let order: Vec<String> = tags_by_use(&ex).into_iter().take(5).map(|(t, _)| tag_label(&t)).collect();
        assert_eq!(order, ["single neuron", "links", "timing", "rhythm", "learning"], "plain topics first");
        let by_old_name = GalleryFilter { text: "synapses".into(), ..Default::default() };
        assert!(ex.iter().any(|e| matches(e, &by_old_name)), "a tag is still found by its own name");
    }
    use crate::engine::EngineClient;
    use crate::mock::{ManualClock, MockEngine};
    use bionet_proto::{Command, Event};

    #[test]
    fn every_example_loads_and_builds() {
        let ex = load_examples();
        if ex.is_empty() {
            eprintln!("no examples embedded");
            return;
        }
        let (cat, _) = crate::library::load_catalog();
        let mut dc = bionet_doc::Catalog::new();
        for ir in cat.all() {
            dc.insert(ir.clone());
        }
        for e in &ex {
            assert!(!e.meta.title.is_empty());
            let doc = e.doc.as_ref().unwrap_or_else(|er| panic!("{}: {er}", e.slug));
            doc.compile(&dc).unwrap_or_else(|er| panic!("{}: {er:?}", e.slug));
            let l = crate::docio::document_to_model(doc, e.view.as_ref(), &cat).unwrap_or_else(|er| panic!("{}: {er}", e.slug));
            let spec = l.model.to_spec();
            let used: Vec<String> = spec.pops.iter().map(|p| p.component.clone()).chain(spec.projs.iter().map(|j| j.synapse.clone())).collect();
            let mut eng = MockEngine::new(Box::new(ManualClock::new()));
            eng.send(Command::Hello { protocol: bionet_proto::PROTOCOL_VERSION });
            let mut ids = used.clone();
            ids.sort();
            ids.dedup();
            for id in &ids {
                eng.send(Command::LoadComponent(cat.get(id).unwrap().clone()));
            }
            eng.send(Command::Build(spec.clone()));
            let mut built = false;
            while let Some(ev) = eng.try_recv() {
                match ev {
                    Event::Built { .. } => built = true,
                    Event::Error { code, message } => panic!("{}: {code}: {message}", e.slug),
                    _ => {}
                }
            }
            assert!(built, "{}", e.slug);
            #[cfg(feature = "mock")]
            if used.iter().all(|u| crate::problems::REF_SUPPORTED.contains(&u.as_str())) {
                let mut rc = crate::refclient::RefClient::new(Box::new(ManualClock::new()));
                for id in &ids {
                    rc.send(Command::LoadComponent(cat.get(id).unwrap().clone()));
                }
                rc.send(Command::Build(spec));
                let mut ok = false;
                while let Some(ev) = rc.try_recv() {
                    match ev {
                        Event::Built { .. } => ok = true,
                        Event::Error { code, message } => panic!("{} (ref): {code}: {message}", e.slug),
                        _ => {}
                    }
                }
                assert!(ok);
            }
        }
    }
}
