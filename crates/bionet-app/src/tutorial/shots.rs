//! Headless screenshot scenes of the Tutorial (feature mock; ui-polish §19 harness, Dark and Light). The whole app runs
//! headless on the in-process practice engine (RefClient), so R0 lessons are playable without Julia.
use crate::headless::Headless;
use crate::shot::{collect_texts, encode_png, render, Image};
use crate::theme::ThemeChoice;
use crate::tutorial::{self, MapView, TutAction};
use std::path::Path;

pub const SCENES: [&str; 13] = [
    "tut_course_map",
    "tut_book_map",
    "tut_reader",
    "tut_explain",
    "tut_overlay",
    "tut_glossary",
    "tut_notes",
    "tut_coming_soon",
    "tut_needs_julia",
    "tut_widgets",
    "tut_lesson",
    "tut_rail",
    "tut_practice",
];

/// First authored lesson (preferred ids first) whose reader satisfies `want`.
fn pick(h: &Headless, preferred: &[&str], want: &dyn Fn(&str) -> bool) -> Option<String> {
    let d = &h.app.tutorial.data;
    preferred
        .iter()
        .map(|s| s.to_string())
        .chain(d.lessons.keys().cloned())
        .find(|id| d.lessons.get(id).and_then(|f| f.reader.as_ref()).is_some_and(|r| want(r)))
}

pub fn expected_texts(name: &str) -> &'static [&'static str] {
    match name {
        "tut_course_map" => &["COURSE", "Start learning", "UNIT 0", "UNIT 1", "Lessons", "Progress", "Glossary", "Notes", "lessons open in reading mode"],
        "tut_book_map" => &["topics done", "Whole course:", "textbook pages", "Extra labs: 0 of", "EXTRA LABS", "goes with lesson 2."],
        "tut_reader" => &["REFERENCE", "Maida, Brain Simulation", "Published figure", "Run it"],
        "tut_explain" => &["EXPLAIN", "Hide"],
        "tut_overlay" => &["matches the published curve", "Typical gap (RMSE)", "Published curve (dashed)"],
        "tut_glossary" => &["key words of the course", "Textbook page:"],
        "tut_notes" => &["Export my notes", "Leaky bucket"],
        "tut_coming_soon" => &["later update"],
        "tut_needs_julia" => &["Reading mode. This lesson's experiments need BioNet's full engine"],
        "tut_widgets" => &["EXPLORER"],
        "tut_lesson" => &["STEP 1 OF", "Next"],
        "tut_rail" => &["COURSE"],
        "tut_practice" => &["Practice version. What differs: "],
        _ => &[],
    }
}

