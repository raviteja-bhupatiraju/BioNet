//! Headless screenshot scenes of the bench's look (fix-visual): `fv_<what>_<size>`, size `1440` (1440x900), `1180`
//! (1180x800), `900` (900x800) or `600` (900x600). Use `--theme both` for the light bench.
use crate::headless::Headless;
use crate::ids::SelItem;
use crate::snap::PortRef;
use crate::theme::ThemeChoice;
use bionet_core::ports::PortDir;
use egui::{pos2, vec2, Rect};

pub const SCENES: &[&str] = &[
    "fv_l11_1440", "fv_l11_1180", "fv_l11_900", "fv_l11_600",
    "fv_l12_1440", "fv_l12_1180", "fv_l12_600",
    "fv_link_1440", "fv_link_1180", "fv_link_600",
    "fv_empty_1440", "fv_empty_900",
];

fn size_of(name: &str) -> (f32, f32) {
    match name.rsplit('_').next() {
        Some("1180") => (1180.0, 800.0),
        Some("900") => (900.0, 800.0),
        Some("600") => (900.0, 600.0),
        _ => (1440.0, 900.0),
    }
}

fn path_lesson(h: &mut Headless, src: &str, step: usize) -> Result<(), String> {
    let lesson = bionet_lesson::Lesson::from_json(src).map_err(|e| e.to_string())?;
    h.app.lessons.push(crate::lesson::LessonEntry { dir: "fv".into(), number: 1, lesson: Ok(lesson) });
    h.app.start_lesson(h.app.lessons.len() - 1)?;
    if step > 0 {
        h.app.debug_mark_done_until(step);
        h.app.lesson_goto(step);
    }
    h.frames(3);
    Ok(())
}

/// Run freely for `frames` frames and stop on a frame where some cell is lit, if one comes.
fn run_until_flash(h: &mut Headless, frames: usize) {
    h.app.run_transport(crate::transport::TransportCmd::Run);
    for _ in 0..frames {
        h.frames(1);
    }
    for _ in 0..200 {
        let lit = h.app.model.pops.keys().any(|p| h.app.history.flashing(*p, 0));
        if lit {
            break;
        }
        h.frames(1);
    }
    h.app.run_transport(crate::transport::TransportCmd::Pause);
}

pub fn build(name: &str, theme: ThemeChoice) -> Result<Headless, String> {
    let mut h = Headless::with_ref().themed(theme);
    let (w, hgt) = size_of(name);
    h.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w, hgt));
    h.frames(5);
    match name.rsplit_once('_').map(|(a, _)| a) {
        Some("fv_l11") => {
            path_lesson(&mut h, include_str!("../../../tutorial/path/s1_spark/p1_1_make_it_fire/lesson.json"), 0)?;
            let pop = h.app.lesson.as_ref().and_then(|r| r.lesson.steps[r.current].controls.changeable.iter().find(|c| c.name == "i_e").map(|c| c.pop.clone()));
            if let Some(pop) = pop {
                h.app.apply_edits(vec![crate::inspector::InspectorEdit::LessonControl(pop, "i_e".into(), 320.0)]);
            }
            h.app.pending_fit = true;
            h.frames(3);
            run_until_flash(&mut h, 40);
        }
        Some("fv_l12") => {
            path_lesson(&mut h, include_str!("../../../tutorial/path/s1_spark/p1_2_louder_means_faster/lesson.json"), 0)?;
            h.app.pending_fit = true;
        }
        Some("fv_link") => {
            let (m, c) = (&mut h.app.model, &h.app.catalog);
            let a = m.add_part(c, "bionet.lif", pos2(0.0, 0.0)).ok_or("no neuron")?;
            let b = m.add_part(c, "bionet.lif", pos2(260.0, 0.0)).ok_or("no neuron")?;
            m.set_param(a, "i_e", 420.0);
            let port = c.ports("bionet.lif", PortDir::In).first().map(|p| p.name.clone()).ok_or("no in port")?;
            let j = m.add_link(c, &PortRef { pop: a, port: "spikes".into(), dir: PortDir::Out }, &PortRef { pop: b, port, dir: PortDir::In }, "bionet.exp_cond");
            h.app.selection.select_only(SelItem::Proj(j));
            h.app.pending_fit = true;
            h.frames(5);
            run_until_flash(&mut h, 60);
        }
        Some("fv_empty") => {}
        _ => return Err(format!("unknown scene {name}")),
    }
    h.settle(10, 60);
    Ok(h)
}
