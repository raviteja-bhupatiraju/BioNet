//! User settings and accessibility: theme, text size, plot text size, reduce motion.
use crate::theme::{self, ThemeChoice};
use crate::widgets::{self, Kind};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub text_scale: f32,
    pub reduce_motion: bool,
    /// Kept for file compatibility; migrated into `theme`.
    pub high_contrast: bool,
    pub autosave: bool,
    pub theme: ThemeChoice,
    /// Lab tools on (`Research`) or off (`Lab`; an old `Learn` reads as off).
    pub workspace: crate::workspace::Workspace,
    /// Editor launcher override (e.g. a full path to `code`); empty = find VS Code automatically.
    pub editor_command: String,
    /// Engine backend, applied at the next engine start (`BIONET_BACKEND`).
    pub backend: Backend,
    /// Width of the right dock (side panel) the user dragged: outer width in points. None = `app::DOCK_DEFAULT_W`.
    /// Shown clamped to what the window allows (`dock::shown_width`); the choice itself is kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dock_width: Option<f32>,
    /// Draw the operating system's title bar instead of BioNet's own (read at startup; `BIONET_SYSTEM_TITLEBAR` overrides).
    pub system_titlebar: bool,
    /// Text in plots and instruments (Normal / Large / Extra large), on top of `text_scale`; applied at once.
    #[serde(deserialize_with = "lenient_plot_text")]
    pub plot_text: PlotTextSize,
}

/// Engine compute backend choice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Backend {
    #[default]
    Auto,
    Cpu,
    Gpu,
}

impl Backend {
    /// Value for `BIONET_BACKEND`; None = leave the variable unset (engine decides).
    pub fn env_value(self) -> Option<&'static str> {
        match self {
            Backend::Auto => None,
            Backend::Cpu => Some("cpu"),
            Backend::Gpu => Some("gpu"),
        }
    }
    /// Shown in Settings and the engine window.
    pub fn label(self) -> &'static str {
        match self {
            Backend::Auto => "Automatic",
            Backend::Cpu => "CPU",
            Backend::Gpu => "GPU",
        }
    }
}

/// Settings > Plot text size: the labels and numbers inside plots and instruments, on top of Text size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlotTextSize {
    #[default]
    Normal,
    Large,
    ExtraLarge,
}

impl PlotTextSize {
    pub const ALL: [PlotTextSize; 3] = [PlotTextSize::Normal, PlotTextSize::Large, PlotTextSize::ExtraLarge];
    /// Factor for every plot text size (`theme::plot_text`).
    pub fn scale(self) -> f32 {
        match self {
            PlotTextSize::Normal => 1.0,
            PlotTextSize::Large => 1.25,
            PlotTextSize::ExtraLarge => 1.5,
        }
    }
    /// Shown in Settings.
    pub fn label(self) -> &'static str {
        match self {
            PlotTextSize::Normal => "Normal",
            PlotTextSize::Large => "Large",
            PlotTextSize::ExtraLarge => "Extra large",
        }
    }
}

/// A plot text value BioNet does not know (a newer or hand-edited file) reads as Normal instead of discarding the
/// whole settings file.
fn lenient_plot_text<'de, D: serde::Deserializer<'de>>(d: D) -> Result<PlotTextSize, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    Ok(serde_json::from_value(v).unwrap_or_default())
}

/// Screenshot scene names may end in "+large" or "+xl" (the scene at Plot text size Large / Extra large).
pub fn plot_text_scene(name: &str) -> Option<(&str, PlotTextSize)> {
    if let Some(base) = name.strip_suffix("+large") {
        Some((base, PlotTextSize::Large))
    } else {
        name.strip_suffix("+xl").map(|base| (base, PlotTextSize::ExtraLarge))
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            text_scale: 1.0,
            reduce_motion: false,
            high_contrast: false,
            autosave: true,
            theme: ThemeChoice::Dark,
            workspace: crate::workspace::Workspace::Lab,
            editor_command: String::new(),
            backend: Backend::Auto,
            dock_width: None,
            system_titlebar: !cfg!(windows),
            plot_text: PlotTextSize::Normal,
        }
    }
}