pub fn build_scene(name: &str, theme: ThemeChoice) -> Result<Headless, String> {
    let mut h = Headless::with_ref().themed(theme);
    h.frames(5);
    let act = |h: &mut Headless, a: Vec<TutAction>| tutorial::apply_actions(&mut h.app, a);
    match name {
        "tut_course_map" => tutorial::debug_open_tutorial(&mut h.app),
        "tut_book_map" => {
            tutorial::debug_open_tutorial(&mut h.app);
            h.app.tutorial.selected_unit = 2;
            act(&mut h, vec![TutAction::View(MapView::BookMap)]);
        }
        "tut_reader" | "tut_explain" => {
            h.screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1600.0, 1200.0));
            let id = pick(&h, &["t07_08_fhn_hopf", "t04_02_resting_nernst"], &|r| r.contains("$$") && r.contains("{{figure")).ok_or("no reader with an equation and a figure")?;
            tutorial::open_reference(&mut h.app, &id, None, None);
            if name == "tut_reader" {
                let src = h.app.tutorial.data.lessons[&id].reader.clone().unwrap_or_default();
                let doc = tutorial::reader::parse(&src);
                let pos = src.find("{{figure").unwrap_or(0);
                h.app.tutorial.scroll_to = doc.anchors().into_iter().rev().find(|a| src[..pos].contains(&format!("{{#{a}}}")));
            }
            if name == "tut_explain" {
                let src = h.app.tutorial.data.lessons[&id].reader.clone().unwrap_or_default();
                let doc = tutorial::reader::parse(&src);
                let (tex, eq) = doc.equations().into_iter().find(|(_, e)| e.is_some()).ok_or("no numbered equation")?;
                let key = format!("{id}#{}", eq.clone().unwrap_or(tex));
                h.app.tutorial.explain.entry(key).or_default().open = true;
                // put the equation at the top of the reader
                let anchor = doc.anchors().into_iter().next();
                h.app.tutorial.scroll_to = anchor;
                let pos = src.find("$$").unwrap_or(0);
                let before = &src[..pos];
                h.app.tutorial.scroll_to = doc.anchors().into_iter().rev().find(|a| before.contains(&format!("{{#{a}}}")));
            }
        }
        "tut_overlay" => {
            let id = pick(&h, &["t04_06_hh_numerics", "t04_07_fi_type2", "t04_05_gating_curves"], &|r| r.contains("{{figure")).ok_or("no reader with a figure")?;
            let fig_id = tutorial::reader::parse(&h.app.tutorial.data.lessons[&id].reader.clone().unwrap_or_default()).figures().into_iter().next().ok_or("no figure")?;
            let fig = h.app.tutorial.data.figure(&fig_id).cloned().ok_or("figure not in figures.json")?;
            tutorial::open_reference(&mut h.app, &id, None, None);
            // a synthetic run compared with a reference curve (the real path needs the Julia engine for HH lessons)
            let csv = fig.csv.first().cloned().unwrap_or_else(|| "book/reference/out/fig4_11.csv".into());
            let f = tutorial::figure::Fit { figure: fig.figure.clone(), column: "v".into(), rmse: 0.42, max_dev: 1.37, n: 2500, tol: 0.9, passed: true };
            h.app.tutorial.fits.insert(fig.figure.clone(), f);
            // columns as in the CSV header (x = first column, y = second)
            let header: Vec<String> = tutorial::figure::read_csv(&csv).and_then(|t| bionet_analysis::Csv::parse(&t).ok()).map(|c| c.header).unwrap_or_default();
            let (x, y) = (header.first().cloned().unwrap_or_else(|| "t_ms".into()), header.get(1).cloned().unwrap_or_else(|| "v".into()));
            h.app.instruments.open(tutorial::figure::overlay_instrument(&fig, &csv, &x, &y, "patch", 0));
            let src = h.app.tutorial.data.lessons[&id].reader.clone().unwrap_or_default();
            let doc = tutorial::reader::parse(&src);
            let pos = src.find("{{figure").unwrap_or(0);
            h.app.tutorial.scroll_to = doc.anchors().into_iter().rev().find(|a| src[..pos].contains(&format!("{{#{a}}}")));
        }
        "tut_glossary" => {
            let term = h.app.tutorial.data.glossary.terms.iter().find(|g| !g.pages.is_empty()).map(|g| g.term.clone()).ok_or("empty glossary")?;
            act(&mut h, vec![TutAction::Glossary(term)]);
        }
        "tut_notes" => {
            h.app.tutorial.store.notes.insert("t02_05_if_neuron".into(), "Leaky bucket: charge leaks out while current flows in.".into());
            h.app.tutorial.store.toggle_hard("t00_01_welcome", "first_run");
            tutorial::debug_open_tutorial(&mut h.app);
            act(&mut h, vec![TutAction::View(MapView::Notes)]);
        }
        "tut_coming_soon" => {
            // a lesson with hidden steps if one exists, else a lesson without a folder
            tutorial::debug_open_tutorial(&mut h.app);
            let with_hidden = h.app.tutorial.gated.iter().find(|(_, g)| g.lesson.is_some() && !g.hidden.is_empty() && !g.julia).map(|(k, _)| k.clone());
            match with_hidden {
                Some(id) => tutorial::debug_open_lesson(&mut h.app, &id),
                None => {
                    // L-runplan: no step is hidden for runner reasons any more; use a lesson that is coming soon
                    let soon = h.app.tutorial.gated.iter().find(|(_, g)| g.lesson.is_none()).map(|(k, _)| k.clone());
                    let id = match h.app.tutorial.data.manifest.lessons().map(|(_, l)| l.id.clone()).find(|l| !h.app.tutorial.data.lessons.contains_key(l)).or(soon) {
                        Some(id) => id,
                        None => {
                            // every lesson is playable now: show how a lesson without a playable part looks
                            let id = "t07_09_izhikevich_hybrid".to_string();
                            if let Some(g) = h.app.tutorial.gated.get_mut(&id) {
                                g.lesson = None;
                                g.julia = false;
                                g.practice = false;
                            }
                            id
                        }
                    };
                    tutorial::open_reference(&mut h.app, &id, None, None);
                }
            }
        }
        "tut_needs_julia" => {
            tutorial::debug_open_tutorial(&mut h.app);
            let id = h.app.tutorial.gated.iter().find(|(_, g)| g.lesson.is_some() && g.julia).map(|(k, _)| k.clone()).ok_or("no playable Julia lesson")?;
            tutorial::debug_open_lesson(&mut h.app, &id);
            h.app.show_dock_tab(crate::sidedock::DockTab::Reference);
        }
        "tut_widgets" => {
            // a reader that places an explorer widget
            let d = &h.app.tutorial.data;
            let found = d.lessons.iter().find_map(|(id, f)| {
                let r = f.reader.as_ref()?;
                f.widgets.iter().find(|(wid, w)| matches!(w, Ok(tutorial::widgets::spec::Widget::Explorer(_))) && r.contains(&format!("{{{{widget {wid}}}}}"))).map(|(wid, _)| (id.clone(), wid.clone()))
            });
            let (id, wid) = found.ok_or("no reader with an explorer widget")?;
            tutorial::open_reference(&mut h.app, &id, None, None);
            let src = h.app.tutorial.data.lessons[&id].reader.clone().unwrap_or_default();
            let doc = tutorial::reader::parse(&src);
            let pos = src.find(&format!("{{{{widget {wid}}}}}")).unwrap_or(0);
            h.app.tutorial.scroll_to = doc.anchors().into_iter().rev().find(|a| src[..pos].contains(&format!("{{#{a}}}")));
        }
        "tut_lesson" => {
            tutorial::debug_open_lesson(&mut h.app, "t00_01_welcome");
            if h.app.lesson.is_none() {
                return Err("t00_01_welcome did not start".into());
            }
        }
        "tut_rail" => {
            h.set_width(1000.0);
            tutorial::debug_open_tutorial(&mut h.app);
        }
        "tut_practice" => {
            tutorial::debug_open_lesson(&mut h.app, "t02_12_poisson_trains");
            if h.app.lesson.is_none() {
                return Err("t02_12_poisson_trains did not start on the built-in engine".into());
            }
            h.app.dock_tab = crate::sidedock::DockTab::Lesson;
        }
        other => return Err(format!("unknown scene {other}")),
    }
    h.frames(4);
    h.settle(4, 30);
    Ok(h)
}

