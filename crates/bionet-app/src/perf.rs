//! Frame timing statistics (ring buffers) for the 16.6 ms budget.
use std::collections::VecDeque;

pub const FRAME_BUDGET_MS: f32 = 16.6;
pub const PERF_RING: usize = 240;

#[derive(Clone, Debug, Default)]
pub struct FrameStats {
    ui_ms: VecDeque<f32>,
    cpu_ms: VecDeque<f32>,
    pub drawn_neurons: u32,
    pub mesh_vertices: u32,
    pub events_last_frame: u32,
}

/// Nearest rank: sort, idx = ceil(p*n) - 1 (clamped); empty gives 0.
pub fn percentile(values: &[f32], p: f32) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    let mut v = values.to_vec();
    v.sort_by(|a, b| a.total_cmp(b));
    let idx = ((p * v.len() as f32 - 1e-4).ceil() as i64 - 1).clamp(0, v.len() as i64 - 1) as usize;
    v[idx]
}

fn push_ring(d: &mut VecDeque<f32>, x: f32) {
    d.push_back(x);
    while d.len() > PERF_RING {
        d.pop_front();
    }
}

impl FrameStats {
    pub fn record(&mut self, ui_ms: f32, cpu_ms: Option<f32>) {
        push_ring(&mut self.ui_ms, ui_ms);
        if let Some(c) = cpu_ms {
            push_ring(&mut self.cpu_ms, c);
        }
    }
    fn ui_vec(&self) -> Vec<f32> {
        self.ui_ms.iter().copied().collect()
    }
    pub fn ui_len(&self) -> usize {
        self.ui_ms.len()
    }
    pub fn ui_last(&self) -> f32 {
        self.ui_ms.back().copied().unwrap_or(0.0)
    }
    pub fn ui_p50(&self) -> f32 {
        percentile(&self.ui_vec(), 0.5)
    }
    pub fn ui_p95(&self) -> f32 {
        percentile(&self.ui_vec(), 0.95)
    }
    pub fn ui_max(&self) -> f32 {
        self.ui_ms.iter().copied().fold(0.0, f32::max)
    }
    pub fn cpu_p95(&self) -> Option<f32> {
        if self.cpu_ms.is_empty() {
            None
        } else {
            Some(percentile(&self.cpu_ms.iter().copied().collect::<Vec<_>>(), 0.95))
        }
    }
    pub fn ui_samples(&self) -> impl Iterator<Item = f32> + '_ {
        self.ui_ms.iter().copied()
    }
    pub fn over_budget(&self) -> bool {
        self.cpu_p95().unwrap_or_else(|| self.ui_p95()) > FRAME_BUDGET_MS
    }
}

pub fn overlay_ui(ctx: &egui::Context, s: &FrameStats) {
    let tk = crate::theme::tokens(ctx);
    let (c_label, c_dim, c_bad) = (tk.text, tk.text_muted, tk.danger);
    use egui::{pos2, vec2, Align2, Id, Rect, Sense, Stroke};
    egui::Area::new(Id::unique("perf")).anchor(Align2::RIGHT_TOP, [-8.0, 40.0]).show(ctx, |ui| {
        crate::widgets::overlay_frame(&tk).show(ui, |ui| {
            let cpu = s.cpu_p95().map(|c| format!("{c:.1}")).unwrap_or_else(|| "n/a".into());
            let line = format!(
                "ui {:.1} ms \u{b7} p95 {:.1} \u{b7} max {:.1} | cpu p95 {} | budget {FRAME_BUDGET_MS} | neurons {} | verts {} | events {}",
                s.ui_last(), s.ui_p95(), s.ui_max(), cpu, s.drawn_neurons, s.mesh_vertices, s.events_last_frame
            );
            if s.over_budget() {
                ui.colored_label(c_bad, format!("OVER BUDGET {line}"));
            } else {
                ui.colored_label(c_label, line);
            }
            let (resp, painter) = ui.allocate_painter(vec2(PERF_RING as f32, 40.0), Sense::hover());
            let r: Rect = resp.rect;
            let full = 33.0f32;
            for (i, v) in s.ui_samples().enumerate() {
                let h = (v / full).clamp(0.0, 1.0) * r.height();
                let x = r.left() + i as f32;
                let col = if v > FRAME_BUDGET_MS { c_bad } else { c_dim };
                painter.line_segment([pos2(x, r.bottom()), pos2(x, r.bottom() - h)], Stroke::new(1.0, col));
            }
            let y = r.bottom() - FRAME_BUDGET_MS / full * r.height();
            painter.line_segment([pos2(r.left(), y), pos2(r.right(), y)], Stroke::new(1.0, tk.text));
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentile_values() {
        let v: Vec<f32> = (1..=100).map(|x| x as f32).collect();
        assert_eq!(percentile(&v, 0.5), 50.0);
        assert_eq!(percentile(&v, 0.95), 95.0);
        assert_eq!(percentile(&v, 1.0), 100.0);
        assert_eq!(percentile(&[], 0.5), 0.0);
    }

    #[test]
    fn ring_cap() {
        let mut s = FrameStats::default();
        for i in 0..300 {
            s.record(i as f32, Some(1.0));
        }
        assert_eq!(s.ui_len(), 240);
    }
}

