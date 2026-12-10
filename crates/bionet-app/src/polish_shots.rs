//! Polish-B usability scenes (docs/usability findings P0-2 .. P3-25): the whole app headless, one scene per finding,
//! rendered before and after the fixes. `polish_scenes` writes `<dir>/<theme>/<scene>.png` with
//! `BIONET_POLISH_SHOTS=<dir>` (default: a temp folder).
use crate::headless::Headless;
use crate::shot::{collect_texts, render, Image};
use crate::theme::ThemeChoice;
use crate::tutorial;
use egui::{pos2, vec2, Rect};
use std::path::Path;

pub const SCENES: [&str; 17] = [
    "pb_dock_pages",
    "pb_empty",
    "pb_empty_900",
    "pb_t01_01",
    "pb_t03_09",
    "pb_challenge",
    "pb_gallery",
    "pb_topbar_1024",
    "pb_synfire",
    "pb_course_map",
    "pb_settings_light",
    "pb_engine_hung",
    "pb_instr_fi",
    "pb_instr_space_time",
    "pb_changed_after_build",
    "pb_needs_julia_reader",
    "pb_keyboard_help",
];

/// One Reference page per unit, then the two pages of the original report (unit 5 matrix, unit 6 myelin).
pub const DOCK_PAGES: [&str; 10] = [
    "t00_01_welcome",
    "t01_01_computing_element",
    "t02_08_euler_methods",
    "t03_09_stable_integration",
    "t04_06_hh_numerics",
    "t05_07_backward_euler",
    "t06_06_myelinated_axon",
    "t07_08_fhn_hopf",
    "t05_13_tridiagonal",
    "t06_09_hines_algorithm",
];

fn example_index(h: &Headless, slug: &str) -> Option<usize> {
    h.app.examples.iter().position(|e| e.slug == slug)
}

/// Open each page of `pages` in the Reference reader, a few frames apart (the dock grew page by page).
pub fn open_pages(h: &mut Headless, pages: &[&str]) -> Vec<(String, f32, f32)> {
    let mut widths = Vec::new();
    for id in pages {
        tutorial::open_reference(&mut h.app, id, None, None);
        h.frames(6);
        let dock_w = h.screen.right() - h.app.canvas_rect.right();
        widths.push((id.to_string(), h.app.canvas_rect.width(), dock_w));
    }
    widths
}

