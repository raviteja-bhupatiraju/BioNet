//! Headless screenshot scenes of what the student sees and watches (fix round 2): `fs_<what>_<size>`, size `1440`
//! (1440x900), `1180` (1180x800) or `600` (900x600). Use `--theme both` for the light bench.
use crate::headless::Headless;
use crate::lesson::LessonEvent;
use crate::theme::ThemeChoice;
use egui::{pos2, vec2, Rect};

pub const SCENES: &[&str] = &[
    "fs_l21_1440", "fs_l21_1180", "fs_l21_600",
    "fs_l12_1440", "fs_l12_1180", "fs_l12_600",
    "fs_push_1180", "fs_push_600",
    "fs_metro_1440", "fs_metro_1180", "fs_metro_600",
    "fs_fast_1440", "fs_bench_1440", "fs_bench_1180",
];

fn size_of(name: &str) -> (f32, f32) {
    match name.rsplit('_').next() {
        Some("1180") => (1180.0, 800.0),
        Some("600") => (900.0, 600.0),
        _ => (1440.0, 900.0),
    }
}

fn open(h: &mut Headless, src: &str, step: usize) -> Result<(), String> {
    let lesson = bionet_lesson::Lesson::from_json(src).map_err(|e| e.to_string())?;
    h.app.lessons.push(crate::lesson::LessonEntry { dir: "fs".into(), number: 1, lesson: Ok(lesson) });
    h.app.start_lesson(h.app.lessons.len() - 1)?;
    h.app.debug_mark_done_until(step);
    h.app.lesson_goto(step);
    h.app.pending_fit = true;
    h.frames(3);
    Ok(())
}

/// Lock in the first option (a guess step), run the step's experiment and wait for its result.
fn guess_and_run(h: &mut Headless, guess: bool) {
    if guess {
        h.app.apply_lesson_event(LessonEvent::Choose(0));
        h.app.apply_lesson_event(LessonEvent::LockGuess);
    }
    h.app.transport.speed_slider = 1.0;
    h.app.apply_lesson_event(LessonEvent::RunExperiment);
    for _ in 0..600 {
        h.frames(1);
        if h.app.lesson.as_ref().is_some_and(|r| r.capture.is_none() && r.steps[r.current].report.is_some()) {
            break;
        }
    }
}

