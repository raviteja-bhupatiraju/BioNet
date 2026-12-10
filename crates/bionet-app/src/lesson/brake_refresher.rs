use bionet_lesson::{Sign, Step, XCondition};
use egui::Ui;

pub(super) fn applies(step: &Step) -> bool {
    step.free_build.is_some() && step.extra_conditions.iter().any(|c| matches!(c, XCondition::HasProj { sign: Sign::Inh, .. }))
}

const LISTENER_SPIKES_IN_200_MS: [usize; 2] = [8, 3];

#[derive(Clone, Copy, Default)]
struct Comparison {
    brake_on: bool,
    seen_both: bool,
}

pub(super) fn ui(ui: &mut Ui, lesson: &str, step: &str) {
    let id = ui.make_persistent_id(("brake_example", lesson, step));
    let mut shown = ui.data(|d| d.get_temp::<Comparison>(id));
    if let Some(ref mut comparison) = shown {
        ui.group(|ui| {
            ui.label(crate::theme::b("Try one brake"));
            ui.label("One neuron gets a steady push. Predict what happens when a second group sends it a braking signal.");
            ui.label("Compare two recordings of the same 200 ms experiment.");
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut comparison.brake_on, false, "Brake off");
                ui.selectable_value(&mut comparison.brake_on, true, "Brake on");
            });
            comparison.seen_both |= comparison.brake_on;
            let count = LISTENER_SPIKES_IN_200_MS[usize::from(comparison.brake_on)];
            ui.label(format!("{count} spikes from the listener"));
            if comparison.seen_both {
                ui.label("With the brake on, the listener fires less often. Each braking signal pulls it away from the firing line. In your circuit, which neuron sends the brake and which one receives it?");
            }
        });
        if ui.button("Back to my circuit").clicked() {
            shown = None;
        }
    } else if ui.link("Try one brake").clicked() {
        shown = Some(Comparison::default());
    }
    ui.data_mut(|d| {
        if let Some(comparison) = shown {
            d.insert_temp(id, comparison);
        } else {
            d.remove::<Comparison>(id);
        }
    });
}

#[cfg(all(test, feature = "mock"))]
#[test]
fn recordings_match_the_stage_two_brake_experiment() {
    let lesson = bionet_lesson::Lesson::from_json(include_str!("../../../../tutorial/path/s2_connect/p2_3_excite_or_inhibit/lesson.json")).unwrap();
    let mut network = lesson.network;
    let counts = [0.0, 8.0].map(|weight| {
        network.projs.iter_mut().find(|p| p.id == "brakes_to_busy").unwrap().weight = weight;
        let mut engine = bionet_ref::RefEngine::build(&network, &bionet_ref::builtin::all()).unwrap();
        let listener = engine.pop_index("busy").unwrap() as u32;
        engine.set_record_spikes(true);
        engine.run((200.0 / network.dt_ms).round() as u64);
        engine.take_spikes().iter().filter(|s| s.pop == listener).count()
    });
    assert_eq!(counts, LISTENER_SPIKES_IN_200_MS);
}
