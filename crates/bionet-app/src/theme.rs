//! Design tokens (chrome and bench), fonts, the egui Style/Visuals mapping and text helpers.
use egui::epaint::Shadow;
use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, RichText, Stroke, TextStyle};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeChoice {
    #[default]
    Dark,
    Light,
    System,
    HighContrast,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeKind {
    Dark,
    Light,
    HighContrast,
}

/// System -> Light when the OS says Light, else Dark. Others map 1:1.
pub fn resolve(choice: ThemeChoice, system: Option<egui::Theme>) -> ThemeKind {
    match choice {
        ThemeChoice::Dark => ThemeKind::Dark,
        ThemeChoice::Light => ThemeKind::Light,
        ThemeChoice::HighContrast => ThemeKind::HighContrast,
        ThemeChoice::System => {
            if system == Some(egui::Theme::Light) {
                ThemeKind::Light
            } else {
                ThemeKind::Dark
            }
        }
    }
}

pub const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    pub name: &'static str,
    pub dark: bool,
    pub bg_base: Color32,
    pub bg_raised: Color32,
    pub bg_sunken: Color32,
    pub bg_hover: Color32,
    pub bg_active: Color32,
    pub line: Color32,
    pub line_strong: Color32,
    pub input_border: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub text_faint: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_soft: Color32,
    pub on_accent: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub info: Color32,
    pub success_soft: Color32,
    pub warning_soft: Color32,
    pub danger_soft: Color32,
    pub info_soft: Color32,
    pub kind_neuron: Color32,
    pub kind_input: Color32,
    pub kind_synapse: Color32,
    pub kind_other: Color32,
    pub kind_neuron_soft: Color32,
    pub kind_input_soft: Color32,
    pub kind_synapse_soft: Color32,
    pub kind_other_soft: Color32,
    pub tab_lesson: Color32,
    pub tab_inspector: Color32,
    pub tab_docs: Color32,
    pub shadow_alpha: u8,
    pub popup_shadow_alpha: u8,
}

impl Tokens {
    pub const DARK: Tokens = Tokens {
        name: "dark",
        dark: true,
        bg_base: hex(0x16141F),
        bg_raised: hex(0x1F1C2B),
        bg_sunken: hex(0x100E17),
        bg_hover: hex(0x2A2639),
        bg_active: hex(0x353047),
        line: hex(0x332F45),
        line_strong: hex(0x48425E),
        input_border: hex(0x6E6889),
        text: hex(0xEEEAF5),
        text_muted: hex(0xA9A3BC),
        text_faint: hex(0x706A86),
        accent: hex(0xA08CFF),
        accent_hover: hex(0xB6A6FF),
        accent_soft: hex(0x2E2752),
        on_accent: hex(0x120B2A),
        success: hex(0x34C79A),
        warning: hex(0xF2A33A),
        danger: hex(0xFF7F50),
        info: hex(0x56B4E9),
        success_soft: hex(0x163A30),
        warning_soft: hex(0x3D2C12),
        danger_soft: hex(0x41201A),
        info_soft: hex(0x153149),
        kind_neuron: hex(0x56B4E9),
        kind_input: hex(0xF2A33A),
        kind_synapse: hex(0xE58AC0),
        kind_other: hex(0xA9A3BC),
        kind_neuron_soft: hex(0x16314A),
        kind_input_soft: hex(0x3D2C12),
        kind_synapse_soft: hex(0x3B1F35),
        kind_other_soft: hex(0x2A2639),
        tab_lesson: hex(0xF2A33A),
        tab_inspector: hex(0x56B4E9),
        tab_docs: hex(0x3FC1A8),
        shadow_alpha: 120,
        popup_shadow_alpha: 100,
    };
    pub const LIGHT: Tokens = Tokens {
        name: "light",
        dark: false,
        bg_base: hex(0xFBF8F3),
        bg_raised: hex(0xFFFFFF),
        bg_sunken: hex(0xF3EEE6),
        bg_hover: hex(0xEFE8DD),
        bg_active: hex(0xE5DCCD),
        line: hex(0xE2D9CB),
        line_strong: hex(0xCDBFAA),
        input_border: hex(0x8C8170),
        text: hex(0x231F2E),
        text_muted: hex(0x5C566B),
        text_faint: hex(0x9A93A6),
        accent: hex(0x5B47D6),
        accent_hover: hex(0x4A37C2),
        accent_soft: hex(0xECE8FF),
        on_accent: hex(0xFFFFFF),
        success: hex(0x007553),
        warning: hex(0x8F5400),
        danger: hex(0xB03F12),
        info: hex(0x0067A3),
        success_soft: hex(0xDFF4EA),
        warning_soft: hex(0xFCEFD8),
        danger_soft: hex(0xFCE5DA),
        info_soft: hex(0xDEEFFA),
        kind_neuron: hex(0x0068A8),
        kind_input: hex(0x9A5800),
        kind_synapse: hex(0xA83A7C),
        kind_other: hex(0x5C566B),
        kind_neuron_soft: hex(0xDDEEFA),
        kind_input_soft: hex(0xFCEFD8),
        kind_synapse_soft: hex(0xF9E3F0),
        kind_other_soft: hex(0xEFE8DD),
        tab_lesson: hex(0x9A5800),
        tab_inspector: hex(0x0068A8),
        tab_docs: hex(0x006B5E),
        shadow_alpha: 40,
        popup_shadow_alpha: 30,
    };
    pub const HIGH_CONTRAST: Tokens = Tokens {
        name: "high_contrast",
        dark: true,
        bg_base: hex(0x000000),
        bg_raised: hex(0x0A0A0A),
        bg_sunken: hex(0x000000),
        bg_hover: hex(0x1F1F1F),
        bg_active: hex(0x333333),
        line: hex(0xC8C8C8),
        line_strong: hex(0xFFFFFF),
        input_border: hex(0xFFFFFF),
        text: hex(0xFFFFFF),
        text_muted: hex(0xE0E0E0),
        text_faint: hex(0xBDBDBD),
        accent: hex(0xFFE600),
        accent_hover: hex(0xFFF066),
        accent_soft: hex(0x3D3700),
        on_accent: hex(0x000000),
        success: hex(0x5CF2C0),
        warning: hex(0xFFB000),
        danger: hex(0xFF8A50),
        info: hex(0x7AC8FF),
        success_soft: hex(0x003D2B),
        warning_soft: hex(0x3D2A00),
        danger_soft: hex(0x3D1A0A),
        info_soft: hex(0x0A2A40),
        kind_neuron: hex(0x7AC8FF),
        kind_input: hex(0xFFB000),
        kind_synapse: hex(0xFF8CD0),
        kind_other: hex(0xE0E0E0),
        kind_neuron_soft: hex(0x0A2A40),
        kind_input_soft: hex(0x3D2A00),
        kind_synapse_soft: hex(0x3D0F2C),
        kind_other_soft: hex(0x1F1F1F),
        tab_lesson: hex(0xFFB000),
        tab_inspector: hex(0x7AC8FF),
        tab_docs: hex(0x5CF2C0),
        shadow_alpha: 0,
        popup_shadow_alpha: 0,
    };