pub fn build(name: &str, theme: ThemeChoice) -> Result<Headless, String> {
    let mut h = Headless::with_ref().themed(theme);
    let (w, hgt) = size_of(name);
    h.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w, hgt));
    h.frames(5);
    match name.rsplit_once('_').map(|(a, _)| a) {
        Some("fs_l21") => {
            open(&mut h, include_str!("../../../tutorial/path/s2_connect/p2_1_message_across_the_gap/lesson.json"), 2)?;
            guess_and_run(&mut h, true);
        }
        Some("fs_l12") => {
            open(&mut h, include_str!("../../../tutorial/path/s1_spark/p1_2_louder_means_faster/lesson.json"), 2)?;
            guess_and_run(&mut h, false);
        }
        Some("fs_push") => {
            let src = include_str!("../../../tutorial/path/s1_spark/p1_1_make_it_fire/lesson.json");
            let lesson = bionet_lesson::Lesson::from_json(src).map_err(|e| e.to_string())?;
            let step = lesson.steps.iter().position(|s| s.id == "compare_push").ok_or("missing push comparison")?;
            open(&mut h, src, step)?;
            guess_and_run(&mut h, true);
        }
        Some("fs_metro") => {
            open(&mut h, include_str!("../../../tutorial/path/s1_spark/c1_metronome/lesson.json"), 0)?;
            h.app.materialize_pending(0);
            h.app.pending_fit = true;
        }
        Some("fs_fast") => {
            open(&mut h, include_str!("../../../tutorial/path/s1_spark/p1_1_make_it_fire/lesson.json"), 0)?;
            h.app.apply_lesson_event(LessonEvent::SetControl("neuron".into(), "i_e".into(), 400.0));
            h.frames(90);
        }
        Some("fs_bench") => {
            let (m, c) = (&mut h.app.model, &h.app.catalog);
            let a = m.add_part(c, "bionet.adaptive_lif", pos2(0.0, 0.0)).ok_or("no neuron")?;
            let b = m.add_part(c, "bionet.adaptive_lif", pos2(260.0, 0.0)).ok_or("no neuron")?;
            m.set_param(a, "i_e", 300.0);
            m.set_param(b, "i_e", 270.0);
            h.app.pending_fit = true;
            h.frames(5);
            h.app.run_transport(crate::transport::TransportCmd::Run);
            h.frames(60);
        }
        _ => return Err(format!("unknown scene {name}")),
    }
    h.settle(10, 60);
    Ok(h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Event;

    #[test]
    fn a_wrong_guess_can_compare_both_recordings_and_continue() {
        let h = build("fs_push_1180", ThemeChoice::Dark).unwrap();
        let run = h.app.lesson.as_ref().unwrap();
        let state = &run.steps[run.current];
        assert_eq!(state.report.as_ref().unwrap().outcome, bionet_lesson::Outcome::Failed);
        assert!(state.done);
        let runs = &run.results.sweeps["compare_push"];
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].param("neuron", "i_e"), Some(220.0));
        assert_eq!(runs[1].param("neuron", "i_e"), Some(300.0));
        assert!(runs[0].spikes["neuron"].len() < runs[1].spikes["neuron"].len());
        let visible = crate::shot::visible_texts(&h.last_shapes, h.screen);
        let mut count_columns = Vec::new();
        for r in runs {
            assert_eq!(r.duration_ms, 120.0);
            let top = r.probes[0].samples.iter().map(|s| s.1).reduce(f32::max).unwrap();
            assert!((-50.2..=-50.0).contains(&top), "top {top} mV");
            let count = format!("{} spikes", r.spikes["neuron"].len());
            let (_, rect) = visible.iter().find(|(text, _)| text == &count).expect("spike count visible in the guide");
            count_columns.push(*rect);
        }
        assert!(count_columns[0].right() < count_columns[1].left());
        assert!((count_columns[0].top() - count_columns[1].top()).abs() < 1.0);
    }

    /// L5: at 900x600 the 2.1 guess opens the Scope on Voltage, even after 1.1 left it on Spikes.
    #[test]
    fn a_step_that_watches_a_voltage_opens_the_compact_scope_on_it() {
        use crate::plots::{compact_tab_id, ScopeTab};
        let mut h = Headless::with_ref();
        h.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 600.0));
        h.frames(5);
        let tab = |h: &Headless| h.ctx.data(|d| d.get_temp::<ScopeTab>(compact_tab_id(h.app.lesson.as_ref().map(|r| (r.entry, r.current)))));
        open(&mut h, include_str!("../../../tutorial/path/s1_spark/p1_1_make_it_fire/lesson.json"), 0).unwrap();
        h.frames(3);
        assert_eq!(tab(&h), Some(ScopeTab::Spikes));
        open(&mut h, include_str!("../../../tutorial/path/s2_connect/p2_1_message_across_the_gap/lesson.json"), 2).unwrap();
        h.frames(3);
        assert_eq!(tab(&h), Some(ScopeTab::Voltage));
    }

    /// The most brightness reversals a second in any 48 px square of the canvas over `frames` frames (60 a second):
    /// a reversal is a change of the square's mean relative luminance of at least 0.1 against the last extreme
    /// (WCAG 2.3.1 counts a flash as two of them). The canvas is drawn at half resolution to keep the test quick.
    fn worst_reversals_per_s(h: &mut Headless, frames: usize) -> f64 {
        const SCALE: f32 = 0.5;
        const TILE: usize = 24;
        let area = h.app.canvas_rect;
        let (x0, y0) = ((area.min.x * SCALE).ceil() as usize, (area.min.y * SCALE).ceil() as usize);
        let (nx, ny) = ((area.width() * SCALE) as usize / TILE, (area.height() * SCALE) as usize / TILE);
        // per square: (last extreme, direction, reversals)
        let mut tiles: Vec<Option<(f64, i8, u32)>> = vec![None; nx * ny];
        for _ in 0..frames {
            h.frames(1);
            let shapes = h.last_shapes.iter().filter(|c| c.clip_rect.intersects(area)).map(|c| egui::epaint::ClippedShape { clip_rect: c.clip_rect.intersect(area), ..c.clone() }).collect();
            let prims = h.ctx.tessellate(shapes, h.last_ppp);
            let img = crate::shot::rasterize(&prims, &h.textures, SCALE, (h.screen.width() * SCALE) as usize, (h.screen.height() * SCALE) as usize);
            for (k, tile) in tiles.iter_mut().enumerate() {
                let (tx, ty) = (x0 + (k % nx) * TILE, y0 + (k / nx) * TILE);
                let sum: f64 = (ty..ty + TILE).flat_map(|y| (tx..tx + TILE).map(move |x| (x, y))).map(|(x, y)| {
                    let [r, g, b, _] = img.px[y * img.w + x];
                    crate::contrast::luminance(egui::Color32::from_rgb(r, g, b))
                }).sum();
                let lum = sum / (TILE * TILE) as f64;
                *tile = Some(tile.map_or((lum, 0, 0), |t| reversal(t, lum)));
            }
        }
        let worst = tiles.iter().flatten().map(|t| t.2).max().unwrap_or(0);
        worst as f64 * 60.0 / frames as f64
    }

    /// One more frame of a square: (last extreme, direction, reversals so far) and its new luminance.
    fn reversal((ext, dir, n): (f64, i8, u32), lum: f64) -> (f64, i8, u32) {
        match dir {
            1 if lum > ext => (lum, 1, n),
            -1 if lum < ext => (lum, -1, n),
            _ if lum - ext >= 0.1 && dir != 1 => (lum, 1, n + 1),
            _ if ext - lum >= 0.1 && dir != -1 => (lum, -1, n + 1),
            _ => (ext, dir, n),
        }
    }

    /// Spikes a second of each cell of `pop` over the last `ms` of the run.
    fn rate(h: &Headless, pop: &str, ms: f64) -> f64 {
        let run = h.app.lesson.as_ref().unwrap();
        let id = run.pop_map[pop];
        let size = h.app.model.pops[&id].size as f64;
        h.app.history.spikes_in_window(h.app.history.t_ms(), ms).filter(|s| s.pop == id).count() as f64 / size / (ms / 1000.0)
    }

    /// M1 (photosensitivity): a neuron and a group of 20 firing in step at about 40 a second never make any part
    /// of the canvas change brightness more than three times a second, in either theme.
    #[test]
    fn fast_firing_never_flickers() {
        for theme in [ThemeChoice::Dark, ThemeChoice::Light] {
            let mut h = Headless::with_ref().themed(theme);
            h.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(1180.0, 800.0));
            h.frames(5);
            open(&mut h, include_str!("../../../tutorial/path/s1_spark/p1_1_make_it_fire/lesson.json"), 0).unwrap();
            h.app.apply_lesson_event(LessonEvent::SetControl("neuron".into(), "i_e".into(), 400.0));
            h.frames(60);
            let flips = worst_reversals_per_s(&mut h, 60);
            let hz = rate(&h, "neuron", 1000.0);
            assert!(hz > 30.0, "{theme:?}: the neuron fires fast ({hz} /s)");
            assert!(flips <= 3.0, "{theme:?}: one neuron at {hz:.0} /s: {flips} reversals a second");

            let mut h = Headless::with_ref().themed(theme);
            h.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(1180.0, 800.0));
            h.frames(5);
            open(&mut h, include_str!("../../../tutorial/path/s1_spark/p1_3_random_rain/lesson.json"), 0).unwrap();
            h.app.transport.speed_slider = 0.75;
            h.app.apply_lesson_event(LessonEvent::RunExperiment);
            h.frames(30);
            let flips = worst_reversals_per_s(&mut h, 60);
            let hz = rate(&h, "cells", 500.0);
            assert!(hz > 30.0, "{theme:?}: the group fires fast ({hz} /s)");
            assert!(flips <= 3.0, "{theme:?}: 20 cells in step at {hz:.0} /s: {flips} reversals a second");
        }
    }

    /// R11: a number typed into a lesson control's box is taken, also when its first digit makes the "starts at"
    /// note above the control go away.
    #[test]
    fn typing_into_a_lesson_control_takes() {
        let mut h = Headless::with_ref();
        h.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(1440.0, 900.0));
        h.frames(5);
        let src = include_str!("../../../tutorial/path/s4_decide/p4_1_referee/lesson.json");
        let lesson = bionet_lesson::Lesson::from_json(src).unwrap();
        let step = lesson.steps.iter().position(|s| s.id == "strict").unwrap();
        open(&mut h, src, step).unwrap();
        h.settle(5, 30);
        let pop = h.app.lesson.as_ref().unwrap().pop_map["referee"];
        // the slider's value box: the last "pA" number in the guide column
        let boxes: Vec<Rect> = crate::shot::visible_texts(&h.last_shapes, h.screen).into_iter().filter(|(t, r)| r.min.x < 320.0 && t.trim().parse::<f64>().is_ok()).map(|(_, r)| r).collect();
        let at = boxes.last().expect("the control's value box").center();
        h.click(at);
        h.frames(2);
        for t in ["1", "1", "0"] {
            h.frame(vec![Event::Text(t.into())]);
        }
        h.key(egui::Key::Enter);
        h.frames(3);
        assert_eq!(h.app.model.param(pop, "i_e"), Some(110.0));
    }
}