impl Settings {
    /// text_scale clamped to [0.8, 1.6]; NaN -> 1.0. Old `high_contrast` files migrate to the theme.
    pub fn sanitized(mut self) -> Self {
        self.text_scale = if self.text_scale.is_finite() { self.text_scale.clamp(0.8, 1.6) } else { 1.0 };
        if self.high_contrast && self.theme == ThemeChoice::Dark {
            self.theme = ThemeChoice::HighContrast;
        }
        self.high_contrast = self.theme == ThemeChoice::HighContrast;
        self.dock_width = crate::dock::sanitize(self.dock_width);
        self
    }
    pub fn look(&self) -> Look {
        Look { reduce_motion: self.reduce_motion, high_contrast: self.theme == ThemeChoice::HighContrast }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    pub reduce_motion: bool,
    pub high_contrast: bool,
}

pub fn apply_to_ctx(ctx: &egui::Context, s: &Settings) {
    ctx.set_zoom_factor(s.text_scale);
    theme::apply(ctx, s.theme, s.text_scale, s.reduce_motion);
    theme::set_plot_text(ctx, s.plot_text.scale());
}

/// Top of the Settings window: just below the menu and transport bars (P2-22).
pub const SETTINGS_TOP: f32 = crate::theme::TOPBAR_MENU_H + crate::theme::TOPBAR_TRANSPORT_H + 12.0;
/// What Light does to the bench (D10).
pub const BENCH_NOTE: &str = "Light makes the canvas and the plots light too: good for a projector or a bright room.";

/// Settings > PROGRESS confirmation with the game on, and with the game off (A2).
pub const RESET_CONFIRM_GAME: &str = "Reset all progress? BioNet forgets every lesson you finished, in the course and in the extra labs, and this profile's stars, XP, badges and streak. Your notes and the networks you saved as files are kept. This cannot be undone.";
pub const RESET_CONFIRM_PLAIN: &str = "Reset all progress? BioNet forgets every lesson you finished, in the course and in the extra labs. Your notes and the networks you saved as files are kept. This cannot be undone.";
pub const RESET_BUTTON: &str = "Reset all progress\u{2026}";
pub const RESET_YES: &str = "Yes, reset everything";
/// Title-bar checkbox and its notes (A13).
pub const TITLEBAR_CHECK: &str = "Use your computer's standard window frame instead of BioNet's own";
/// Said under every setting that applies only at the next start (backlog-1 R).
pub const RESTART_NOTE: &str = "Takes effect the next time you start BioNet.";
pub const TITLEBAR_NOTE: &str = "Try this if you can't drag or resize the window. Takes effect the next time you start BioNet.";
pub const TITLEBAR_FORCED: &str = "Your computer's settings force the standard frame for now.";
/// Shown while the saved choice differs from the one this run started with.
pub const TITLEBAR_PENDING: &str = "Saved. Close and reopen BioNet to switch the window frame.";
pub const TITLEBAR_TOAST: &str = "Window frame saved. It changes the next time you start BioNet.";
pub const BACKEND_NOTE: &str = "Compute device for the full engine: CPU or graphics card (GPU). Takes effect the next time you start BioNet.";
pub const BACKEND_PENDING: &str = "Saved. Close and reopen BioNet to use this compute device.";
pub const BACKEND_TOAST: &str = "Compute device saved. It changes the next time you start BioNet.";
/// Plot text size row (backlog-1 P).
pub const PLOT_TEXT_LABEL: &str = "Plot text size";
pub const PLOT_TEXT_NOTE: &str = "Only plot and instrument labels, on top of Text size.";
pub const PLOT_TEXT_TIP: &str = "Larger plot labels are easier to read on a projector.";
/// Id of the Settings window (tests read its rect).
pub const SETTINGS_ID: &str = "bionet_settings";
/// Height of the Settings window outside its scrolling content: title row (about 55), margins (about 35), 8 px air.
pub const SETTINGS_CHROME_H: f32 = 98.0;

pub fn reset_confirm_text(game_on: bool) -> &'static str {
    if game_on {
        RESET_CONFIRM_GAME
    } else {
        RESET_CONFIRM_PLAIN
    }
}