    pub fn of(kind: ThemeKind) -> Tokens {
        match kind {
            ThemeKind::Dark => Tokens::DARK,
            ThemeKind::Light => Tokens::LIGHT,
            ThemeKind::HighContrast => Tokens::HIGH_CONTRAST,
        }
    }

    /// Every colour token with its name (used by the exact-value test and debug prints).
    pub fn fields(&self) -> Vec<(&'static str, Color32)> {
        vec![
            ("bg_base", self.bg_base),
            ("bg_raised", self.bg_raised),
            ("bg_sunken", self.bg_sunken),
            ("bg_hover", self.bg_hover),
            ("bg_active", self.bg_active),
            ("line", self.line),
            ("line_strong", self.line_strong),
            ("input_border", self.input_border),
            ("text", self.text),
            ("text_muted", self.text_muted),
            ("text_faint", self.text_faint),
            ("accent", self.accent),
            ("accent_hover", self.accent_hover),
            ("accent_soft", self.accent_soft),
            ("on_accent", self.on_accent),
            ("success", self.success),
            ("warning", self.warning),
            ("danger", self.danger),
            ("info", self.info),
            ("success_soft", self.success_soft),
            ("warning_soft", self.warning_soft),
            ("danger_soft", self.danger_soft),
            ("info_soft", self.info_soft),
            ("kind_neuron", self.kind_neuron),
            ("kind_input", self.kind_input),
            ("kind_synapse", self.kind_synapse),
            ("kind_other", self.kind_other),
            ("kind_neuron_soft", self.kind_neuron_soft),
            ("kind_input_soft", self.kind_input_soft),
            ("kind_synapse_soft", self.kind_synapse_soft),
            ("kind_other_soft", self.kind_other_soft),
            ("tab_lesson", self.tab_lesson),
            ("tab_inspector", self.tab_inspector),
            ("tab_docs", self.tab_docs),
        ]
    }

    pub fn get(&self, name: &str) -> Color32 {
        self.fields().into_iter().find(|(n, _)| *n == name).map(|(_, c)| c).unwrap_or_else(|| panic!("no token {name}"))
    }

    /// Colour of a component kind (icons, palette groups, docs headers).
    pub fn kind_color(&self, kind: bionet_core::ir::Kind) -> Color32 {
        use bionet_core::ir::Kind;
        match kind {
            Kind::Neuron => self.kind_neuron,
            Kind::Input => self.kind_input,
            Kind::Synapse => self.kind_synapse,
            _ => self.kind_other,
        }
    }