pub fn build(name: &str, theme: ThemeChoice) -> Result<Headless, String> {
    let ref_scene = !matches!(name, "pb_keyboard_help" | "pb_empty" | "pb_empty_900" | "pb_gallery" | "pb_topbar_1024" | "pb_settings_light" | "pb_engine_hung");
    let mut h = if name == "pb_engine_hung" {
        let clock = crate::mock::ManualClock::new();
        let c2 = clock.clone();
        let make_ref: Box<dyn FnOnce() -> Box<dyn crate::engine::EngineClient>> = Box::new(move || Box::new(crate::refclient::RefClient::new(Box::new(c2))));
        let fb = crate::hostclient::FallbackClient::new(Some(Box::new(crate::headless::SilentEngine)), make_ref);
        Headless::with_engine(Box::new(fb), clock)
    } else if ref_scene {
        Headless::with_ref()
    } else {
        Headless::new()
    };
    h = h.themed(theme);
    h.frames(5);
    match name {
        "pb_dock_pages" => {
            tutorial::debug_open_tutorial(&mut h.app);
            h.frames(2);
            open_pages(&mut h, &DOCK_PAGES);
        }
        "pb_empty" => {}
        "pb_empty_900" => {
            h.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 600.0));
        }
        "pb_t01_01" | "pb_needs_julia_reader" => {
            let id = if name == "pb_t01_01" { "t01_01_computing_element".to_string() } else {
                tutorial::debug_open_tutorial(&mut h.app);
                h.frames(2);
                h.app.tutorial.gated.iter().find(|(_, g)| g.lesson.is_some() && g.julia).map(|(k, _)| k.clone()).ok_or("no Julia lesson")?
            };
            tutorial::debug_open_lesson(&mut h.app, &id);
            h.app.show_dock_tab(crate::sidedock::DockTab::Reference);
        }
        "pb_t03_09" => {
            tutorial::debug_open_lesson(&mut h.app, "t03_09_stable_integration");
            h.app.show_dock_tab(crate::sidedock::DockTab::Reference);
        }
        "pb_challenge" => {
            h.app.start_lesson(1)?;
            h.app.debug_mark_done_until(11);
            h.app.lesson_goto(11);
            h.app.dock_tab = crate::sidedock::DockTab::Lesson;
        }
        "pb_gallery" => h.app.show_gallery = true,
        "pb_topbar_1024" => {
            h.set_width(1024.0);
            h.app.load_demo();
        }
        "pb_synfire" => {
            let i = example_index(&h, "synfire_chain").ok_or("no synfire_chain example")?;
            h.app.request(crate::filemenu::PendingAction::OpenExample(i));
            h.app.show_watch_note = false;
            h.frames(3);
            h.app.transport.speed_slider = 1.0;
            h.app.run_transport(crate::transport::TransportCmd::Run);
            h.frames(90);
            h.app.run_transport(crate::transport::TransportCmd::Pause);
            h.frames(3);
        }
        "pb_course_map" => tutorial::debug_open_tutorial(&mut h.app),
        "pb_keyboard_help" => h.app.show_help = true,
        "pb_settings_light" => h.app.show_settings = true,
        "pb_engine_hung" => {
            // 20 s of wall time with an engine that never answers; Lab tools users choose, learners never see it
            h.app.workspace = crate::workspace::Workspace::Research;
            h.time += 20.0;
            h.frames(3);
        }
        "pb_changed_after_build" => {
            h.app.load_demo();
            h.frames(2);
            h.app.run_transport(crate::transport::TransportCmd::Build);
            h.frames(4);
            if let Some(p) = h.app.model.pops.values_mut().next() {
                p.size += 1;
            }
        }
        other => return Err(format!("unknown scene {other}")),
    }
    h.frames(4);
    h.settle(4, 40);
    Ok(h)
}

/// (texts, image) of a scene; instrument scenes come from `instruments::shots`.
pub fn render_scene(name: &str, theme: ThemeChoice) -> Result<(Vec<String>, Image), String> {
    if let Some(instr) = name.strip_prefix("pb_") .filter(|n| n.starts_with("instr_")) {
        return crate::instruments::shots::render_scene(instr, theme);
    }
    let h = build(name, theme)?;
    Ok((collect_texts(&h.last_shapes), render(&h)))
}