/// Text size as people write it: 100 -> "100%".
pub fn pct_label(v: f64) -> String {
    format!("{v:.0}%")
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SettingsOut {
    pub changed: bool,
    pub reset_progress: bool,
    /// A toast to show (a restart-only setting was just changed; once per run per setting).
    pub restart_toast: Option<&'static str>,
}

/// Values of the restart-only settings as this run started with them: taken the first time the Settings window is
/// drawn (only this window changes them), kept in egui temp data.
fn started_with(ctx: &egui::Context, s: &Settings) -> (bool, Backend) {
    ctx.data_mut(|d| *d.get_temp_mut_or_insert_with(egui::Id::unique("bionet_settings_at_start"), || (s.system_titlebar, s.backend)))
}

/// `text` the first time this run that restart-only setting `k` (0 window frame, 1 compute device) asks for it.
fn restart_toast_once(ctx: &egui::Context, k: usize, text: &'static str) -> Option<&'static str> {
    ctx.data_mut(|d| {
        let shown = d.get_temp_mut_or_insert_with(egui::Id::unique("bionet_restart_toasts"), || [false; 2]);
        (!std::mem::replace(&mut shown[k], true)).then_some(text)
    })
}

/// Settings window. `confirm_reset` is the inline "reset all progress" confirmation state. `game_features`:
/// the active profile's "Game features" switch (None = hidden, e.g. when the teacher decides).
/// `titlebar_forced`: `BIONET_SYSTEM_TITLEBAR` decides this run. `game_on`: the game layer is on (the reset text
/// names stars, XP, badges and streak only then).
pub fn settings_window(ctx: &egui::Context, open: &mut bool, s: &mut Settings, confirm_reset: &mut bool, game_features: Option<&mut bool>, titlebar_forced: bool, game_on: bool) -> SettingsOut {
    let mut out = SettingsOut::default();
    let t = theme::tokens(ctx);
    let start = started_with(ctx, s);
    let note = |ui: &mut egui::Ui, text: &str, color: egui::Color32| {
        ui.add(egui::Label::new(egui::RichText::new(text).size(12.0).color(color)).wrap());
    };
    // the content scrolls when the window is too short for it (large Text size, small window)
    let max_h = (ctx.content_rect().height() - SETTINGS_TOP - SETTINGS_CHROME_H).max(160.0);
    // below the two top bars, so the window never covers the menu (P2-22)
    egui::Window::new(theme::b("Settings").size(18.0))
        .id(egui::Id::unique(SETTINGS_ID))
        // width fixed; no fixed height (a zero height would collapse the scroll area)
        .default_width(500.0)
        .min_width(420.0)
        .max_width(500.0)
        .resizable(false)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_TOP, [0.0, SETTINGS_TOP])
        .open(open)
        .show(ctx, |ui| {
        egui::ScrollArea::vertical().id_salt("settings_scroll").max_height(max_h).min_scrolled_height(max_h).auto_shrink([false, true]).show(ui, |ui| {
        ui.label(theme::overline("APPEARANCE", &t));
        ui.label("Theme");
        out.changed |= widgets::segmented(
            ui,
            &mut s.theme,
            &[(ThemeChoice::Dark, "Dark"), (ThemeChoice::Light, "Light"), (ThemeChoice::System, "System"), (ThemeChoice::HighContrast, "High contrast")],
        );
        note(ui, "System follows your computer's light or dark setting.", t.text_muted);
        note(ui, BENCH_NOTE, t.text_muted);
        ui.add_space(theme::SP_S);
        ui.horizontal(|ui| {
            ui.label("Text size");
            // Rescaling the whole UI while the handle is held would move the slider away from the pointer and make the
            // window jump. So a drag only moves the handle; the size is applied when it is released (or at once for a
            // click, a key press or a typed value).
            let pending_id = egui::Id::unique("settings_text_size_pending");
            let mut pct: f32 = ui.data(|d| d.get_temp(pending_id)).unwrap_or((s.text_scale * 100.0).round());
            let r = ui.add(egui::Slider::new(&mut pct, 80.0..=160.0).step_by(10.0).custom_formatter(|v, _| pct_label(v)).custom_parser(|t| t.trim().trim_end_matches('%').trim().parse().ok()));
            if r.changed() {
                ui.data_mut(|d| d.insert_temp(pending_id, pct));
            }
            let held = r.dragged() || r.is_pointer_button_down_on();
            if !held && ui.data(|d| d.get_temp::<f32>(pending_id)).is_some() {
                ui.data_mut(|d| d.remove_temp::<f32>(pending_id));
                if (pct / 100.0 - s.text_scale).abs() > f32::EPSILON {
                    s.text_scale = pct / 100.0;
                    out.changed = true;
                }
            }
        });
        // backlog-1 P: plot labels only, on top of Text size (which scales everything)
        ui.horizontal(|ui| {
            ui.label(PLOT_TEXT_LABEL).on_hover_text(PLOT_TEXT_TIP);
            out.changed |= widgets::segmented(ui, &mut s.plot_text, &PlotTextSize::ALL.map(|p| (p, p.label())));
        });
        note(ui, PLOT_TEXT_NOTE, t.text_muted);
        out.changed |= ui.checkbox(&mut s.reduce_motion, "Reduce motion (no spike flashes, no confetti, no sliding)").changed();
        ui.add_space(theme::SP_S);
        ui.label(theme::overline("SAVING", &t));
        out.changed |= ui.checkbox(&mut s.autosave, "Keep a recovery copy of my network every 10 seconds").changed();
        note(ui, "Your network comes back the next time BioNet starts.", t.text_muted);
        ui.add_space(theme::SP_S);
        ui.label(theme::overline("LAB TOOLS", &t));
        let mut lab = s.workspace == crate::workspace::Workspace::Research;
        if ui.checkbox(&mut lab, "Lab tools: timed runs, sweeps, instruments, the run log, export and the full menus").changed() {
            s.workspace = if lab { crate::workspace::Workspace::Research } else { crate::workspace::Workspace::Lab };
            out.changed = true;
        }
        note(ui, "The same as the Lab tools switch in the bench bar (Ctrl+3 on, Ctrl+2 off).", t.text_muted);
        ui.add_space(theme::SP_S);
        ui.label(theme::overline("WINDOW", &t));
        let frame_changed = ui.checkbox(&mut s.system_titlebar, TITLEBAR_CHECK).changed();
        out.changed |= frame_changed;
        note(ui, TITLEBAR_NOTE, t.text_muted);
        if titlebar_forced {
            note(ui, TITLEBAR_FORCED, t.warning);
        } else if s.system_titlebar != start.0 {
            // backlog-1 R: no confirmation; say it is saved and when it applies
            note(ui, TITLEBAR_PENDING, t.info);
            if frame_changed {
                out.restart_toast = restart_toast_once(ctx, 0, TITLEBAR_TOAST);
            }
        }
        if let Some(g) = game_features {
            ui.add_space(theme::SP_S);
            ui.label(theme::overline("GAME", &t));
            out.changed |= ui.checkbox(g, "Game features (stars, XP, badges and the world map)").changed();
        }
        ui.add_space(theme::SP_S);
        ui.label(theme::overline("PROGRESS", &t));
        if *confirm_reset {
            ui.add(egui::Label::new(reset_confirm_text(game_on)).wrap());
            ui.horizontal(|ui| {
                if widgets::button(ui, Kind::Danger, None, RESET_YES, true).clicked() {
                    out.reset_progress = true;
                    *confirm_reset = false;
                }
                if widgets::button(ui, Kind::Secondary, None, "Cancel", true).clicked() {
                    *confirm_reset = false;
                }
            });
        } else if widgets::button(ui, Kind::Danger, None, RESET_BUTTON, true).clicked() {
            *confirm_reset = true;
        }
        ui.add_space(theme::SP_S);
        egui::CollapsingHeader::new("Advanced (compute device, code editor)").id_salt("settings_advanced").default_open(false).show(ui, |ui| {
            ui.add(egui::Label::new(BACKEND_NOTE).wrap());
            let device_changed = widgets::segmented(ui, &mut s.backend, &[Backend::Auto, Backend::Cpu, Backend::Gpu].map(|b| (b, b.label())));
            out.changed |= device_changed;
            if s.backend != start.1 {
                note(ui, BACKEND_PENDING, t.info);
                if device_changed {
                    out.restart_toast = restart_toast_once(ctx, 1, BACKEND_TOAST);
                }
            }
            ui.horizontal(|ui| {
                ui.label("Code editor");
                out.changed |= ui.add(egui::TextEdit::singleline(&mut s.editor_command).desired_width(240.0)).changed();
            });
            note(ui, "Leave empty to use VS Code, or type the full path of the program that opens component files.", t.text_muted);
        });
        });
    });
    if out.changed {
        *s = s.clone().sanitized();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_size_label_has_no_decimals() {
        assert_eq!(pct_label(100.0), "100%");
        assert_eq!(pct_label(140.0), "140%");
    }

    #[test]
    fn sanitize_clamps() {
        let mk = |x: f32| Settings { text_scale: x, ..Default::default() }.sanitized().text_scale;
        assert_eq!(mk(3.0), 1.6);
        assert_eq!(mk(0.1), 0.8);
        assert_eq!(mk(f32::NAN), 1.0);
    }

    #[test]
    fn settings_json_defaults() {
        let s: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(s, Settings::default());
        let s: Settings = serde_json::from_str(r#"{"reduce_motion": true, "future_key": 1}"#).unwrap();
        assert!(s.reduce_motion && s.autosave);
    }

    #[test]
    fn old_settings_file_loads_new_fields_default() {
        let s: Settings = serde_json::from_str(r#"{"text_scale":1.2,"reduce_motion":false,"high_contrast":false,"autosave":true,"theme":"light"}"#).unwrap();
        assert_eq!(s.workspace, crate::workspace::Workspace::Lab, "a file from before Lab tools opens with them off");
        assert_eq!(s.editor_command, "");
        assert_eq!(s.backend, Backend::Auto);
        assert_eq!(s.dock_width, None);
        assert_eq!(s.system_titlebar, !cfg!(windows));
        assert_eq!(s.plot_text, PlotTextSize::Normal);
        let s: Settings = serde_json::from_str(r#"{"workspace":"research","editor_command":"code","backend":"gpu"}"#).unwrap();
        assert_eq!((s.workspace, s.editor_command.as_str(), s.backend), (crate::workspace::Workspace::Research, "code", Backend::Gpu));
        assert_eq!(Backend::Gpu.env_value(), Some("gpu"));
        assert_eq!(Backend::Auto.env_value(), None);
    }

    #[test]
    fn system_titlebar_default_per_platform() {
        assert_eq!(Settings::default().system_titlebar, !cfg!(windows));
        let s: Settings = serde_json::from_str(r#"{"text_scale":1.2}"#).unwrap();
        assert_eq!(s.system_titlebar, !cfg!(windows));
        let s: Settings = serde_json::from_str(r#"{"system_titlebar":true}"#).unwrap();
        assert!(s.system_titlebar);
    }

    #[test]
    fn theme_default_dark() {
        let s: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(s.theme, ThemeChoice::Dark);
    }

    #[test]
    fn migrates_high_contrast() {
        let s: Settings = serde_json::from_str(r#"{"high_contrast": true}"#).unwrap();
        let s = s.sanitized();
        assert_eq!(s.theme, ThemeChoice::HighContrast);
        assert!(s.high_contrast);
    }

    #[test]
    fn theme_json_names() {
        let s: Settings = serde_json::from_str(r#"{"theme":"light"}"#).unwrap();
        assert_eq!(s.theme, ThemeChoice::Light);
        let s: Settings = serde_json::from_str(r#"{"theme":"high_contrast"}"#).unwrap();
        assert_eq!(s.theme, ThemeChoice::HighContrast);
        assert_eq!(serde_json::to_string(&ThemeChoice::System).unwrap(), "\"system\"");
    }

    #[test]
    fn dock_width_json() {
        let s: Settings = serde_json::from_str(r#"{"dock_width": 512}"#).unwrap();
        assert_eq!(s.dock_width, Some(512.0));
        let s: Settings = serde_json::from_str(r#"{"dock_width": null}"#).unwrap();
        assert_eq!(s.dock_width, None);
        assert!(!serde_json::to_string(&Settings::default()).unwrap().contains("dock_width"), "None is not written");
        let s = Settings { dock_width: Some(600.0), ..Default::default() };
        let back: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back.dock_width, Some(600.0));
        assert_eq!(Settings { dock_width: Some(5.0), ..Default::default() }.sanitized().dock_width, Some(crate::app::DOCK_MIN_W));
        assert_eq!(Settings { dock_width: Some(f32::NAN), ..Default::default() }.sanitized().dock_width, None);
    }

    #[test]
    fn plot_text_json() {
        let pt = |j: &str| serde_json::from_str::<Settings>(j).unwrap();
        assert_eq!(pt("{}").plot_text, PlotTextSize::Normal);
        assert_eq!(pt(r#"{"plot_text":"large"}"#).plot_text, PlotTextSize::Large);
        assert_eq!(pt(r#"{"plot_text":"extra_large"}"#).plot_text, PlotTextSize::ExtraLarge);
        let s = pt(r#"{"plot_text":"huge","reduce_motion":true}"#);
        assert_eq!(s.plot_text, PlotTextSize::Normal);
        assert!(s.reduce_motion);
        assert_eq!(pt(r#"{"plot_text":3}"#).plot_text, PlotTextSize::Normal);
        assert_eq!(pt(r#"{"plot_text":null}"#).plot_text, PlotTextSize::Normal);
        assert_eq!(serde_json::to_string(&PlotTextSize::ExtraLarge).unwrap(), "\"extra_large\"");
    }

    #[test]
    fn plot_text_is_the_last_field() {
        assert!(serde_json::to_string(&Settings::default()).unwrap().ends_with(r#""plot_text":"normal"}"#));
        let s = Settings { plot_text: PlotTextSize::Large, ..Default::default() };
        let back: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back.plot_text, PlotTextSize::Large);
    }

    #[test]
    fn plot_text_scale_and_labels() {
        assert_eq!(PlotTextSize::ALL.map(|p| p.scale()), [1.0, 1.25, 1.5]);
        assert_eq!(PlotTextSize::ALL.map(|p| p.label()), ["Normal", "Large", "Extra large"]);
    }

    #[test]
    fn plot_text_scene_suffix() {
        assert_eq!(plot_text_scene("plots+large"), Some(("plots", PlotTextSize::Large)));
        assert_eq!(plot_text_scene("instr_fi+xl"), Some(("instr_fi", PlotTextSize::ExtraLarge)));
        assert_eq!(plot_text_scene("plots"), None);
        assert_eq!(plot_text_scene("ws_lab_1180+xl"), Some(("ws_lab_1180", PlotTextSize::ExtraLarge)));
    }

    #[test]
    fn restart_notes_say_next_start() {
        assert!(TITLEBAR_NOTE.ends_with(RESTART_NOTE));
        assert!(BACKEND_NOTE.ends_with(RESTART_NOTE));
        assert!(BACKEND_NOTE.starts_with("Compute device"));
        assert_eq!(crate::widgets::toast_kind(TITLEBAR_TOAST), crate::widgets::ToastKind::Info);
        assert_eq!(crate::widgets::toast_kind(BACKEND_TOAST), crate::widgets::ToastKind::Info);
    }

    #[test]
    fn look_follows_theme() {
        let s = Settings { theme: ThemeChoice::HighContrast, ..Default::default() };
        assert!(s.look().high_contrast);
        assert!(!Settings::default().look().high_contrast);
    }
}

#[cfg(all(test, feature = "mock"))]
mod window_tests {
    use super::*;
    use crate::headless::Headless;
    use crate::shot::{collect_texts, visible_texts};

    fn confirming(game_on: bool) -> Headless {
        let mut h = Headless::new();
        h.set_height(1400.0);
        h.frames(3);
        h.app.game.core.enabled = game_on;
        h.app.show_settings = true;
        h.app.settings_confirm_reset = true;
        h.frames(3);
        h
    }

    #[test]
    fn reset_confirm_lists_what_is_lost() {
        let on = collect_texts(&confirming(true).last_shapes);
        assert!(on.iter().any(|t| t == RESET_CONFIRM_GAME), "{on:?}");
        assert!(on.iter().any(|t| t == RESET_YES));
        let off = collect_texts(&confirming(false).last_shapes);
        assert!(off.iter().any(|t| t == RESET_CONFIRM_PLAIN), "{off:?}");
        assert!(!off.iter().any(|t| t.contains("stars, XP, badges and streak")), "{off:?}");
    }

    #[test]
    fn reset_keeps_notes_and_clears_finished_lessons() {
        let d = std::env::temp_dir().join(format!("bionet-settings-test-{}-reset", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let mut h = confirming(true);
        h.app.paths = crate::storage::Paths { config: Some(d.join("cfg")), docs: Some(d.join("docs")), profile: None };
        h.app.tutorial.store_path = Some(d.join("cfg").join("tutorial.json"));
        h.app.tutorial.store.notes.insert("t00_01_welcome".into(), "my note".into());
        h.app.tutorial.store.lessons.insert("t00_01_welcome".into(), Default::default());
        h.app.tutorial.store.last = Some(crate::tutorial::progress::LastPlace { lesson: "t00_01_welcome".into(), step: None });
        h.app.progress.lessons.insert("bionet.lesson.00_basics".into(), Default::default());
        h.frames(2);
        let (_, r) = visible_texts(&h.last_shapes, h.screen).into_iter().find(|(t, _)| t == RESET_YES).expect("confirm button");
        h.click(r.center());
        h.frames(2);
        assert!(h.app.progress.lessons.is_empty());
        assert!(h.app.tutorial.store.lessons.is_empty() && h.app.tutorial.store.last.is_none());
        assert_eq!(h.app.tutorial.store.notes.get("t00_01_welcome").map(String::as_str), Some("my note"));
        assert!(!h.app.settings_confirm_reset);
        let _ = std::fs::remove_dir_all(&d);
    }

    fn texts(h: &Headless) -> Vec<String> {
        collect_texts(&h.last_shapes)
    }

    fn click_text(h: &mut Headless, text: &str) {
        let (_, r) = visible_texts(&h.last_shapes, h.screen).into_iter().find(|(t, _)| t == text).unwrap_or_else(|| panic!("no visible text {text:?}"));
        h.click(r.center());
        h.frames(3);
    }

    fn open_settings(h: &mut Headless) {
        h.set_height(1400.0);
        h.frames(3);
        h.app.show_settings = true;
        h.frames(3);
    }

    fn toast_count(h: &Headless, text: &str) -> usize {
        h.app.toasts.iter().filter(|(t, _)| t == text).count()
    }

    fn font_sizes_of(shapes: &[egui::epaint::ClippedShape], text: &str) -> Vec<f32> {
        fn walk(s: &egui::Shape, text: &str, out: &mut Vec<f32>) {
            match s {
                egui::Shape::Vec(v) => v.iter().for_each(|x| walk(x, text, out)),
                egui::Shape::Text(t) if t.galley.text() == text => out.push(t.galley.job.sections[0].format.font_id.size),
                _ => {}
            }
        }
        let mut out = Vec::new();
        for c in shapes {
            walk(&c.shape, text, &mut out);
        }
        out
    }

    #[test]
    fn plot_text_applies_at_once() {
        let mut h = Headless::new();
        h.frames(3);
        h.app.load_demo();
        h.settle(6, 40);
        assert_eq!(font_sizes_of(&h.last_shapes, "t (ms)"), [11.0, 11.0]);
        h.app.show_settings = true;
        h.frames(3);
        click_text(&mut h, "Large");
        assert_eq!(h.app.settings.plot_text, PlotTextSize::Large);
        assert_eq!(crate::theme::plot_text(&h.ctx), 1.25);
        assert_eq!(font_sizes_of(&h.last_shapes, "t (ms)"), [13.75, 13.75]);
    }

    #[test]
    fn restart_hints_sit_under_both_restart_settings() {
        let mut h = Headless::new();
        open_settings(&mut h);
        assert!(texts(&h).iter().any(|t| t.contains(TITLEBAR_NOTE)));
        click_text(&mut h, "Advanced (compute device, code editor)");
        let t = texts(&h);
        assert!(t.iter().any(|t| t.contains(BACKEND_NOTE)), "{t:?}");
        assert!(!t.iter().any(|t| t.contains(TITLEBAR_PENDING) || t.contains(BACKEND_PENDING)));
        assert!(h.app.toasts.is_empty());
    }

    #[test]
    fn changing_the_frame_notes_it_and_toasts_once() {
        let mut h = Headless::new();
        open_settings(&mut h);
        let before = h.app.settings.system_titlebar;
        click_text(&mut h, TITLEBAR_CHECK);
        assert_eq!(h.app.settings.system_titlebar, !before);
        assert!(texts(&h).iter().any(|t| t.contains(TITLEBAR_PENDING)));
        assert_eq!(toast_count(&h, TITLEBAR_TOAST), 1);
        click_text(&mut h, TITLEBAR_CHECK);
        assert_eq!(h.app.settings.system_titlebar, before);
        assert!(!texts(&h).iter().any(|t| t.contains(TITLEBAR_PENDING)));
        assert_eq!(toast_count(&h, TITLEBAR_TOAST), 1);
        click_text(&mut h, TITLEBAR_CHECK);
        assert!(texts(&h).iter().any(|t| t.contains(TITLEBAR_PENDING)));
        assert_eq!(toast_count(&h, TITLEBAR_TOAST), 1);
    }

    #[test]
    fn changing_the_compute_device_notes_it_and_toasts_once() {
        let mut h = Headless::new();
        open_settings(&mut h);
        click_text(&mut h, "Advanced (compute device, code editor)");
        click_text(&mut h, "GPU");
        assert_eq!(h.app.settings.backend, Backend::Gpu);
        assert!(texts(&h).iter().any(|t| t.contains(BACKEND_PENDING)));
        assert_eq!(toast_count(&h, BACKEND_TOAST), 1);
        click_text(&mut h, "Automatic");
        assert!(!texts(&h).iter().any(|t| t.contains(BACKEND_PENDING)));
    }

    #[test]
    fn forced_frame_shows_no_pending_note() {
        let mut h = Headless::new();
        h.app.titlebar_forced = true;
        open_settings(&mut h);
        click_text(&mut h, TITLEBAR_CHECK);
        let t = texts(&h);
        assert!(t.iter().any(|t| t.contains(TITLEBAR_FORCED)));
        assert!(!t.iter().any(|t| t.contains(TITLEBAR_PENDING)));
        assert_eq!(toast_count(&h, TITLEBAR_TOAST), 0);
    }

    #[test]
    fn settings_window_fits_the_window() {
        let mut h = Headless::new();
        h.frames(3);
        h.app.show_settings = true;
        h.frames(3);
        let rect = |h: &Headless| h.ctx.memory(|m| m.area_rect(egui::Id::unique(SETTINGS_ID))).expect("settings window");
        assert!(rect(&h).max.y <= h.screen.max.y + 0.5, "{:?}", rect(&h));
        let t: Vec<String> = visible_texts(&h.last_shapes, h.screen).into_iter().map(|(t, _)| t).collect();
        for want in ["Plot text size", "Text size", "Advanced (compute device, code editor)"] {
            assert!(t.iter().any(|x| x == want), "{want}: {t:?}");
        }
        click_text(&mut h, "Advanced (compute device, code editor)");
        h.frames(2);
        assert!(rect(&h).max.y <= h.screen.max.y + 0.5, "{:?}", rect(&h));
    }
}