    pub fn kind_soft(&self, kind: bionet_core::ir::Kind) -> Color32 {
        use bionet_core::ir::Kind;
        match kind {
            Kind::Neuron => self.kind_neuron_soft,
            Kind::Input => self.kind_input_soft,
            Kind::Synapse => self.kind_synapse_soft,
            _ => self.kind_other_soft,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bench {
    pub canvas_bg: Color32,
    pub grid_minor: Color32,
    pub grid_major: Color32,
    pub card_body: Color32,
    pub card_body_hover: Color32,
    pub card_border: Color32,
    pub card_title: Color32,
    pub card_sub: Color32,
    pub plot_bg: Color32,
    pub plot_frame: Color32,
    pub plot_grid: Color32,
    pub plot_band_alt: Color32,
    pub axis_text: Color32,
    pub chip_bg: Color32,
    pub crosshair: Color32,
    pub selection: Color32,
    pub focus: Color32,
    pub highlight: Color32,
    pub spike_flash: Color32,
    pub link_exc: Color32,
    pub link_inh: Color32,
    pub snap_invalid: Color32,
    /// A light canvas: part colours are drawn in their darker ink (`Bench::ink`).
    pub light: bool,
}

/// Part and series colours and their inks for a light canvas: at least 3:1 on cream and white (lines, marks,
/// bold labels) and still apart for colour-blind eyes. Plain darkening merges orange, vermillion and yellow.
const LIGHT_INKS: [(Color32, Color32); 9] = [
    (crate::colors::ORANGE, hex(0xC77E00)),
    (crate::colors::YELLOW, hex(0x43360A)),
    (crate::colors::SKY_BLUE, hex(0x1B97C0)),
    (crate::colors::CYAN, hex(0x006275)),
    (crate::colors::BLUISH_GREEN, hex(0x00785A)),
    (crate::colors::REDDISH_PURPLE, hex(0x490436)),
    (crate::colors::VERMILLION, hex(0xE66551)),
    (crate::colors::BLUE, hex(0x00578A)),
    (crate::colors::POP_OTHER, hex(0x5C6475)),
];

impl Bench {
    pub const DARK: Bench = Bench {
        canvas_bg: hex(0x0E0D14),
        grid_minor: hex(0x221F2D),
        grid_major: hex(0x2F2B3D),
        card_body: hex(0x18161F),
        card_body_hover: hex(0x1F1C28),
        card_border: hex(0x332F45),
        card_title: hex(0xEEEAF5),
        card_sub: hex(0xA9A3BC),
        plot_bg: hex(0x0E0D14),
        plot_frame: hex(0x2A2638),
        plot_grid: hex(0x1F1C29),
        plot_band_alt: hex(0x13111A),
        axis_text: hex(0x958FA8),
        chip_bg: hex(0x1F1C2B),
        crosshair: hex(0xFFFFFF),
        selection: hex(0xA08CFF),
        focus: hex(0xFF7A33),
        highlight: hex(0xE69F00),
        spike_flash: hex(0xFFFFFF),
        link_exc: hex(0x009E73),
        link_inh: hex(0xCC79A7),
        snap_invalid: hex(0xD55E00),
        light: false,
    };
    pub const HIGH_CONTRAST: Bench = Bench {
        canvas_bg: hex(0x000000),
        grid_minor: hex(0x333333),
        grid_major: hex(0x555555),
        card_body: hex(0x0A0A0A),
        card_body_hover: hex(0x141414),
        card_border: hex(0xFFFFFF),
        card_title: hex(0xFFFFFF),
        card_sub: hex(0xE0E0E0),
        plot_bg: hex(0x000000),
        plot_frame: hex(0xFFFFFF),
        plot_grid: hex(0x3A3A3A),
        plot_band_alt: hex(0x0D0D0D),
        axis_text: hex(0xE0E0E0),
        chip_bg: hex(0x141414),
        crosshair: hex(0xFFFFFF),
        selection: hex(0xFFE600),
        focus: hex(0xFF7A33),
        highlight: hex(0xFFB000),
        spike_flash: hex(0xFFFFFF),
        link_exc: hex(0x2BD9A8),
        link_inh: hex(0xFF8CD0),
        snap_invalid: hex(0xFF8A50),
        light: false,
    };
    /// Light theme and projector mode (Designer D10): cream stage, white cards and plots.
    pub const LIGHT: Bench = Bench {
        canvas_bg: hex(0xFAF8F3),
        grid_minor: hex(0xECE8DF),
        grid_major: hex(0xDED8CC),
        card_body: hex(0xFFFFFF),
        card_body_hover: hex(0xF5F1EA),
        card_border: hex(0xD9D3C7),
        card_title: hex(0x1D1A24),
        card_sub: hex(0x5E586B),
        plot_bg: hex(0xFFFFFF),
        plot_frame: hex(0xD9D3C7),
        plot_grid: hex(0xEEEAE2),
        plot_band_alt: hex(0xF7F4EE),
        axis_text: hex(0x6B6578),
        chip_bg: hex(0xF3EEE6),
        crosshair: hex(0x1D1A24),
        selection: hex(0x5B47D6),
        focus: hex(0xC2410C),
        highlight: hex(0xA86400),
        spike_flash: hex(0xFFB000),
        link_exc: hex(0x00785A),
        link_inh: hex(0xB4558F),
        snap_invalid: hex(0xB03F12),
        light: true,
    };

    pub fn of(kind: ThemeKind) -> Bench {
        match kind {
            ThemeKind::HighContrast => Bench::HIGH_CONTRAST,
            ThemeKind::Light => Bench::LIGHT,
            ThemeKind::Dark => Bench::DARK,
        }
    }

    /// A part or series colour as drawn on this bench: unchanged on dark, its darker ink on a light canvas.
    pub fn ink(&self, c: Color32) -> Color32 {
        if !self.light {
            return c;
        }
        LIGHT_INKS.iter().find(|(k, _)| *k == c).map(|(_, v)| *v).unwrap_or_else(|| mix(c, Color32::BLACK, 0.35))
    }

    pub fn fields(&self) -> Vec<(&'static str, Color32)> {
        vec![
            ("canvas_bg", self.canvas_bg),
            ("grid_minor", self.grid_minor),
            ("grid_major", self.grid_major),
            ("card_body", self.card_body),
            ("card_body_hover", self.card_body_hover),
            ("card_border", self.card_border),
            ("card_title", self.card_title),
            ("card_sub", self.card_sub),
            ("plot_bg", self.plot_bg),
            ("plot_frame", self.plot_frame),
            ("plot_grid", self.plot_grid),
            ("plot_band_alt", self.plot_band_alt),
            ("axis_text", self.axis_text),
            ("chip_bg", self.chip_bg),
            ("crosshair", self.crosshair),
            ("selection", self.selection),
            ("focus", self.focus),
            ("highlight", self.highlight),
            ("spike_flash", self.spike_flash),
            ("link_exc", self.link_exc),
            ("link_inh", self.link_inh),
            ("snap_invalid", self.snap_invalid),
        ]
    }
}

// ---- spacing, rounding, strokes, shadows ----
pub const SP_XS: f32 = 4.0;
pub const SP_S: f32 = 6.0;
pub const SP_M: f32 = 8.0;
pub const SP_L: f32 = 12.0;
pub const SP_XL: f32 = 16.0;
pub const SP_XXL: f32 = 24.0;
pub const R_SM: u8 = 4;
pub const R_MD: u8 = 8;
pub const R_LG: u8 = 12;
pub const R_XL: u8 = 16;
pub const CONTROL_H: f32 = 30.0;
pub const SMALL_CONTROL_H: f32 = 26.0;
pub const TOPBAR_MENU_H: f32 = 36.0;
pub const TOPBAR_TRANSPORT_H: f32 = 140.0;
/// App-drawn title bar (docs/plans/ui-titlebar.md).
pub const TITLEBAR_BTN_W: f32 = 46.0;
pub const TITLEBAR_GLYPH: f32 = 10.0;
pub const RESIZE_EDGE: f32 = 8.0;
pub const RESIZE_EDGE_TOP: f32 = 4.0;
pub const RESIZE_CORNER: f32 = 16.0;
/// Empty, draggable room the title block always leaves free.
pub const TITLE_DRAG_MIN: f32 = 48.0;
/// The project name is shortened (...) down to this width, then hidden.
pub const TITLE_PROJECT_MIN: f32 = 80.0;
/// Below this window width the "Use the practice engine now" offer in the custom bar is an icon button.
pub const TITLEBAR_COMPACT_W: f32 = 1200.0;
/// Close button hover / pressed fill (same in every theme, as on Windows 11) and its glyph colour.
pub const CLOSE_HOVER: Color32 = hex(0xC42B1C);
pub const CLOSE_PRESSED: Color32 = hex(0xA9271A);
pub const ON_CLOSE: Color32 = Color32::WHITE;
pub const HAIRLINE: f32 = 1.0;
pub const FOCUS_W: f32 = 2.0;
pub const SELECT_W: f32 = 2.0;

pub fn window_shadow(t: &Tokens) -> Shadow {
    Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(t.shadow_alpha) }
}
pub fn popup_shadow(t: &Tokens) -> Shadow {
    Shadow { offset: [0, 4], blur: 14, spread: 0, color: Color32::from_black_alpha(t.popup_shadow_alpha) }
}
pub fn card_shadow() -> Shadow {
    Shadow { offset: [0, 3], blur: 12, spread: 0, color: Color32::from_black_alpha(120) }
}
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8 };
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}
pub fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

