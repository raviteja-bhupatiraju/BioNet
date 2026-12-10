use crate::tutorial::widgets::plot::{MiniPlot, Series, Style};

pub(crate) fn plot(ui: &mut egui::Ui, traces: [(&str, &[(f64, f32)]); 2]) {
    let series = traces.into_iter().zip([Style::Line, Style::Dashed])
        .map(|((label, samples), style)| Series {
            label: label.into(),
            points: samples.iter().map(|&(t, v)| (t, f64::from(v))).collect(),
            style,
            color: None,
        })
        .collect();
    MiniPlot { series, x_label: "Time (ms)".into(), y_label: "mV".into(), ..Default::default() }.ui(ui, 155.0);
}

#[cfg(all(test, feature = "mock"))]
mod tests {
    use crate::lesson::LessonEvent;
    use crate::shot::{collect_texts, encode_png, render};
    use crate::theme::ThemeChoice;

    #[test]
    fn stage_transfer_shows_recordings_then_reveals_the_pushes() {
        let mut h = crate::see_shots::build("fs_metro_1440", ThemeChoice::Dark).unwrap();
        let step = h.app.lesson.as_ref().unwrap().lesson.steps.iter().position(|s| s.id == "transfer").unwrap();
        h.app.debug_mark_done_until(step);
        h.app.lesson_goto(step);
        h.frames(3);
        for submitted in [false, true] {
            if submitted {
                h.app.apply_lesson_event(LessonEvent::SetText("B drops more often.".into()));
                h.app.apply_lesson_event(LessonEvent::SubmitReflection);
                h.frames(3);
            }
            let texts = collect_texts(&h.last_shapes);
            if let Some(dir) = std::env::var_os("BIONET_SHOTS_DIR") {
                let name = if submitted { "transfer-answer.png" } else { "transfer-question.png" };
                std::fs::write(std::path::Path::new(&dir).join(name), encode_png(&render(&h))).unwrap();
            }
            assert!(texts.iter().any(|s| s == "A (solid)") && texts.iter().any(|s| s == "B (dashed)"), "{texts:?}");
            assert_eq!(texts.iter().any(|s| s.contains("B got 360 pA")), submitted, "{texts:?}");
        }
        h.app.apply_lesson_event(LessonEvent::Next);
        assert!(h.app.lesson.as_ref().unwrap().celebrate.is_some());
    }
}