fn differs_enough(img: &Image) -> bool {
    let first = img.px.first().copied().unwrap_or([0; 4]);
    img.px.iter().filter(|p| **p != first).count() > img.px.len() / 50
}

/// Render every scene in both themes to `dir/{dark,light}/<scene>.png`; returns the problems found.
pub fn write_all(dir: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    for (theme, sub) in [(ThemeChoice::Dark, "dark"), (ThemeChoice::Light, "light")] {
        let d = dir.join(sub);
        let _ = std::fs::create_dir_all(&d);
        for name in SCENES {
            match build_scene(name, theme) {
                Err(e) => problems.push(format!("{name} ({sub}): {e}")),
                Ok(h) => {
                    let texts = collect_texts(&h.last_shapes);
                    for want in expected_texts(name) {
                        if !texts.iter().any(|t| t.contains(want)) {
                            problems.push(format!("{name} ({sub}): missing text {want:?}"));
                        }
                    }
                    let img = render(&h);
                    if !differs_enough(&img) {
                        problems.push(format!("{name} ({sub}): blank image"));
                    }
                    if let Err(e) = std::fs::write(d.join(format!("{name}.png")), encode_png(&img)) {
                        problems.push(format!("{name}: {e}"));
                    }
                }
            }
        }
    }
    problems
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn tutorial_scenes() {
        let dir = std::env::var_os("BIONET_SHOTS_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| std::env::temp_dir().join("bionet-tutorial-shots"));
        let problems = write_all(&dir);
        assert!(problems.is_empty(), "{problems:#?}");
        eprintln!("tutorial scenes written to {}", dir.display());
    }

    /// Polish item 7: the Explain card renders the formula's left side as math (no "x sub 2"), and every display
    /// equation of t07_08 (the wide Jacobian) fits a 380 px reader column after scaling.
    #[test]
    fn explain_prompt_and_wide_equations() {
        let h = build_scene("tut_explain", ThemeChoice::Dark).unwrap();
        let texts = crate::shot::collect_texts(&h.last_shapes);
        assert!(!texts.iter().any(|t| t.contains(" sub ")), "spoken form visible: {texts:?}");
        if texts.iter().any(|t| t.contains("move the sliders")) {
            assert!(texts.iter().any(|t| t == crate::tutorial::explain::EXPLAIN_PROMPT), "{texts:?}");
        }
        let src = h.app.tutorial.data.lessons.get("t07_08_fhn_hopf").and_then(|l| l.reader.clone()).unwrap_or_default();
        let doc = tutorial::reader::parse(&src);
        let avail = 380.0 - crate::tutorial::reader::view::EQ_TAG_W;
        let mut n = 0;
        for (tex, _) in doc.equations() {
            let size = crate::tutorial::reader::view::display_size(&h.ctx, &tex, avail);
            if let Some(w) = crate::tutorial::math::math_width(&h.ctx, &tex, size) {
                n += 1;
                assert!(w <= avail + 1.0 || size == crate::tutorial::reader::view::EQ_SIZE.1, "{tex}: {w} px at {size} px > {avail}");
                if tex.contains("bmatrix") || tex.contains("pmatrix") {
                    assert!(w <= avail + 1.0, "matrix {tex} still {w} px wide at {size} px");
                }
            }
        }
        assert!(src.is_empty() || n > 0, "t07_08 has display equations");
    }

    #[test]
    fn tutorial_idle_no_repaint() {
        let mut h = build_scene("tut_course_map", ThemeChoice::Dark).unwrap();
        h.settle(10, 200);
        h.frames(3);
        assert!(h.last_repaint_delay > std::time::Duration::from_millis(500), "the tutorial must not repaint when idle: {:?}", h.last_repaint_delay);
    }

    #[test]
    fn welcome_lesson_plays_and_signals() {
        let mut h = Headless::with_ref();
        h.frames(5);
        tutorial::debug_open_lesson(&mut h.app, "t00_01_welcome");
        assert!(h.app.lesson.is_some(), "the R0 welcome lesson starts on the practice engine");
        assert_eq!(h.app.lessons.len(), h.app.tutorial.n_builtin + 1, "one slot");
        h.frames(2);
        h.app.debug_mark_all_done();
        h.frames(3);
        let sigs = h.app.take_lesson_signals();
        let names: Vec<String> = sigs.iter().map(|s| format!("{s:?}").split([' ', '{', '(']).next().unwrap_or("").to_string()).collect();
        assert!(names.contains(&"LessonStarted".to_string()), "{names:?}");
        assert!(names.contains(&"StepEntered".to_string()));
        assert!(names.contains(&"StepDone".to_string()));
        let done = sigs.iter().find_map(|s| if let tutorial::LessonSignal::LessonCompleted { stats, .. } = s { Some(stats.clone()) } else { None });
        let stats = done.expect("LessonCompleted");
        assert_eq!(stats.steps_done, stats.steps_available.len());
        let out = h.app.take_tutorial_out();
        assert!(out.iter().any(|o| matches!(o, tutorial::TutorialOut::LessonOpened { lesson, .. } if lesson == "t00_01_welcome")));
        // leaving drops the slot and reports LessonLeft
        h.app.leave_lesson();
        h.frames(2);
        assert_eq!(h.app.lessons.len(), h.app.tutorial.n_builtin);
        assert!(h.app.take_lesson_signals().iter().any(|s| matches!(s, tutorial::LessonSignal::LessonLeft { completed: true, .. })));
    }

    #[test]
    fn julia_lesson_refuses_ref_fallback() {
        let mut h = Headless::with_ref();
        h.frames(5);
        tutorial::debug_open_tutorial(&mut h.app);
        let Some(id) = h.app.tutorial.gated.iter().find(|(_, g)| g.lesson.is_some() && g.julia).map(|(k, _)| k.clone()) else { return };
        assert_eq!(tutorial::lesson_availability(&h.app, &id), tutorial::Availability::NeedsJulia);
        tutorial::debug_open_lesson(&mut h.app, &id);
        assert!(h.app.lesson.is_some(), "a NeedsJulia lesson still opens for reading");
        assert!(!tutorial::experiments_allowed(&h.app));
        h.app.apply_lesson_event(crate::lesson::LessonEvent::RunExperiment);
        assert!(h.app.lesson.as_ref().unwrap().capture.is_none(), "no run on bionet-ref");
    }

    #[test]
    fn decor_draws_boss_row_without_stars_or_world_names() {
        let mut h = Headless::with_ref();
        h.frames(3);
        tutorial::debug_open_tutorial(&mut h.app);
        let mut d = tutorial::CourseDecor { show: true, ..Default::default() };
        d.rows.insert("t00_01_welcome".into(), tutorial::RowDecor { stars: Some(2), boss_after: Some("Boss: Spike Sculptor".into()), boss_id: Some("b0".into()), chip: None });
        d.units.insert(0, tutorial::UnitDecor { world_title: Some("Welcome Lab".into()), stars: (2, 3) });
        h.app.tutorial.decor = Some(d);
        h.frames(4);
        let texts = collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t.contains("Boss: Spike Sculptor")), "{texts:?}");
        assert!(!texts.iter().any(|t| t.contains("Welcome Lab") || t.contains("stars")), "one name per lesson, no stars: {texts:?}");
        h.app.tutorial.decor.as_mut().unwrap().show = false;
        h.frames(3);
        assert!(!collect_texts(&h.last_shapes).iter().any(|t| t.contains("Boss: Spike Sculptor")));
    }

    /// Texts of the guide column that run past its right edge (usability C5).
    pub(crate) fn texts_past_guide(h: &Headless) -> Vec<String> {
        fn walk(s: &egui::Shape, dock: egui::Rect, out: &mut Vec<String>) {
            match s {
                egui::Shape::Vec(v) => v.iter().for_each(|x| walk(x, dock, out)),
                egui::Shape::Text(t) => {
                    let r = t.visual_bounding_rect();
                    if r.is_positive() && r.min.x >= dock.min.x && r.min.x < dock.max.x && r.min.y >= dock.min.y && r.max.y <= dock.max.y && r.max.x > dock.max.x + 1.0 {
                        out.push(format!("{:?} x {}..{} y {} > dock {}", t.galley.text(), r.min.x, r.max.x, r.min.y, dock.max.x));
                    }
                }
                _ => {}
            }
        }
        let mut out = Vec::new();
        for c in &h.last_shapes {
            walk(&c.shape, h.app.guide_rect, &mut out);
        }
        out
    }

    /// Usability C5: step text and the lesson buttons stay inside the guide column at 1600x1000 and 1024x768.
    #[test]
    fn lesson_card_text_stays_inside_the_dock() {
        for (w, hh) in [(1600.0, 1000.0), (1024.0, 768.0)] {
            for which in ["lab", "welcome", "practice"] {
                let mut h = Headless::with_ref();
                h.screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(w, hh));
                h.frames(5);
                if which == "lab" {
                    h.app.start_lesson(0).unwrap();
                } else if which == "practice" {
                    tutorial::debug_open_lesson(&mut h.app, "t02_12_poisson_trains");
                } else {
                    tutorial::debug_open_lesson(&mut h.app, "t00_01_welcome");
                }
                h.app.dock_tab = crate::sidedock::DockTab::Lesson;
                h.frames(6);
                h.settle(4, 30);
                let over = texts_past_guide(&h);
                assert!(over.is_empty(), "{w}x{hh} {which}: {over:#?}");
                let vis = crate::shot::visible_texts(&h.last_shapes, h.screen);
                assert!(vis.iter().any(|(t, r)| t == "Next" && h.app.guide_rect.contains(r.center())), "{w}x{hh} {which}: Next not fully visible in the guide");
            }
        }
    }

    /// E section 3: the lesson card shows glossary words of the step with their definition on hover.
    #[test]
    fn lesson_card_shows_key_words() {
        let mut h = Headless::with_ref();
        h.frames(5);
        tutorial::debug_open_lesson(&mut h.app, "t00_01_welcome");
        h.app.dock_tab = crate::sidedock::DockTab::Lesson;
        h.frames(6);
        let texts = collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t == "Key words:"), "{texts:?}");
        assert!(texts.iter().any(|t| t == "neuron"), "the hello step names neurons: {texts:?}");
    }

    /// Backlog 2: a correction to the printed textbook stays folded until the reader opens it.
    #[test]
    fn erratum_boxes_start_collapsed() {
        let mut h = Headless::with_ref();
        h.frames(5);
        tutorial::open_reference(&mut h.app, "t05_05_fe_heat", None, None);
        h.frames(6);
        let seen = &h.app.tutorial.viewed_figures;
        assert!(seen.iter().any(|k| k.starts_with("t05_05_fe_heat:5.")), "the reader page was drawn: {seen:?}");
        assert!(!seen.contains("t05_05_fe_heat:erratum:164"), "the correction must stay folded until opened: {seen:?}");
    }

    /// Backlog 3: a wrong guess shows the line of the picked option on the lesson card.
    #[test]
    fn wrong_guess_shows_its_why() {
        let mut h = Headless::with_ref();
        h.frames(5);
        tutorial::debug_open_lesson(&mut h.app, "t00_01_welcome");
        let i = h.app.lesson.as_ref().unwrap().lesson.steps.iter().position(|s| s.id == "predict_reading").unwrap();
        h.app.debug_mark_done_until(i);
        h.app.lesson_goto(i);
        h.app.apply_lesson_event(crate::lesson::LessonEvent::Choose(2));
        h.app.apply_lesson_event(crate::lesson::LessonEvent::LockGuess);
        h.app.dock_tab = crate::sidedock::DockTab::Lesson;
        h.frames(6);
        let why = match &h.app.lesson.as_ref().unwrap().lesson.steps[i].body {
            bionet_lesson::StepBody::Prediction { option_why, .. } => option_why[2].clone(),
            _ => unreachable!(),
        };
        assert!(!why.is_empty());
        let texts = collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t.contains("Not quite.") && t.contains(why.as_str())), "{texts:?}");
        assert!(!texts.iter().any(|t| t.contains("Compare your guess with the result below")), "{texts:?}");
    }

    /// Backlog 3: course map and Progress view show the extra labs next to the course lessons, from the same progress
    /// file, and a lab starts from there.
    #[test]
    fn progress_view_lists_extra_labs() {
        let mut h = Headless::with_ref();
        h.frames(5);
        h.app.progress.record("bionet.lesson.00_basics", 7, 7, true);
        tutorial::debug_open_tutorial(&mut h.app);
        h.frames(4);
        let texts = collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t == "Extra labs: 1 of 1 done"), "unit 0 card: {texts:?}");
        h.app.tutorial.selected_unit = 0;
        tutorial::apply_actions(&mut h.app, vec![TutAction::View(MapView::BookMap)]);
        h.frames(4);
        let texts = collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t == "EXTRA LABS"), "{texts:?}");
        assert!(texts.iter().any(|t| t == "goes with lesson 0.1"), "{texts:?}");
        assert!(texts.iter().any(|t| t == "Play again"), "{texts:?}");
        assert!(texts.iter().any(|t| t.starts_with("Extra labs: 1 of ") && t.ends_with(" done in all units")), "{texts:?}");
        h.app.tutorial.selected_unit = 2;
        h.set_height(2600.0); // unit 2 has four labs: a tall window shows every row (the panel is a scroll area)
        h.frames(4);
        let texts = collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t == "goes with lesson 2.12"), "{texts:?}");
        let n = h.app.tutorial.n_builtin.min(h.app.lessons.len());
        let rows = crate::tutorial::map::lab_rows(&h.app.lessons[..n], &h.app.progress);
        let lif = rows.iter().find(|r| r.course_no == "2.5").expect("01_lif goes with lesson 2.5");
        tutorial::apply_actions(&mut h.app, vec![TutAction::StartExtraLab(lif.entry)]);
        h.frames(3);
        assert_eq!(h.app.lesson.as_ref().map(|r| r.lesson.id.as_str()), Some("bionet.lesson.01_lif"));
    }
}