// ---- fonts ----
const INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");

pub fn bold() -> FontFamily {
    FontFamily::Name("bold".into())
}

pub fn font_definitions() -> FontDefinitions {
    let mut fd = FontDefinitions::default();
    fd.font_data.insert("inter".into(), Arc::new(FontData::from_static(INTER_REGULAR)));
    fd.font_data.insert("inter-semibold".into(), Arc::new(FontData::from_static(INTER_SEMIBOLD)));
    let fallbacks = ["Ubuntu-Light", "egui-icons", "NotoEmoji-Regular", "emoji-icon-font"];
    let list = |first: &[&str]| -> Vec<String> { first.iter().chain(fallbacks.iter()).map(|s| s.to_string()).collect() };
    fd.families.insert(FontFamily::Proportional, list(&["inter", "Hack"]));
    fd.families.insert(bold(), list(&["inter-semibold", "Hack"]));
    fd.families.insert(FontFamily::Monospace, list(&["Hack", "inter"]));
    fd
}

pub fn install_fonts(ctx: &egui::Context) {
    let id = egui::Id::unique("bionet_fonts_installed");
    let done: bool = ctx.data(|d| d.get_temp(id)).unwrap_or(false);
    if !done {
        ctx.set_fonts(font_definitions());
        ctx.data_mut(|d| d.insert_temp(id, true));
    }
}

pub fn title_style() -> TextStyle {
    TextStyle::Name("title".into())
}
pub fn overline_style() -> TextStyle {
    TextStyle::Name("overline".into())
}

/// Bold text (a real semibold face; `RichText::strong` only changes colour in egui).
pub fn b(text: impl Into<String>) -> RichText {
    RichText::new(text).family(bold())
}
pub fn overline(text: &str, t: &Tokens) -> RichText {
    RichText::new(text).text_style(overline_style()).extra_letter_spacing(0.6).color(t.text_muted)
}
/// The type scale of the redesign (Designer 02 §6): eyebrow 12, small 13, body 15, title 20, display 28.
pub const TYPE_EYEBROW: f32 = 12.0;
pub const TYPE_SMALL: f32 = 13.0;
pub const TYPE_BODY: f32 = 15.0;
pub const TYPE_TITLE: f32 = 20.0;
pub const TYPE_DISPLAY: f32 = 28.0;