/// Render every scene (dark; `pb_settings_light` in light) into `dir`; returns the problems.
pub fn write_all(dir: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    let _ = std::fs::create_dir_all(dir);
    for name in SCENES {
        let theme = if name.ends_with("_light") { ThemeChoice::Light } else { ThemeChoice::Dark };
        match render_scene(name, theme) {
            Err(e) => problems.push(format!("{name}: {e}")),
            Ok((_, img)) => {
                if let Err(e) = std::fs::write(dir.join(format!("{name}.png")), crate::shot::encode_png(&img)) {
                    problems.push(format!("{name}: {e}"));
                }
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Polish item 6: at 900 and 1024 px windows the plot cards' empty-state texts are readable (fully visible,
    /// at most 4 lines, never one word per line) and the spikes legend never shows a clipped "+3 mo".
    #[test]
    fn plots_readable_in_narrow_windows() {
        for (w, demo) in [(900.0, false), (900.0, true), (1024.0, false), (1024.0, true)] {
            let mut h = Headless::new();
            h.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w, if w < 1000.0 { 600.0 } else { 768.0 }));
            h.frames(5);
            if demo {
                h.app.load_demo();
            }
            h.frames(4);
            h.settle(4, 40);
            let vis = crate::shot::visible_texts(&h.last_shapes, h.screen);
            let all = collect_texts(&h.last_shapes);
            let at = format!("{w} px, demo {demo}");
            // a 600 px high window shows the Scope as one card at a time (Spikes | Voltage tabs, D16)
            let short = h.screen.height() < crate::workspace::SHORT_BELOW_H;
            let notes: &[crate::plots::EmptyTexts] = match (demo, short) {
                (true, false) => &[crate::plots::RASTER_PRESS_RUN, crate::plots::VOLTAGE_EMPTY],
                (false, false) => &[crate::plots::RASTER_EMPTY, crate::plots::VOLTAGE_EMPTY],
                (true, true) => &[crate::plots::RASTER_PRESS_RUN],
                (false, true) => &[crate::plots::RASTER_EMPTY],
            };
            if short {
                assert!(vis.iter().any(|(t, _)| t == "Voltage"), "{at}: the Voltage tab is shown");
            }
            for (long, short, tiny) in notes {
                let shown = vis.iter().find(|(t, _)| t == long || t == short || t == tiny);
                let (_, r) = shown.unwrap_or_else(|| panic!("{at}: empty-state text {short:?} not fully visible; all texts: {all:?}"));
                assert!(r.height() <= 4.0 * 16.0, "{at}: {short:?} wraps to {} px", r.height());
            }
            for line in galley_lines(&h.last_shapes) {
                for (long, short, tiny) in notes {
                    for t in [long, short, tiny] {
                        if line.0 == *t {
                            for row in &line.1 {
                                assert!(row.split_whitespace().all(|tok| t.split_whitespace().any(|w| w == tok)), "{at}: {t:?} breaks a word: row {row:?} of {:?}", line.1);
                            }
                        }
                    }
                }
            }
            for t in &all {
                if t.starts_with('+') && t[1..].chars().next().is_some_and(|c| c.is_ascii_digit()) {
                    assert!(t.ends_with(" more") || t[1..].chars().all(|c| c.is_ascii_digit()), "{at}: legend label {t:?}");
                    assert!(vis.iter().any(|(v, _)| v == t), "{at}: legend label {t:?} clipped");
                }
            }
        }
    }

    /// (galley text, its rows as strings) of every text shape.
    fn galley_lines(shapes: &[egui::epaint::ClippedShape]) -> Vec<(String, Vec<String>)> {
        fn walk(s: &egui::Shape, out: &mut Vec<(String, Vec<String>)>) {
            match s {
                egui::Shape::Vec(v) => v.iter().for_each(|x| walk(x, out)),
                egui::Shape::Text(t) => {
                    let text: Vec<char> = t.galley.text().chars().collect();
                    let mut rows = Vec::new();
                    let mut i = 0;
                    for r in &t.galley.rows {
                        let n = r.char_count_including_newline().0;
                        rows.push(text[i.min(text.len())..(i + n).min(text.len())].iter().collect());
                        i += n;
                    }
                    out.push((t.galley.text().to_string(), rows));
                }
                _ => {}
            }
        }
        let mut out = Vec::new();
        for c in shapes {
            walk(&c.shape, &mut out);
        }
        out
    }

    #[test]
    fn plot_empty_texts_and_legend_labels() {
        let ww = |s: &str| s.chars().count() as f32 * 7.0;
        assert_eq!(crate::plots::empty_text(crate::plots::VOLTAGE_EMPTY, 400.0, &ww), crate::plots::VOLTAGE_EMPTY.0);
        assert_eq!(crate::plots::empty_text(crate::plots::VOLTAGE_EMPTY, 130.0, &ww), crate::plots::VOLTAGE_EMPTY.1);
        assert_eq!(crate::plots::empty_text(crate::plots::VOLTAGE_EMPTY, 50.0, &ww), crate::plots::VOLTAGE_EMPTY.2);
        // a word wider than the line moves to a shorter text ("voltage" does not fit 150 px at 25 px/char)
        let wide = |s: &str| s.chars().count() as f32 * 25.0;
        assert_ne!(crate::plots::empty_text(crate::plots::VOLTAGE_EMPTY, 150.0, &wide), crate::plots::VOLTAGE_EMPTY.0);
        let w = |s: &str| s.len() as f32 * 7.0;
        assert_eq!(crate::plots::legend_more_label(3, 100.0, &w).as_deref(), Some("+3 more"));
        assert_eq!(crate::plots::legend_more_label(3, 30.0, &w).as_deref(), Some("+3"));
        assert_eq!(crate::plots::legend_more_label(3, 5.0, &w), None);
    }

    #[test]
    fn polish_scenes() {
        let dir = std::env::var_os("BIONET_POLISH_SHOTS").map(std::path::PathBuf::from).unwrap_or_else(|| std::env::temp_dir().join("bionet-polish-shots"));
        let problems = write_all(&dir);
        assert!(problems.is_empty(), "{problems:#?}");
        eprintln!("polish scenes written to {}", dir.display());
    }

    use crate::canvas::{header_layout, HeaderLayout};
    use egui::epaint::Shape;

    /// (text, screen rect, clip rect) of every text shape.
    fn text_rects(h: &Headless) -> Vec<(String, Rect, Rect)> {
        fn walk(s: &Shape, clip: Rect, out: &mut Vec<(String, Rect, Rect)>) {
            match s {
                Shape::Vec(v) => v.iter().for_each(|x| walk(x, clip, out)),
                Shape::Text(t) => out.push((t.galley.text().to_string(), t.visual_bounding_rect(), clip)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        for c in &h.last_shapes {
            walk(&c.shape, c.clip_rect, &mut out);
        }
        out
    }

    /// P0-2: one Reference page per unit (and the two pages of the report) never squeeze the canvas, the dock stays
    /// within its cap and does not grow page by page.
    #[test]
    fn dock_stays_capped_over_eight_reference_pages() {
        let mut h = Headless::with_ref();
        h.frames(5);
        tutorial::debug_open_tutorial(&mut h.app);
        h.frames(3);
        let cap = crate::app::dock_max_width(h.screen.width());
        let widths = open_pages(&mut h, &DOCK_PAGES);
        let first = widths[0].2;
        for (id, canvas_w, dock_w) in &widths {
            assert!(*canvas_w > 400.0, "{id}: canvas only {canvas_w} px wide: {widths:?}");
            assert!(*dock_w <= cap + 1.0, "{id}: dock {dock_w} px > cap {cap}: {widths:?}");
            assert!((dock_w - first).abs() < 2.0, "{id}: the dock grew from {first} to {dock_w} px: {widths:?}");
        }
        // the same pages again: nothing moves
        let again = open_pages(&mut h, &DOCK_PAGES[..3]);
        for ((id, c0, d0), (_, c1, d1)) in widths.iter().zip(&again) {
            assert!((c0 - c1).abs() < 1.0 && (d0 - d1).abs() < 1.0, "{id}: {c0}/{d0} -> {c1}/{d1}");
        }
    }

    #[test]
    fn dock_cap_formula() {
        assert_eq!(crate::app::dock_max_width(1600.0), 720.0);
        assert_eq!(crate::app::dock_max_width(500.0), crate::app::DOCK_MIN_W);
    }

    /// P0-2 / P1-5: the empty-canvas overlay draws only inside the canvas (no spill over the course list), also at
    /// 900 x 600 with the course map open, and offers one primary entry point.
    #[test]
    fn empty_overlay_stays_inside_the_canvas() {
        for (w, hgt, course) in [(1600.0, 1000.0, false), (900.0, 600.0, true), (1600.0, 1000.0, true)] {
            let mut h = Headless::new();
            h.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w, hgt));
            h.frames(5);
            if course {
                tutorial::debug_open_tutorial(&mut h.app);
            }
            h.frames(4);
            let canvas = h.app.canvas_rect.expand(1.0);
            for (t, r, clip) in text_rects(&h) {
                if clip.intersects(h.app.canvas_rect) && (["Your canvas is empty", crate::onboarding::EMPTY_TITLE, "Look at examples", "Load demo network"].contains(&t.as_str()) || t.starts_with("Build a network") || t.starts_with("Browse ")) {
                    let visible = r.intersect(clip);
                    assert!(visible.is_negative() || canvas.contains_rect(visible), "{w}x{hgt} course {course}: {t:?} at {r:?} (clip {clip:?}) outside the canvas {canvas:?}");
                }
            }
        }
    }

    #[test]
    fn one_primary_entry_point() {
        let mut h = Headless::new();
        h.frames(6);
        let texts = collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t == crate::onboarding::EMPTY_TITLE), "{texts:?}");
        for old in ["Start lesson 1", "Play the book", "Start the course", "Start learning", "Sandbox", "Analyze"] {
            assert!(!texts.iter().any(|t| t == old), "{old} still on the bench");
        }
        // one way back to the lessons: Home in the bench bar
        assert!(texts.iter().any(|t| t == "Home"), "{texts:?}");
        h.app.go_home();
        h.frames(3);
        assert!(collect_texts(&h.last_shapes).iter().any(|t| t == "COURSE"), "Home shows the course");
    }

    /// P1-8: during the 40 Hz challenge the Problems panel offers no "push" fix for the lesson's cells, is collapsed,
    /// and opens again after the lesson.
    #[test]
    fn lesson_problems_never_contradict_the_task() {
        let mut h = Headless::with_ref();
        h.frames(5);
        h.app.start_lesson(1).unwrap();
        h.app.debug_mark_done_until(11);
        h.app.lesson_goto(11);
        h.frames(4);
        assert!(!h.app.problems_open, "collapsed during the lesson");
        assert!(h.app.problems.iter().all(|p| !crate::problems::LESSON_SILENT_CODES.contains(&p.code)), "{:?}", h.app.problems);
        assert!(h.app.problems.iter().all(|p| p.fix.as_ref().is_none_or(|(l, _)| !l.contains("push"))), "{:?}", h.app.problems);
        let texts = collect_texts(&h.last_shapes);
        assert!(!texts.iter().any(|t| t.contains("300 pA")), "{texts:?}");
        h.app.leave_lesson();
        h.frames(3);
        assert!(h.app.problems_open, "open again after the lesson");
    }

    /// P1-3 (b): a read-only lesson shows one friendly note, no red engine errors with component ids.
    #[test]
    fn read_only_lesson_has_one_friendly_note() {
        let h = build("pb_needs_julia_reader", ThemeChoice::Dark).unwrap();
        let texts = collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t.starts_with("Reading mode.")), "{texts:?}");
        assert!(h.app.problems.iter().all(|p| p.code != "P009"), "{:?}", h.app.problems);
        assert!(!texts.iter().any(|t| t.contains("could not start Julia") || t.contains("Swap in one of those") || t.contains("Needs Julia")), "{texts:?}");
    }

    /// P1-9: no "changed" note before the first build; a neutral one after a change.
    #[test]
    fn rebuild_note_only_after_a_build() {
        let has = |h: &Headless| collect_texts(&h.last_shapes).iter().any(|t| t.starts_with("Changed"));
        let mut h = Headless::new();
        h.frames(5);
        h.app.set_lab_tools(true);
        assert!(!has(&h), "empty canvas");
        h.app.load_demo();
        h.frames(3);
        assert!(!has(&h), "a new network that was never built");
        assert!(!collect_texts(&h.last_shapes).iter().any(|t| t.contains("will rebuild")));
        h.app.run_transport(crate::transport::TransportCmd::Build);
        h.frames(4);
        assert!(!has(&h), "just built");
        if let Some(p) = h.app.model.pops.values_mut().next() {
            p.size += 1;
        }
        h.frames(3);
        assert!(has(&h), "changed after the build");
    }

    /// P2-19: names are never cut in card headers; narrow cards get a name tag above.
    #[test]
    fn group_names_are_never_cut() {
        assert_eq!(header_layout(200.0, 60.0, 30.0), HeaderLayout::Full);
        assert_eq!(header_layout(110.0, 60.0, 30.0), HeaderLayout::NameOnly);
        assert_eq!(header_layout(50.0, 60.0, 30.0), HeaderLayout::Above);
        let h = build("pb_synfire", ThemeChoice::Dark).unwrap();
        let canvas = h.app.canvas_rect;
        let names: Vec<String> = h.app.model.pops.values().map(|p| p.name.clone()).collect();
        let rects = text_rects(&h);
        for (t, r, _) in &rects {
            if canvas.contains_rect(*r) {
                assert!(!t.ends_with('\u{2026}'), "cut name on the canvas: {t:?}");
            }
        }
        for n in &names {
            assert!(rects.iter().any(|(t, _, _)| t.starts_with(n.as_str())), "{n} not shown in full: {names:?}");
        }
        // the spike legend never runs into the window buttons
        let seg: Vec<Rect> = rects.iter().filter(|(t, _, _)| t == "100 ms").map(|(_, r, _)| *r).collect();
        assert_eq!(seg.len(), 1);
        for (t, r, _) in &rects {
            if (r.center().y - seg[0].center().y).abs() < 8.0 && t != "100 ms" && t != "500 ms" && t != "2 s" {
                assert!(r.max.x <= seg[0].min.x, "legend {t:?} {r:?} collides with the window buttons {:?}", seg[0]);
            }
        }
    }

    /// P2-20: a hung engine start offers the practice engine, which takes over on request.
    #[test]
    fn hung_engine_offers_the_practice_engine() {
        let mut h = build("pb_engine_hung", ThemeChoice::Dark).unwrap();
        assert_eq!(h.app.status, crate::engine::EngineStatus::Handshaking);
        assert!(collect_texts(&h.last_shapes).iter().any(|t| t == crate::hostclient::USE_PRACTICE_NOW));
        h.app.apply_menu(crate::filemenu::MenuAction::UsePracticeEngine);
        h.frames(6);
        assert_eq!(h.app.engine_name.as_deref(), Some("bionet-ref"));
        assert_eq!(h.app.status, crate::engine::EngineStatus::Ready);
        h.frames(2);
        assert!(!collect_texts(&h.last_shapes).iter().any(|t| t == crate::hostclient::USE_PRACTICE_NOW));
    }

    /// D8: a learner is never asked about engines; a hung start falls back to the built-in engine by itself.
    #[test]
    fn hung_engine_falls_back_for_learners() {
        let clock = crate::mock::ManualClock::new();
        let c2 = clock.clone();
        let make_ref: Box<dyn FnOnce() -> Box<dyn crate::engine::EngineClient>> = Box::new(move || Box::new(crate::refclient::RefClient::new(Box::new(c2))));
        let fb = crate::hostclient::FallbackClient::new(Some(Box::new(crate::headless::SilentEngine)), make_ref);
        let mut h = Headless::with_engine(Box::new(fb), clock);
        h.frames(3);
        h.time += 20.0;
        h.frames(6);
        assert!(!collect_texts(&h.last_shapes).iter().any(|t| t == crate::hostclient::USE_PRACTICE_NOW));
        assert_eq!(h.app.engine_name.as_deref(), Some("bionet-ref"));
    }

    /// P2-18 / P2-11: the gallery shows many cards at 1600 px; the palette shows friendly names.
    #[test]
    fn gallery_shows_more_and_palette_is_friendly() {
        let h = build("pb_gallery", ThemeChoice::Dark).unwrap();
        let cards = crate::shot::card_rects(&h);
        if !h.app.examples.is_empty() {
            assert!(cards.len() >= 9, "only {} cards visible", cards.len());
            let texts = collect_texts(&h.last_shapes);
            assert!(texts.iter().any(|t| t.starts_with("Search examples")), "search box");
            assert!(texts.iter().any(|t| t == "All topics"));
        }
        let h = build("pb_empty", ThemeChoice::Dark).unwrap();
        let texts = collect_texts(&h.last_shapes);
        assert!(["Neuron", "Tiring neuron", "Random spikes", "Steady beat", "One spike"].iter().all(|p| texts.iter().any(|t| t == p)), "the shelf's parts: {texts:?}");
        assert!(!texts.iter().any(|t| t == "adaptive_lif" || t == "izh2007_cond_si"), "raw ids in the palette");
    }

    /// P2-21: course rows show full titles and never overlap their page refs.
    #[test]
    fn course_rows_do_not_collide() {
        let h = build("pb_course_map", ThemeChoice::Dark).unwrap();
        let rects = text_rects(&h);
        let title = "The neuron and its all-or-none spike";
        assert!(rects.iter().any(|(t, _, _)| t == title), "full title shown");
        let pages: Vec<Rect> = rects.iter().filter(|(t, _, _)| t.starts_with("pp. ") || t.starts_with("p. ")).map(|(_, r, _)| *r).collect();
        let titles: Vec<(String, Rect)> = h.app.tutorial.data.manifest.lessons().filter_map(|(_, l)| rects.iter().find(|(t, _, _)| *t == l.title).map(|(t, r, _)| (t.clone(), *r))).collect();
        assert!(titles.len() >= 4, "{} titles: {:?}", titles.len(), titles.iter().map(|x| x.0.clone()).collect::<Vec<_>>());
        for (t, r) in &titles {
            for p in &pages {
                assert!(!r.shrink(0.5).intersects(p.shrink(0.5)), "{t:?} {r:?} runs into page ref {p:?}");
            }
        }
    }

    /// P2-22: the Settings window sits below the top bars and shows "100%".
    #[test]
    fn settings_below_the_menu() {
        let h = build("pb_settings_light", ThemeChoice::Light).unwrap();
        let rects = text_rects(&h);
        let title = rects.iter().find(|(t, _, _)| t == "Settings").map(|(_, r, _)| *r).expect("Settings title");
        assert!(title.min.y >= crate::theme::TOPBAR_MENU_H + crate::theme::TOPBAR_TRANSPORT_H, "{title:?}");
        let texts: Vec<&String> = rects.iter().map(|(t, _, _)| t).collect();
        assert!(texts.iter().any(|t| t.as_str() == "100%"), "{texts:?}");
        assert!(!texts.iter().any(|t| t.contains("100.0%")));
        assert!(texts.iter().any(|t| t.as_str() == crate::settings::BENCH_NOTE), "Light says the bench turns light too");
    }

    /// P1-3 (a): the default installer bundles Julia; a slim flavour stays.
    #[test]
    fn installer_bundles_julia_by_default() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let iss = std::fs::read_to_string(root.join("installer/bionet.iss")).unwrap();
        assert!(iss.contains("#ifndef Slim") && iss.contains("#define BundleJulia"), "BundleJulia must be on unless Slim is defined");
        let ps = std::fs::read_to_string(root.join("scripts/make-installer.ps1")).unwrap();
        assert!(ps.contains("$Flavor = 'bundled'"), "make-installer.ps1 builds the bundled installer by default");
        assert!(ps.contains("slim"), "a slim flavour remains");
        let sources: Vec<&str> = iss.lines().filter(|l| l.trim_start().starts_with("Source:")).collect();
        assert!(sources.iter().all(|l| !l.contains("nnBook2015") && !l.contains("SimTut") && !l.contains("tutorial\\")), "never the book PDF or SimTut: {sources:?}");
    }
}

