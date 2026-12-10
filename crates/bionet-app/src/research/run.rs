//! The Setup tab (`DockTab::Run`): title and description, seed, time step, duration, "Run the whole
//! experiment" and the protocol table.
use super::{ResearchAction, ResearchState};
use crate::theme;
use crate::widgets::{self, Kind};

/// Label of the button (and of the log entries) that runs the whole protocol.
pub const RUN_ALL: &str = "Run protocol";

fn heading(ui: &mut egui::Ui, s: &str) {
    ui.add_space(6.0);
    ui.label(theme::b(s).size(14.0));
}

/// Why "Run the whole experiment" is greyed out (None = it can run).
pub fn run_all_blocked(st: &ResearchState) -> Option<&'static str> {
    if !st.view.can_command {
        Some("The engine is still starting. Wait a moment.")
    } else if st.view.in_lesson {
        Some("Not available during a lesson. Leave the lesson first.")
    } else if st.view.pops.is_empty() {
        Some("Add a group to the network first.")
    } else {
        None
    }
}

pub fn run_tab_ui(ui: &mut egui::Ui, st: &mut ResearchState) {
    let t = theme::tokens(ui.ctx());
    heading(ui, "Experiment");
    let mut title = st.view.title.clone();
    ui.horizontal(|ui| {
        ui.label("Title");
        if ui.add(egui::TextEdit::singleline(&mut title).desired_width(f32::INFINITY)).changed() {
            st.view.title = title.clone();
            st.pending.push(ResearchAction::SetTitle(title.clone()));
        }
    });
    let mut desc = st.view.description.clone();
    ui.label("Description");
    if ui.add(egui::TextEdit::multiline(&mut desc).desired_rows(2).desired_width(f32::INFINITY).hint_text("What this run is for")).changed() {
        st.view.description = desc.clone();
        st.pending.push(ResearchAction::SetDescription(desc));
    }

    heading(ui, "Run settings");
    ui.label("Run protocol starts at 0 ms, replaces the current recording, and applies the duration and timed changes below. Toolbar Run continuously ignores these settings.");
    egui::Grid::new("research_run_grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
        ui.label("Random seed").on_hover_text("The seed is the start number of the random-number generator. The same seed and network give the same spikes every time. Changing it rebuilds the network.");
        ui.horizontal(|ui| {
            let mut seed = st.view.seed;
            ui.add(egui::DragValue::new(&mut seed).speed(1.0));
            if widgets::button_small(ui, Kind::Ghost, None, "New seed", true).on_hover_text("Pick a different random seed").clicked() {
                let ns = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
                seed = (ns ^ st.view.seed).wrapping_mul(0x9E37_79B9_7F4A_7C15) % 1_000_000;
            }
            if seed != st.view.seed {
                st.view.seed = seed;
                st.pending.push(ResearchAction::SetSeed(seed));
            }
        });
        ui.end_row();
        ui.label("Time step").on_hover_text("How far the simulation moves per step. Smaller is more accurate and slower. Click the box and type a value; changing it rebuilds the network.");
        let mut dt = st.view.dt_ms;
        // speed 0: a stray drag never changes the time step; click and type instead (review D20)
        ui.add(egui::DragValue::new(&mut dt).range(0.001..=10.0).speed(0.0).max_decimals(4).suffix(" ms"));
        if dt != st.view.dt_ms {
            st.view.dt_ms = dt;
            st.pending.push(ResearchAction::SetDt(dt));
        }
        ui.end_row();
        ui.label("Duration").on_hover_text(format!("How long \u{201c}{RUN_ALL}\u{201d} runs, in simulated time."));
        let mut d = st.view.duration_ms;
        ui.add(egui::DragValue::new(&mut d).range(1.0..=1.0e7).speed(10.0).suffix(" ms"));
        if d != st.view.duration_ms {
            st.view.duration_ms = d;
            st.pending.push(ResearchAction::SetDuration(d));
        }
        ui.end_row();
        ui.label("Steps");
        let steps = super::protocol::step_at(st.view.duration_ms, st.view.dt_ms);
        ui.label(theme::muted(format!("{steps} steps of {} ms", fmt_num(st.view.dt_ms)), &t));
        ui.end_row();
    });
    if st.view.needs_build {
        ui.label(theme::muted("The network changed since the last build; the next run rebuilds it.", &t));
    }

    ui.add_space(6.0);
    let blocked = run_all_blocked(st);
    ui.horizontal(|ui| match st.view.playback {
        Some((done, total)) => {
            ui.add(egui::ProgressBar::new(done as f32 / total.max(1) as f32).desired_width(160.0).text(format!("{done} / {total} steps")));
            if widgets::button_small(ui, Kind::Secondary, Some(crate::icons::Icon::Stop), "Stop", true).clicked() {
                st.pending.push(ResearchAction::StopPlayback);
            }
        }
        None => {
            let r = widgets::button_small(ui, Kind::Primary, Some(crate::icons::Icon::FastForward), RUN_ALL, blocked.is_none())
                .on_hover_text("Rebuild, then run the whole duration as fast as possible, applying the timed changes below (Ctrl+F5)");
            let r = match blocked {
                Some(why) => r.on_disabled_hover_text(why),
                None => r,
            };
            if r.clicked() {
                st.pending.push(ResearchAction::RunToEnd);
            }
            ui.label(theme::muted(format!("now at {:.1} ms", st.view.t_ms), &t));
        }
    });

    heading(ui, "Timed changes (protocol)");
    ui.label(theme::muted(format!("Change a value at a given time during \u{201c}{RUN_ALL}\u{201d}. Values marked (rebuild) cannot change during a run; change them in Properties instead."), &t));
    super::protocol::protocol_table_ui(ui, st);
}

pub fn fmt_num(v: f64) -> String {
    let s = format!("{v:.4}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}