/// The first of the three levels of a panel: 12 px capitals, muted ("STEP 3 OF 6").
pub fn eyebrow(text: &str, t: &Tokens) -> RichText {
    RichText::new(text.to_uppercase()).size(TYPE_EYEBROW).extra_letter_spacing(0.8).color(t.text_muted)
}
/// The second level: 20 px semibold ("Predict").
pub fn title(text: &str) -> RichText {
    b(text).size(TYPE_TITLE)
}
pub fn muted(text: impl Into<String>, t: &Tokens) -> RichText {
    RichText::new(text).size(13.0).color(t.text_muted)
}
pub fn mono(text: impl Into<String>) -> RichText {
    RichText::new(text).monospace()
}

// ---- apply ----
pub struct Applied {
    pub kind: ThemeKind,
    pub tokens: Tokens,
    pub bench: Bench,
}

fn tokens_id() -> egui::Id {
    egui::Id::unique("bionet_tokens")
}
fn bench_id() -> egui::Id {
    egui::Id::unique("bionet_bench")
}

pub fn reduce_motion(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp(egui::Id::unique("bionet_reduce_motion"))).unwrap_or(false)
}

/// Settings > Plot text size as a factor (1.0, 1.25, 1.5) for every text the plot painters draw; 1.0 when unset.
pub fn plot_text(ctx: &egui::Context) -> f32 {
    ctx.data(|d| d.get_temp(egui::Id::unique("bionet_plot_text"))).unwrap_or(1.0)
}

/// Set by `settings::apply_to_ctx`; clamped to [1.0, 1.5], NaN -> 1.0.
pub fn set_plot_text(ctx: &egui::Context, k: f32) {
    let k = if k.is_finite() { k.clamp(1.0, 1.5) } else { 1.0 };
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("bionet_plot_text"), k));
}

pub fn tokens(ctx: &egui::Context) -> Tokens {
    ctx.data(|d| d.get_temp(tokens_id())).unwrap_or(Tokens::DARK)
}
pub fn bench(ctx: &egui::Context) -> Bench {
    ctx.data(|d| d.get_temp(bench_id())).unwrap_or(Bench::DARK)
}

pub fn build_visuals(kind: ThemeKind, t: &Tokens) -> egui::Visuals {
    let hc = kind == ThemeKind::HighContrast;
    let mut v = if kind == ThemeKind::Light { egui::Visuals::light() } else { egui::Visuals::dark() };
    v.dark_mode = t.dark;
    v.override_text_color = None;
    v.weak_text_color = Some(t.text_muted);
    v.hyperlink_color = t.text_muted; // text links are quiet: underlined on hover, never the accent (D5)
    v.faint_bg_color = t.bg_raised;
    v.extreme_bg_color = t.bg_sunken;
    v.text_edit_bg_color = Some(t.bg_sunken);
    v.code_bg_color = t.bg_sunken;
    v.warn_fg_color = t.warning;
    v.error_fg_color = t.danger;
    v.window_corner_radius = CornerRadius::same(R_LG);
    v.window_shadow = window_shadow(t);
    v.window_fill = t.bg_raised;
    v.window_stroke = if hc { Stroke::new(1.5, t.line_strong) } else { Stroke::new(1.0, t.line) };
    v.menu_corner_radius = CornerRadius::same(R_MD);
    v.panel_fill = t.bg_base;
    v.popup_shadow = popup_shadow(t);
    // selected segments, chips and tabs are neutral: the accent is kept for the one next action (D5)
    v.selection.bg_fill = t.bg_active;
    v.selection.stroke = Stroke::new(1.0, t.text);
    v.text_cursor.stroke = Stroke::new(2.0, t.accent);
    v.button_frame = true;
    v.collapsing_header_frame = false;
    v.indent_has_left_vline = true;
    v.striped = false;
    v.slider_trailing_fill = true;
    v.handle_shape = egui::style::HandleShape::Circle;
    v.interact_cursor = Some(egui::CursorIcon::PointingHand);
    v.disabled_alpha = 0.5;
    let r = CornerRadius::same(R_MD);
    let (w_lo, w_hi) = if hc { (1.5, 2.0) } else { (1.0, 1.0) };
    let set = |w: &mut egui::style::WidgetVisuals, bg: Color32, weak: Color32, stroke: Stroke, fg: Stroke| {
        w.bg_fill = bg;
        w.weak_bg_fill = weak;
        w.bg_stroke = stroke;
        w.fg_stroke = fg;
        w.corner_radius = r;
        w.expansion = 0.0;
    };
    set(&mut v.widgets.noninteractive, t.bg_base, t.bg_raised, Stroke::new(w_lo, t.line), Stroke::new(1.0, t.text));
    set(&mut v.widgets.inactive, t.bg_sunken, t.bg_raised, Stroke::new(w_lo, t.input_border), Stroke::new(1.0, t.text));
    set(&mut v.widgets.hovered, t.bg_hover, t.bg_hover, Stroke::new(w_hi, t.accent), Stroke::new(1.5, t.text));
    set(&mut v.widgets.active, t.bg_active, t.bg_active, Stroke::new(w_hi, t.accent), Stroke::new(2.0, t.text));
    set(&mut v.widgets.open, t.bg_hover, t.bg_hover, Stroke::new(1.0, t.line_strong), Stroke::new(1.0, t.text));
    v
}

pub fn text_styles() -> std::collections::BTreeMap<TextStyle, FontId> {
    let mut m = std::collections::BTreeMap::new();
    m.insert(TextStyle::Small, FontId::new(12.0, FontFamily::Proportional));
    m.insert(TextStyle::Body, FontId::new(14.0, FontFamily::Proportional));
    m.insert(TextStyle::Button, FontId::new(14.0, FontFamily::Proportional));
    m.insert(TextStyle::Heading, FontId::new(18.0, bold()));
    m.insert(TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace));
    m.insert(title_style(), FontId::new(22.0, bold()));
    m.insert(overline_style(), FontId::new(11.0, bold()));
    m
}

pub fn apply(ctx: &egui::Context, choice: ThemeChoice, _text_scale: f32, reduce_motion: bool) -> Applied {
    install_fonts(ctx);
    let kind = resolve(choice, ctx.system_theme());
    let t = Tokens::of(kind);
    let bn = Bench::of(kind);
    let v = build_visuals(kind, &t);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(12.0, 5.0);
        s.spacing.window_margin = Margin::same(16);
        s.spacing.menu_margin = Margin::same(6);
        s.spacing.indent = 16.0;
        s.spacing.interact_size = egui::vec2(40.0, 28.0);
        s.spacing.slider_width = 160.0;
        s.spacing.slider_rail_height = 4.0;
        s.spacing.combo_width = 140.0;
        s.spacing.text_edit_width = 200.0;
        s.spacing.icon_width = 16.0;
        s.spacing.icon_width_inner = 9.0;
        s.spacing.icon_spacing = 6.0;
        s.spacing.tooltip_width = 320.0;
        s.spacing.menu_width = 220.0;
        s.spacing.scroll = egui::style::ScrollStyle::floating();
        s.spacing.scroll.bar_width = 8.0;
        s.interaction.tooltip_delay = 0.4;
        s.interaction.show_tooltips_only_when_still = true;
        s.animation_time = if reduce_motion { 0.0 } else { 0.15 };
        s.scroll_animation = if reduce_motion { egui::style::ScrollAnimation::none() } else { egui::style::ScrollAnimation::default() };
        s.drag_value_text_style = TextStyle::Monospace;
        s.text_styles = text_styles();
        s.visuals = v.clone();
    });
    ctx.set_theme(if t.dark { egui::Theme::Dark } else { egui::Theme::Light });
    ctx.set_visuals_of(egui::Theme::Dark, v.clone());
    ctx.set_visuals_of(egui::Theme::Light, v);
    ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(if t.dark { egui::SystemTheme::Dark } else { egui::SystemTheme::Light }));
    ctx.data_mut(|d| {
        d.insert_temp(tokens_id(), t);
        d.insert_temp(bench_id(), bn);
        d.insert_temp(egui::Id::unique("bionet_reduce_motion"), reduce_motion);
    });
    Applied { kind, tokens: t, bench: bn }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colors::*;
    use crate::contrast::*;

    type Row = (&'static str, [u32; 3]);
    const CHROME: &[Row] = &[
        ("bg_base", [0x16141F, 0xFBF8F3, 0x000000]),
        ("bg_raised", [0x1F1C2B, 0xFFFFFF, 0x0A0A0A]),
        ("bg_sunken", [0x100E17, 0xF3EEE6, 0x000000]),
        ("bg_hover", [0x2A2639, 0xEFE8DD, 0x1F1F1F]),
        ("bg_active", [0x353047, 0xE5DCCD, 0x333333]),
        ("line", [0x332F45, 0xE2D9CB, 0xC8C8C8]),
        ("line_strong", [0x48425E, 0xCDBFAA, 0xFFFFFF]),
        ("input_border", [0x6E6889, 0x8C8170, 0xFFFFFF]),
        ("text", [0xEEEAF5, 0x231F2E, 0xFFFFFF]),
        ("text_muted", [0xA9A3BC, 0x5C566B, 0xE0E0E0]),
        ("text_faint", [0x706A86, 0x9A93A6, 0xBDBDBD]),
        ("accent", [0xA08CFF, 0x5B47D6, 0xFFE600]),
        ("accent_hover", [0xB6A6FF, 0x4A37C2, 0xFFF066]),
        ("accent_soft", [0x2E2752, 0xECE8FF, 0x3D3700]),
        ("on_accent", [0x120B2A, 0xFFFFFF, 0x000000]),
        ("success", [0x34C79A, 0x007553, 0x5CF2C0]),
        ("warning", [0xF2A33A, 0x8F5400, 0xFFB000]),
        ("danger", [0xFF7F50, 0xB03F12, 0xFF8A50]),
        ("info", [0x56B4E9, 0x0067A3, 0x7AC8FF]),
        ("success_soft", [0x163A30, 0xDFF4EA, 0x003D2B]),
        ("warning_soft", [0x3D2C12, 0xFCEFD8, 0x3D2A00]),
        ("danger_soft", [0x41201A, 0xFCE5DA, 0x3D1A0A]),
        ("info_soft", [0x153149, 0xDEEFFA, 0x0A2A40]),
        ("kind_neuron", [0x56B4E9, 0x0068A8, 0x7AC8FF]),
        ("kind_input", [0xF2A33A, 0x9A5800, 0xFFB000]),
        ("kind_synapse", [0xE58AC0, 0xA83A7C, 0xFF8CD0]),
        ("kind_other", [0xA9A3BC, 0x5C566B, 0xE0E0E0]),
        ("kind_neuron_soft", [0x16314A, 0xDDEEFA, 0x0A2A40]),
        ("kind_input_soft", [0x3D2C12, 0xFCEFD8, 0x3D2A00]),
        ("kind_synapse_soft", [0x3B1F35, 0xF9E3F0, 0x3D0F2C]),
        ("kind_other_soft", [0x2A2639, 0xEFE8DD, 0x1F1F1F]),
        ("tab_lesson", [0xF2A33A, 0x9A5800, 0xFFB000]),
        ("tab_inspector", [0x56B4E9, 0x0068A8, 0x7AC8FF]),
        ("tab_docs", [0x3FC1A8, 0x006B5E, 0x5CF2C0]),
    ];
    const BENCH: &[(&str, [u32; 3])] = &[
        ("canvas_bg", [0x0E0D14, 0x000000, 0xFAF8F3]),
        ("grid_minor", [0x221F2D, 0x333333, 0xECE8DF]),
        ("grid_major", [0x2F2B3D, 0x555555, 0xDED8CC]),
        ("card_body", [0x18161F, 0x0A0A0A, 0xFFFFFF]),
        ("card_body_hover", [0x1F1C28, 0x141414, 0xF5F1EA]),
        ("card_border", [0x332F45, 0xFFFFFF, 0xD9D3C7]),
        ("card_title", [0xEEEAF5, 0xFFFFFF, 0x1D1A24]),
        ("card_sub", [0xA9A3BC, 0xE0E0E0, 0x5E586B]),
        ("plot_bg", [0x0E0D14, 0x000000, 0xFFFFFF]),
        ("plot_frame", [0x2A2638, 0xFFFFFF, 0xD9D3C7]),
        ("plot_grid", [0x1F1C29, 0x3A3A3A, 0xEEEAE2]),
        ("plot_band_alt", [0x13111A, 0x0D0D0D, 0xF7F4EE]),
        ("axis_text", [0x958FA8, 0xE0E0E0, 0x6B6578]),
        ("chip_bg", [0x1F1C2B, 0x141414, 0xF3EEE6]),
        ("crosshair", [0xFFFFFF, 0xFFFFFF, 0x1D1A24]),
        ("selection", [0xA08CFF, 0xFFE600, 0x5B47D6]),
        ("focus", [0xFF7A33, 0xFF7A33, 0xC2410C]),
        ("highlight", [0xE69F00, 0xFFB000, 0xA86400]),
        ("spike_flash", [0xFFFFFF, 0xFFFFFF, 0xFFB000]),
        ("link_exc", [0x009E73, 0x2BD9A8, 0x00785A]),
        ("link_inh", [0xCC79A7, 0xFF8CD0, 0xB4558F]),
        ("snap_invalid", [0xD55E00, 0xFF8A50, 0xB03F12]),
    ];

    fn toks() -> [Tokens; 3] {
        [Tokens::DARK, Tokens::LIGHT, Tokens::HIGH_CONTRAST]
    }

    #[test]
    fn tokens_exact() {
        for (name, hexes) in CHROME {
            for (k, t) in toks().iter().enumerate() {
                assert_eq!(t.get(name), hex(hexes[k]), "{} {name}", t.name);
            }
        }
        assert_eq!(CHROME.len(), Tokens::DARK.fields().len());
        for (name, hexes) in BENCH {
            for (k, b) in [Bench::DARK, Bench::HIGH_CONTRAST, Bench::LIGHT].iter().enumerate() {
                let got = b.fields().into_iter().find(|(n, _)| n == name).unwrap().1;
                assert_eq!(got, hex(hexes[k]), "bench {k} {name}");
            }
        }
        assert_eq!(BENCH.len(), Bench::DARK.fields().len());
        assert_eq!((Tokens::DARK.shadow_alpha, Tokens::DARK.popup_shadow_alpha), (120, 100));
        assert_eq!((Tokens::LIGHT.shadow_alpha, Tokens::LIGHT.popup_shadow_alpha), (40, 30));
    }

    fn check(fails: &mut Vec<String>, t: &Tokens, label: &str, fg: Color32, bg: Color32, min: f64) {
        let c = contrast_ratio(fg, bg);
        if c < min {
            fails.push(format!("{} {label}: {c:.2} < {min}", t.name));
        }
    }

    #[test]
    fn text_contrast() {
        let mut fails = Vec::new();
        for t in toks() {
            let bgs = ["bg_base", "bg_raised", "bg_sunken", "bg_hover"];
            for fg in ["text", "text_muted", "accent", "success", "warning", "danger", "info", "kind_neuron", "kind_input", "kind_synapse", "kind_other", "tab_lesson", "tab_inspector", "tab_docs"] {
                for bg in bgs {
                    check(&mut fails, &t, &format!("{fg}/{bg}"), t.get(fg), t.get(bg), 4.5);
                }
            }
            check(&mut fails, &t, "text/bg_active", t.text, t.bg_active, 4.5);
            check(&mut fails, &t, "on_accent/accent", t.on_accent, t.accent, 4.5);
            check(&mut fails, &t, "on_accent/accent_hover", t.on_accent, t.accent_hover, 4.5);
            check(&mut fails, &t, "accent/accent_soft", t.accent, t.accent_soft, 4.5);
            check(&mut fails, &t, "text/accent_soft", t.text, t.accent_soft, 4.5);
            for s in ["success", "warning", "danger", "info"] {
                let soft = t.get(&format!("{s}_soft"));
                check(&mut fails, &t, &format!("text/{s}_soft"), t.text, soft, 4.5);
                check(&mut fails, &t, &format!("{s}/{s}_soft"), t.get(s), soft, 4.5);
            }
            for k in ["neuron", "input", "synapse", "other"] {
                let soft = t.get(&format!("kind_{k}_soft"));
                check(&mut fails, &t, &format!("kind_{k}/soft"), t.get(&format!("kind_{k}")), soft, 4.5);
                check(&mut fails, &t, &format!("text/kind_{k}_soft"), t.text, soft, 4.5);
            }
            // Run / Pause labels
            let label = if t.name == "light" { Color32::WHITE } else { t.bg_base };
            check(&mut fails, &t, "run label", label, t.success, 4.5);
            check(&mut fails, &t, "pause label", label, t.warning, 4.5);
            // pass/fail marks: glyph in bg_base on success/danger
            check(&mut fails, &t, "status glyph on success", label, t.success, 4.5);
        }
        for b in [Bench::DARK, Bench::HIGH_CONTRAST, Bench::LIGHT] {
            for bg in [b.plot_bg, b.card_body, b.card_body_hover, b.chip_bg] {
                for (n, fg) in [("axis_text", b.axis_text), ("card_title", b.card_title), ("card_sub", b.card_sub)] {
                    let c = contrast_ratio(fg, bg);
                    if c < 4.5 {
                        fails.push(format!("bench {n}: {c:.2}"));
                    }
                }
            }
            for p in [SKY_BLUE, CYAN, BLUISH_GREEN, REDDISH_PURPLE, VERMILLION, ORANGE, YELLOW].map(|p| b.ink(p)) {
                let c = contrast_ratio(p, b.plot_bg);
                if c < if b.light { 3.0 } else { 4.5 } {
                    fails.push(format!("pop colour {p:?} on plot_bg: {c:.2}"));
                }
                if b.card_body != hex(0x0A0A0A) {
                    let tint = mix(b.card_body, p, 0.30);
                    let c = contrast_ratio(b.card_title, tint);
                    if c < 4.5 {
                        fails.push(format!("card title on tint of {p:?}: {c:.2}"));
                    }
                }
            }
        }
        assert!(fails.is_empty(), "contrast failures:\n{}", fails.join("\n"));
    }

    #[test]
    fn nontext_contrast() {
        let mut fails = Vec::new();
        for t in toks() {
            for bg in [t.bg_base, t.bg_raised, t.bg_sunken] {
                if contrast_ratio(t.input_border, bg) < 3.0 {
                    fails.push(format!("{} input_border", t.name));
                }
            }
            if contrast_ratio(t.accent, t.bg_base) < 3.0 {
                fails.push(format!("{} accent", t.name));
            }
        }
        for b in [Bench::DARK, Bench::HIGH_CONTRAST, Bench::LIGHT] {
            let pops = [SKY_BLUE, CYAN, BLUISH_GREEN, REDDISH_PURPLE, VERMILLION, ORANGE, YELLOW].map(|p| b.ink(p)).into_iter().chain([b.selection, b.focus, b.link_exc, b.link_inh, b.snap_invalid]);
            for p in pops {
                for bg in [b.canvas_bg, b.card_body] {
                    let c = contrast_ratio(p, bg);
                    if c < 3.0 {
                        fails.push(format!("{p:?} on {bg:?}: {c:.2}"));
                    }
                }
            }
        }
        assert!(fails.is_empty(), "{}", fails.join("\n"));
    }

    #[test]
    fn cvd_palette() {
        let pal = [SKY_BLUE, CYAN, REDDISH_PURPLE, VERMILLION, ORANGE, YELLOW];
        for v in ALL_VISIONS {
            for b in [Bench::DARK, Bench::LIGHT] {
                let m = min_pairwise_delta_e(&pal.map(|p| b.ink(p)), v);
                println!("population palette {v:?} light={}: min dE76 {m:.1}", b.light);
                assert!(m >= 15.0, "{v:?} light={} {m}", b.light);
            }
            for b in [Bench::DARK, Bench::HIGH_CONTRAST, Bench::LIGHT] {
                let d = delta_e76(b.link_exc, b.link_inh, v);
                println!("links {v:?}: {d:.1}");
                assert!(d >= 15.0, "links {v:?} {d}");
            }
        }
    }

    #[test]
    fn resolve_system() {
        assert_eq!(resolve(ThemeChoice::System, Some(egui::Theme::Light)), ThemeKind::Light);
        assert_eq!(resolve(ThemeChoice::System, None), ThemeKind::Dark);
        assert_eq!(resolve(ThemeChoice::System, Some(egui::Theme::Dark)), ThemeKind::Dark);
        assert_eq!(resolve(ThemeChoice::HighContrast, Some(egui::Theme::Light)), ThemeKind::HighContrast);
    }

    #[test]
    fn fonts_vendored() {
        assert!(INTER_REGULAR.len() > 300_000 && INTER_SEMIBOLD.len() > 300_000);
        assert!(include_str!("../assets/fonts/OFL-Inter.txt").contains("SIL Open Font License"));
    }
}

#[cfg(test)]
mod plot_text_tests {
    use super::*;

    #[test]
    fn plot_text_defaults_and_clamps() {
        let ctx = egui::Context::default();
        assert_eq!(plot_text(&ctx), 1.0);
        for (set, want) in [(1.25, 1.25), (9.0, 1.5), (0.5, 1.0), (f32::NAN, 1.0)] {
            set_plot_text(&ctx, set);
            assert_eq!(plot_text(&ctx), want, "set {set}");
        }
    }
}
