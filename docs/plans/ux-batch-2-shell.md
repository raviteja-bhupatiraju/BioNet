# UX batch 2: SHELL (first run, engine messages, menus, settings, window)

Plan for one executor (Sonnet) with no other context. Crate: `crates/bionet-app` (paths below are relative to
`crates/bionet-app/src/` unless they start with `docs/` or `crates/`). Sources: `docs/usability/review-A-first-run.md`
(all of A1-A18), `review-D-research-instruments.md` (D7, D12, D14 and the menu naming in D), `review-E-language.md`
(the rows whose file this batch owns). Every file:line below was opened and checked on 2026-11-15. Earlier batches
may have moved lines: **always find the place by the OLD text, never by the line number alone.**

## 0. Rules for the executor

1. **Edit only these files:** `splash.rs`, `hostclient.rs`, `engine.rs` (doc comments only), `filemenu.rs`, `menubar.rs`,
   `settings.rs`, `app.rs`, `workspace.rs`, `titlebar.rs` (tests only), `dock.rs` (add one function and one test; do
   not change existing functions or tests), `widgets.rs` (only `toast_kind` at about line 452 and its test
   `toast_kinds`), `game/ui/profile.rs` (only `ProfileAction::SkipWelcome` in `apply` plus a new test module),
   `game/ui/mod.rs` (only the Escape line in `frame`, about line 176), `game/mod.rs` (only the doc comment of
   `game_reset_profile`, about line 547), and the **shared** files `shot.rs` and `shortcuts.rs` (only the exact lines
   listed in section 1, by exact old/new text). Do **not** touch `polish_shots.rs` (no edit is needed).
2. Never change ids (component, lesson, step), serde names (`"lab"`, `"research"` stay), enum variant names
   (`Workspace::Lab`, `Workspace::Research`, `DockTab::Run`, `LearnPage::BookMap`), engine names compared in code
   (`"bionet-ref"`, `"bionet-julia"`, `"mock"`), pinned numbers or grading values.
3. Strings that code reads (review E rule 5): the fallback marker changes in **this** batch (code and test together,
   see C1/C5); `"You changed a setting"` stays readable by `toast_kind` (it also accepts the new `"You changed a
   parameter"`); the pinned prefixes `"Julia was not found on this computer"`, `"The Julia engine stopped ("`,
   `"engine-julia folder"`, `"did not start within a minute"` and `"as you asked"` stay inside the new texts.
   `research/status.rs` `"Backend"` is batch 3's and is not touched.
4. Rust builds and tests run only on dn1 (section 3). Never start the GUI. Never run `cargo clean`.
5. Engine names, used everywhere in this batch: **"full engine"** (first explanatory mention "the full engine
   (Julia)") and **"built-in engine"**; pill labels `Full engine` / `Built-in engine`. Workspace names shown to the
   student: **Learn | Sandbox | Analyze** (serde and enum names unchanged). Built-in lessons in the Learn menu:
   **Quick tours**.

---

## 1. Table of every change

Risk: L = text only, M = small logic, H = behaviour with wider reach. "Test" names the test that covers it (section 2).

### 1.1 Engine messages (hostclient.rs, splash.rs, engine.rs, widgets.rs)

| id | closes | file:line | OLD | NEW (full, final) | risk | test |
|---|---|---|---|---|---|---|
| C1 | A1, E-B16 | hostclient.rs:7-8 | `/// Generic fallback text (the engine pill's tooltip before a reason is known, `--engine ref` starts).` / `pub const FALLBACK_TEXT: &str = "Using the built-in practice engine. Some components are unavailable.";` | `/// Generic fallback reason (the engine window's Details before a reason is known, `--engine ref` starts).` / `pub const FALLBACK_TEXT: &str = "BioNet is using its built-in engine. It runs the leaky integrate-and-fire neuron, random spike inputs and the standard synapses; the greyed-out components need the full engine (Julia).";` | M | hostclient tests, T-H1 |
| C2 | A1, E-B17 | hostclient.rs:10-11 | `"The full engine's files (the engine-julia folder) were not found next to BioNet. Using the built-in practice engine; some components are unavailable."` | `"The full engine's files (the engine-julia folder) were not found next to BioNet, so BioNet is using its built-in engine. Reinstall BioNet with the standard installer to get the full engine."` | L (pin `engine-julia folder` kept) | `fallback_message_names_the_real_reason` |
| C3 | A1, E-B18 | hostclient.rs:13 | `"The full engine did not start within a minute. Using the built-in practice engine; some components are unavailable."` | `"The full engine did not start within a minute, so BioNet is using its built-in engine. Restart BioNet to try the full engine again."` | L (pin kept) | `hung_engine_times_out_to_the_practice_engine` |
| C4 | A1 | hostclient.rs:14-15 | `/// The student pressed "Use the practice engine now".` / `"Using the built-in practice engine, as you asked. Some components are unavailable."` | `/// The student pressed "Use the built-in engine now".` / `"BioNet is using its built-in engine, as you asked. Restart BioNet to use the full engine again."` | L (pin `as you asked` kept) | `no_timeout_before_the_limit_and_switch_on_request` |
| C5 | A1 (logic) | hostclient.rs:17-20 | `/// True for every fallback message (the toast shows them as warnings).` / `text.contains("Using the built-in practice engine")` | `/// True for every fallback message and notice: they all contain "BioNet is using its built-in engine".` / `text.contains("BioNet is using its built-in engine")` | M: code + test change together (`fallback_message_names_the_real_reason` loops `is_fallback_text` over every text; it keeps passing because every new text contains the marker) | hostclient tests |
| C6 | A1, E-B19 | hostclient.rs:25 | `format!("Julia was not found on this computer ({message}). Using the built-in practice engine; some components are unavailable.")` | `format!("Julia was not found on this computer ({message}), so BioNet is using its built-in engine. Install BioNet with the standard installer, which includes Julia, or see Help > Student guide.")` | L (prefix pin kept) | idem |
| C7 | A1, E-B19 | hostclient.rs:27 | `format!("The Julia engine stopped ({message}). Using the built-in practice engine; some components are unavailable.")` | `format!("The Julia engine stopped ({message}), so BioNet is using its built-in engine. Restart BioNet to try the full engine again.")` | L (prefix pin `The Julia engine stopped (engine exited with code 1)` kept) | idem |
| C8 | A1 | hostclient.rs, insert after `stopped_text` (after line 29) | (none) | see code block C8 below | M | T-H1 |
| C9 | A11 | hostclient.rs:162-165 | `/// Seconds after start from which the app offers "Use the practice engine now" while the engine is still starting.` … `pub const USE_PRACTICE_NOW: &str = "Use the practice engine now";` | `/// Seconds after start from which the app offers "Use the built-in engine now" while the engine is still starting.` (const line unchanged) … `pub const USE_PRACTICE_NOW: &str = "Use the built-in engine now";` (keep the constant's NAME: `polish_shots.rs:447,453` and `titlebar.rs:653` use it) | L | `hung_engine_offers_the_practice_engine` (unchanged, uses the const) |
| C10 | wording | engine.rs:18,22 | `/// True while this client can switch to the practice engine on request (FallbackClient before it switched).` / `/// Switch to the practice engine now (the "Use the practice engine now" button; no-op for other clients).` | `/// True while this client can switch to the built-in engine on request (FallbackClient before it switched).` / `/// Switch to the built-in engine now (the "Use the built-in engine now" button; no-op for other clients).` | none | – |
| C11 | A1, A11, E-B12, E-B13, D12 | splash.rs:93-216 | `splash_ui` returning `bool`, `practice_tip`, `engine_pill`, `engine_pill_sized` | replaced by code block C11 (new constants, `SplashOut`, `EngineKind`, `engine_kind`, `engine_display_name`, `status_words`, `fallback_details`, clickable pill, `engine_info_window`) | H | T-S1..T-S3, T-H1, T-A2, T-A3 |
| C12 | A1 | widgets.rs:452-463 (`toast_kind`) | see code | see code block C12 (fallback texts become Info; engine-error sentence is Error; both "You changed a setting" and "You changed a parameter" are Warning) | M | `toast_kinds` (edited) |

**C8 code** (insert in hostclient.rs right after the closing `}` of `stopped_text`):
```rust
/// The toast that stays until the student closes it when the built-in engine takes over (A1). The raw reason
/// (`FALLBACK_TEXT`, `TIMEOUT_TEXT`, ... ) goes to the engine window's Details, not to the toast.
pub const FALLBACK_NOTICE: &str = "The full engine (Julia) is not running, so BioNet is using its built-in engine. Simple neurons work; some components are greyed out until the full engine runs.";
/// The same after "Use the built-in engine now".
pub const ASKED_NOTICE: &str = "BioNet is using its built-in engine, as you asked. Simple neurons work; some components are greyed out until you restart BioNet with the full engine.";

/// The notice for a fallback reason.
pub fn fallback_notice(reason: &str) -> &'static str {
    if reason.contains("as you asked") {
        ASKED_NOTICE
    } else {
        FALLBACK_NOTICE
    }
}
```
Also edit the two `eprintln!` lines at hostclient.rs:230 and :243: leave them as they are (developer log, not shown).

Add to the hostclient test module (after `fallback_message_names_the_real_reason`):
```rust
    #[test]
    fn notices_are_fallback_texts() {
        for m in [FALLBACK_NOTICE, ASKED_NOTICE, FALLBACK_TEXT] {
            assert!(is_fallback_text(m), "{m}");
            assert!(!m.contains("practice"), "one name for the built-in engine: {m}");
        }
        assert_eq!(fallback_notice(ASKED_TEXT), ASKED_NOTICE);
        assert_eq!(fallback_notice(TIMEOUT_TEXT), FALLBACK_NOTICE);
        assert_eq!(fallback_notice(&stopped_text("engine exited with code 1")), FALLBACK_NOTICE);
    }
```

**C11 code.** In splash.rs:

(a) Add after `pub const SPLASH_FADE_S: f64 = 0.25;` (line 14):
```rust
/// Splash hint under the spinner (A11, E-B13).
pub const SPLASH_HINT: &str = "The first start can take up to a minute while the full engine loads.";
pub const SPLASH_CONTINUE: &str = "Continue without waiting";
/// Caption under "Use the built-in engine now" (splash and engine window).
pub const SPLASH_BUILTIN_CAPTION: &str = "Starts right away. Simple neurons only; restart BioNet to use the full engine.";

/// What the splash's buttons asked for this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplashOut {
    None,
    Continue,
    UseBuiltIn,
}
```

(b) Replace the signature line 93-94
`/// Draws the splash over the whole screen. Returns true when "Continue without waiting" was pressed.`
`pub fn splash_ui(ctx: &egui::Context, s: &mut SplashState, now_s: f64, look: Look) -> bool {`
with
```rust
/// Draws the splash over the whole screen. `offer_builtin`: the engine is still starting after
/// `hostclient::FALLBACK_OFFER_S` and can fall back, so "Use the built-in engine now" is shown too (A11).
pub fn splash_ui(ctx: &egui::Context, s: &mut SplashState, now_s: f64, look: Look, offer_builtin: bool) -> SplashOut {
```
and line 101 `let mut cont = false;` with `let mut out = SplashOut::None;`.

(c) Replace lines 146-155 (from `if el >= SPLASH_HINT_S {` to the closing `}` of the Continue block) with:
```rust
        if el >= SPLASH_HINT_S {
            p.text(pos2(c.x, sy + 26.0), Align2::CENTER_CENTER, SPLASH_HINT, FontId::proportional(13.0), b.card_sub);
        }
        let show_continue = el >= SPLASH_CONTINUE_S && s.dismissed_at.is_none();
        let show_builtin = offer_builtin && s.dismissed_at.is_none();
        let button = |ui: &mut Ui, center: Pos2, label: &str| -> bool {
            let r = Rect::from_center_size(center, vec2(220.0, 30.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::centered_and_justified(egui::Direction::LeftToRight)));
            widgets::button(&mut child, widgets::Kind::Secondary, None, label, true).clicked()
        };
        match (show_continue, show_builtin) {
            (true, true) => {
                if button(ui, pos2(c.x - 116.0, sy + 64.0), SPLASH_CONTINUE) {
                    out = SplashOut::Continue;
                }
                if button(ui, pos2(c.x + 116.0, sy + 64.0), crate::hostclient::USE_PRACTICE_NOW) {
                    out = SplashOut::UseBuiltIn;
                }
            }
            (true, false) => {
                if button(ui, pos2(c.x, sy + 64.0), SPLASH_CONTINUE) {
                    out = SplashOut::Continue;
                }
            }
            (false, true) => {
                if button(ui, pos2(c.x, sy + 64.0), crate::hostclient::USE_PRACTICE_NOW) {
                    out = SplashOut::UseBuiltIn;
                }
            }
            (false, false) => {}
        }
        if show_builtin {
            p.text(pos2(c.x, sy + 96.0), Align2::CENTER_CENTER, SPLASH_BUILTIN_CAPTION, FontId::proportional(12.0), b.card_sub);
        }
```
and line 161 `cont` with `out`.

(d) Replace everything from line 164 (`/// Engine status pill (menu row).`) to the end of `engine_pill_sized` (line 216, before `#[cfg(test)]`) with:
```rust
pub const FULL_NAME: &str = "Full engine";
pub const BUILTIN_NAME: &str = "Built-in engine";
pub const MOCK_NAME: &str = "Mock engine";
pub const PILL_TIP_STARTING: &str = "The full engine is starting. The first start can take up to a minute. Click for details.";
pub const PILL_TIP_BUILTIN: &str = "BioNet is using its built-in engine: simple neurons only. Click for details.";
pub const PILL_TIP_FULL: &str = "Full engine (Julia): every component can run. Click for details.";
pub const PILL_TIP_MOCK: &str = "Test engine with made-up neurons. Lessons need a real engine. Click for details.";
pub const PILL_TIP_STOPPED: &str = "The engine stopped. Click for details.";
pub const ENGINE_INFO_TITLE: &str = "Engine";
pub const BUILTIN_WHY_MISSING: &str = "BioNet is running on its built-in engine because the full engine (Julia) is not running on this computer.";
pub const BUILTIN_WHY_ASKED: &str = "BioNet is running on its built-in engine because you chose it while the full engine was starting.";
pub const BUILTIN_WHAT: &str = "Leaky integrate-and-fire neurons, random spike inputs and the standard synapses work exactly as in the full engine. The other components are greyed out, and many course lessons open in reading mode, because they need the full engine.";
pub const BUILTIN_HOW_INSTALL: &str = "To get the full engine, install BioNet with the standard installer, which includes Julia, then restart BioNet. Help > Student guide explains the details.";
pub const BUILTIN_HOW_ASKED: &str = "Restart BioNet to use the full engine again.";
pub const FULL_INFO_HEAD: &str = "Full engine (Julia)";
pub const FULL_INFO_TEXT: &str = "BioNet's complete simulator is running. Every component and every lesson experiment can run.";
pub const STARTING_INFO_HEAD: &str = "The engine is starting";
pub const STARTING_INFO_TEXT: &str = "The full engine (Julia) is loading. The first start can take up to a minute. You can already build a network; Run turns on when the engine is ready.";
pub const STOPPED_INFO_HEAD: &str = "The engine stopped";
pub const STOPPED_INFO_TEXT: &str = "Restart BioNet to try again. If it keeps happening, Help > Student guide lists common fixes.";
pub const MOCK_INFO_TEXT: &str = "A test engine with made-up neurons. Lessons need a real engine: start BioNet without --engine mock.";
pub const NO_ENGINE_TEXT: &str = "No engine is connected.";

/// What runs the simulation, as the student sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineKind {
    Starting,
    Building,
    Full,
    BuiltIn,
    Mock,
    Stopped,
    NoEngine,
}

/// The kind of a ready engine from its `Ready` name.
fn named_kind(engine_name: Option<&str>) -> EngineKind {
    match engine_name.map(str::to_lowercase).as_deref() {
        Some("bionet-ref") => EngineKind::BuiltIn,
        Some("mock") => EngineKind::Mock,
        _ => EngineKind::Full,
    }
}

pub fn engine_kind(status: &EngineStatus, engine_name: Option<&str>) -> EngineKind {
    match status {
        EngineStatus::Handshaking => EngineKind::Starting,
        EngineStatus::Building { .. } => EngineKind::Building,
        EngineStatus::Failed(_) => EngineKind::Stopped,
        EngineStatus::Disconnected => EngineKind::NoEngine,
        EngineStatus::Ready | EngineStatus::Built { .. } => named_kind(engine_name),
    }
}

/// The one name of an engine everywhere in the shell (pill, Simulation > Engine, engine window).
pub fn engine_display_name(engine_name: Option<&str>) -> &'static str {
    match engine_name.map(str::to_lowercase).as_deref() {
        None => "Engine",
        Some("bionet-ref") => BUILTIN_NAME,
        Some("mock") => MOCK_NAME,
        Some(_) => FULL_NAME,
    }
}

/// The engine state in plain words (Simulation > Engine row).
pub fn status_words(status: &EngineStatus) -> String {
    match status {
        EngineStatus::Handshaking => "starting".into(),
        EngineStatus::Ready => "ready".into(),
        EngineStatus::Building { .. } => "preparing the network".into(),
        EngineStatus::Built { neurons, synapses } => format!("ready ({neurons} neurons, {synapses} synapses built)"),
        EngineStatus::Failed(_) => "stopped".into(),
        EngineStatus::Disconnected => "not connected".into(),
    }
}

/// The raw reason the built-in engine took over (the engine window's Details).
pub fn fallback_details(reason: Option<&str>) -> String {
    reason.unwrap_or(crate::hostclient::FALLBACK_TEXT).to_string()
}

/// Engine status pill (menu row). Returns true when it was clicked (opens the engine window).
pub fn engine_pill(ui: &mut Ui, status: &EngineStatus, engine_name: Option<&str>, now_s: f64, look: Look) -> bool {
    engine_pill_sized(ui, status, engine_name, now_s, look, false)
}

/// `compact`: icon only (the text moves into the tooltip); used by the custom title bar on narrow windows.
pub fn engine_pill_sized(ui: &mut Ui, status: &EngineStatus, engine_name: Option<&str>, now_s: f64, look: Look, compact: bool) -> bool {
    let t = theme::tokens(ui.ctx());
    let spin = if look.reduce_motion { Icon::Hourglass } else { Icon::Spinner };
    let (icon, text, fg, bg, tip): (Icon, &str, Color32, Color32, &str) = match engine_kind(status, engine_name) {
        EngineKind::Starting => (spin, "Starting engine\u{2026}", t.info, t.info_soft, PILL_TIP_STARTING),
        EngineKind::Building => (spin, "Building\u{2026}", t.info, t.info_soft, "Preparing your network for the engine."),
        EngineKind::BuiltIn => (Icon::Dot, BUILTIN_NAME, t.info, t.info_soft, PILL_TIP_BUILTIN),
        EngineKind::Mock => (Icon::Dot, MOCK_NAME, t.text_muted, t.bg_sunken, PILL_TIP_MOCK),
        EngineKind::Full => (Icon::Dot, FULL_NAME, t.success, t.success_soft, PILL_TIP_FULL),
        EngineKind::Stopped => (Icon::Error, "Engine stopped", t.danger, t.danger_soft, PILL_TIP_STOPPED),
        EngineKind::NoEngine => (Icon::Ring, "No engine", t.text_muted, t.bg_sunken, NO_ENGINE_TEXT),
    };
    let font = FontId::new(12.0, theme::bold());
    let tw = ui.painter().layout_no_wrap(text.to_string(), font.clone(), fg).size().x;
    let w = if compact { 30.0 } else { 18.0 + tw + 14.0 + 4.0 };
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 22.0), egui::Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    p.rect_filled(rect, 11.0, bg);
    let c = pos2(rect.min.x + 9.0 + 6.0, rect.center().y);
    if icon == Icon::Spinner {
        icons::paint_spinner(p, c, 12.0, fg, now_s);
    } else if icon == Icon::Error {
        icons::paint2(p, c, 12.0, icon, fg, bg);
    } else {
        icons::paint(p, c, 12.0, icon, fg);
    }
    if compact {
        return resp.on_hover_text(format!("{text}. {tip}")).clicked();
    }
    p.text(pos2(rect.min.x + 9.0 + 12.0 + 5.0, rect.center().y), Align2::LEFT_CENTER, text, font, fg);
    resp.on_hover_text(tip).clicked()
}

/// Inputs of the engine window (opened by the pill, Simulation > Engine > About the engines, and the notice's Details).
pub struct EngineInfoCtx<'a> {
    pub status: &'a EngineStatus,
    pub engine_name: Option<&'a str>,
    pub engine_version: Option<&'a str>,
    pub fallback_reason: Option<&'a str>,
    /// "Use the built-in engine now" is possible (still starting and the client can fall back).
    pub can_fall_back: bool,
    pub backend: crate::settings::Backend,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineInfoOut {
    None,
    UseBuiltIn,
}

fn info_details(ui: &mut Ui, text: &str) {
    egui::CollapsingHeader::new("Details").id_salt("engine_info_details").default_open(false).show(ui, |ui| {
        ui.add(egui::Label::new(text).selectable(true).wrap());
    });
}

/// The engine window: which engine runs, what that means for the student, and what to do (A1).
pub fn engine_info_window(ctx: &egui::Context, open: &mut bool, cx: &EngineInfoCtx) -> EngineInfoOut {
    let t = theme::tokens(ctx);
    let mut out = EngineInfoOut::None;
    let kind = match engine_kind(cx.status, cx.engine_name) {
        EngineKind::Building => named_kind(cx.engine_name),
        k => k,
    };
    egui::Window::new(theme::b(ENGINE_INFO_TITLE).size(18.0)).open(open).collapsible(false).resizable(false).default_width(420.0).show(ctx, |ui| {
        ui.set_max_width(420.0);
        let para = |ui: &mut Ui, s: &str| {
            ui.add(egui::Label::new(s).wrap());
        };
        match kind {
            EngineKind::BuiltIn => {
                ui.label(theme::b(BUILTIN_NAME).size(15.0));
                let asked = cx.fallback_reason.is_some_and(|r| r.contains("as you asked"));
                para(ui, if asked { BUILTIN_WHY_ASKED } else { BUILTIN_WHY_MISSING });
                para(ui, BUILTIN_WHAT);
                para(ui, if asked { BUILTIN_HOW_ASKED } else { BUILTIN_HOW_INSTALL });
                info_details(ui, &fallback_details(cx.fallback_reason));
            }
            EngineKind::Full => {
                ui.label(theme::b(FULL_INFO_HEAD).size(15.0));
                para(ui, FULL_INFO_TEXT);
                if let Some(v) = cx.engine_version {
                    ui.label(theme::muted(format!("Version {v}"), &t).size(12.0));
                }
                para(ui, &format!("Compute device: {}. You can change it in Settings > Advanced; it applies the next time BioNet starts.", cx.backend.label()));
            }
            EngineKind::Starting | EngineKind::Building => {
                ui.label(theme::b(STARTING_INFO_HEAD).size(15.0));
                para(ui, STARTING_INFO_TEXT);
                if cx.can_fall_back {
                    if widgets::button(ui, widgets::Kind::Secondary, None, crate::hostclient::USE_PRACTICE_NOW, true).clicked() {
                        out = EngineInfoOut::UseBuiltIn;
                    }
                    ui.label(theme::muted(SPLASH_BUILTIN_CAPTION, &t).size(12.0));
                }
            }
            EngineKind::Stopped => {
                ui.label(theme::b(STOPPED_INFO_HEAD).size(15.0));
                para(ui, STOPPED_INFO_TEXT);
                if let EngineStatus::Failed(m) = cx.status {
                    info_details(ui, m);
                }
            }
            EngineKind::Mock => {
                ui.label(theme::b(MOCK_NAME).size(15.0));
                para(ui, MOCK_INFO_TEXT);
            }
            EngineKind::NoEngine => para(ui, NO_ENGINE_TEXT),
        }
    });
    out
}
```
If `Icon::Hourglass`/`Icon::Spinner` comparisons fail to compile because `Icon` lacks `PartialEq`, they already compiled before (`icon == Icon::Spinner` at old line 203), so keep them.

(e) Add to splash.rs's existing `mod tests` (after `trace_in_bounds`):
```rust
    #[test]
    fn engine_names_are_one_pair() {
        assert_eq!(engine_display_name(Some("bionet-ref")), "Built-in engine");
        assert_eq!(engine_display_name(Some("bionet-julia")), "Full engine");
        assert_eq!(engine_display_name(Some("mock")), "Mock engine");
        assert_eq!(engine_display_name(None), "Engine");
        assert_eq!(engine_kind(&EngineStatus::Ready, Some("bionet-ref")), EngineKind::BuiltIn);
        assert_eq!(engine_kind(&EngineStatus::Built { neurons: 1, synapses: 0 }, Some("bionet-julia")), EngineKind::Full);
        assert_eq!(engine_kind(&EngineStatus::Handshaking, None), EngineKind::Starting);
        assert_eq!(status_words(&EngineStatus::Built { neurons: 10, synapses: 2 }), "ready (10 neurons, 2 synapses built)");
        for s in [PILL_TIP_STARTING, PILL_TIP_BUILTIN, PILL_TIP_FULL, BUILTIN_WHAT, SPLASH_HINT, SPLASH_BUILTIN_CAPTION] {
            assert!(!s.contains("practice"), "{s}");
        }
    }
```
and the new headless test module T-S2 (section 2).

**C12 code** (widgets.rs, replace the whole body of `toast_kind`):
```rust
pub fn toast_kind(text: &str) -> ToastKind {
    let coded = text.split_once(": ").is_some_and(|(code, _)| !code.is_empty() && code.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') && code.chars().next().is_some_and(|c| c.is_ascii_lowercase()));
    if text.starts_with("Could not") || text.starts_with("The run did not start") || text.starts_with("The recording failed") || text.starts_with("The engine reported a problem") || coded {
        ToastKind::Error
    } else if text.starts_with("You changed a setting") || text.starts_with("You changed a parameter") {
        // the engine notice is neutral information (A1); only a changed lesson setting warns
        ToastKind::Warning
    } else if text.starts_with("Saved") || text.starts_with("Fixed:") || text.starts_with("Undid:") || text.starts_with("Redid:") {
        ToastKind::Success
    } else {
        ToastKind::Info
    }
}
```
In `toast_kinds` (widgets.rs:486-488) replace the three `ToastKind::Warning` fallback asserts with `ToastKind::Info`, and append:
```rust
        assert_eq!(toast_kind(crate::hostclient::FALLBACK_NOTICE), ToastKind::Info);
        assert_eq!(toast_kind("The engine reported a problem: boom (code build_failed)."), ToastKind::Error);
        assert_eq!(toast_kind("You changed a setting. Run the experiment again to check."), ToastKind::Warning);
        assert_eq!(toast_kind("You changed a parameter. Run the experiment again to check."), ToastKind::Warning);
```

### 1.2 app.rs (toasts, engine window, splash, help, reset, startup, dock default)

| id | closes | file:line | OLD | NEW | risk | test |
|---|---|---|---|---|---|---|
| P1 | A1, A18 | app.rs:39 | `pub const TOAST_SECONDS: f64 = 5.0;` | code block P1 | M | T-A1 |
| P2 | A1, A18 | app.rs:83-84 (fields) | `/// (text, expiry in ctx time seconds)` / `pub toasts: VecDeque<(String, f64)>,` | keep both lines and add right after them: `/// Every toast text, newest last (Help > Recent messages; at most MESSAGE_LOG_CAP).` / `pub message_log: VecDeque<String>,` / `/// Help > Recent messages window.` / `pub show_messages: bool,` / `/// The engine window (pill click, Simulation > Engine > About the engines, the notice's Details).` / `pub show_engine_info: bool,` | L | – |
| P3 | – | app.rs:205 (in `new`) | `toasts: VecDeque::new(),` | `toasts: VecDeque::new(),` + `message_log: VecDeque::new(),` + `show_messages: false,` + `show_engine_info: false,` | L | – |
| P4 | A6 | app.rs:214 | `settings: Settings::default(),` | `// tests and headless runs start in Lab; only a real first start reads Settings::default() (Learn)` / `settings: Settings { workspace: crate::workspace::Workspace::Lab, ..Settings::default() },` | M | existing workspace/dock tests |
| P5 | A8 | app.rs:286-288 | `if app.workspace == crate::workspace::Workspace::Learn {` / `crate::tutorial::set_active(&mut app, true);` / `}` | `if app.workspace == crate::workspace::Workspace::Learn {` / `crate::tutorial::set_active(&mut app, true);` / `// set_active saw no workspace change, so it did not pick Learn's dock tab (A8)` / `app.workspace_defaults();` / `}` | M | T-W1 |
| P6 | A1, A18 | app.rs:294-296 (`fn toast`) | the 3-line `toast` fn | code block P6 | M | T-A1 |
| P7 | A1 | app.rs:389-392 | `// the fallback event already toasted the real reason; this covers a switch without one` / `if changed && engine == "bionet-ref" && self.fallback_reason.is_none() {` / `self.toast(crate::hostclient::FALLBACK_TEXT);` / `}` | `// the fallback event already showed the notice; this covers a switch without one` / same `if` line / `self.toast_sticky(crate::hostclient::FALLBACK_NOTICE);` / `}` | M | `fallback_reason_reaches_toast_and_pill` (edited) |
| P8 | A1 | app.rs:395-401 | `if matches!(&ev, Event::Error { code, message } if code == "engine_fallback") {` … `self.toast(message.clone());` / `self.fallback_reason = Some(message.clone());` … | same block, but the two inner lines become `self.fallback_reason = Some(message.clone());` / `self.toast_sticky(crate::hostclient::fallback_notice(message));` (the raw reason is no longer toasted) | M | idem |
| P9 | A18 | app.rs:414 | `self.toasts.push_back((format!("{code}: {message}"), self.now_s + TOAST_SECONDS));` | `self.toast(format!("The engine reported a problem: {message} (code {code})."));` | M | T-A1b |
| P10 | A18 | app.rs:507, :515 | `self.toasts.push_back((format!("Undid: {label}"), self.now_s + TOAST_SECONDS));` / same with `Redid` | `self.toast(format!("Undid: {label}"));` / `self.toast(format!("Redid: {label}"));` | L | existing undo tests |
| P11 | A10 | app.rs:1072-1078 | `// the user's dock width, clamped to this window (dock.rs; docs/plans/ui-dock-width.md)` / `let dock_id = crate::dock::panel_id(ui);` / `let dock_w = crate::dock::shown_width(crate::dock::preferred(self.settings.dock_width), screen_w);` / `let dock_room = ui.available_rect_before_wrap().width();` | `// the user's dock width, clamped to this window; without one, a default that leaves the canvas its share (A10)` / `let dock_id = crate::dock::panel_id(ui);` / `let dock_room = ui.available_rect_before_wrap().width();` / `let dock_w = match self.settings.dock_width {` / `    Some(w) => crate::dock::shown_width(w, screen_w),` / `    None => crate::dock::default_width(self.workspace, screen_w, dock_room),` / `};` (the following `if panels.side { prime(...) }` stays) | M | T-D1, all dock tests |
| P12 | A14, E-B29 | app.rs:1549-1553 (`help_ui` mouse rows) | `"wheel: zoom at cursor"`, `"right-drag / middle-drag / Alt+left-drag: pan"`, `"left-drag on background: box select (Shift/Ctrl adds)"`, `"drag from an out port: create projection"` | `"mouse wheel: zoom in or out at the pointer"`, `"right-drag, middle-drag or Alt+left-drag: move around"`, `"left-drag on empty canvas: select several groups (Shift or Ctrl adds to the selection)"`, `"drag from a group's right-hand dot to another group's left-hand dot: make a link"` | L | T-A2 |
| P13 | – | app.rs:885-890 (`disabled_tip`) | `EngineStatus::Failed(_) => "The engine stopped. See the message in the top bar.",` / `EngineStatus::Disconnected => "No engine.",` | `EngineStatus::Failed(_) => "The engine stopped. Click the engine label at the top right for details.",` / `EngineStatus::Disconnected => "No engine is connected.",` (Handshaking line unchanged) | L | – |
| P14 | A1, A18 | app.rs:1313-1374 (`toasts_ui`) | whole fn | code block P14 | M | T-A1, T-A3 |
| P15 | A11 | app.rs:1376-1391 (`splash_ui_frame`) | `if crate::splash::splash_ui(ctx, &mut s, now, look) {` / `s.dismiss(now);` / `}` | `let offer = self.offer_practice_engine();` / `match crate::splash::splash_ui(ctx, &mut s, now, look, offer) {` / `    crate::splash::SplashOut::Continue => s.dismiss(now),` / `    crate::splash::SplashOut::UseBuiltIn => {` / `        s.dismiss(now);` / `        self.apply_menu(MenuAction::UsePracticeEngine);` / `    }` / `    crate::splash::SplashOut::None => {}` / `}` | M | T-S2 |
| P16 | A2, D7 bug | app.rs:1459-1483 (settings block in `overlays`) | see code | code block P16 | H | T-ST1, T-ST2 |
| P17 | A1 | app.rs, after `self.file_windows_ui(ctx);` (line 1484) | (none) | code block P17 | M | T-A3 |
| P18 | test | app.rs:1613-1630 test `fallback_reason_reaches_toast_and_pill` | body | code block P18 | – | itself |

**P1 code** (replaces line 39):
```rust
pub const TOAST_SECONDS: f64 = 5.0;
/// Error toasts stay longer (A18); every toast can be clicked away.
pub const ERROR_TOAST_SECONDS: f64 = 12.0;
/// Expiry of a toast that stays until it is closed (the engine notice, A1).
pub const STICKY: f64 = f64::INFINITY;
/// Messages kept for Help > Recent messages.
pub const MESSAGE_LOG_CAP: usize = 30;
/// Buttons on a sticky toast.
pub const TOAST_DETAILS: &str = "Details";
pub const TOAST_CLOSE: &str = "Close";
/// Default dock width as a share of the window in Learn and Sandbox (Analyze keeps DOCK_DEFAULT_W for its five tab labels).
pub const DOCK_DEFAULT_FRACTION: f32 = 0.30;
/// While the dock has its default width, the canvas keeps at least this share of the window (A10).
pub const CANVAS_MIN_FRACTION: f32 = 0.40;
/// Left plus right inner margin of the central (canvas) panel.
pub const CANVAS_MARGIN_W: f32 = 16.0;

/// How long a toast with this text stays.
pub fn toast_seconds(text: &str) -> f64 {
    if crate::widgets::toast_kind(text) == crate::widgets::ToastKind::Error {
        ERROR_TOAST_SECONDS
    } else {
        TOAST_SECONDS
    }
}
```

**P6 code** (replaces `pub fn toast`):
```rust
    pub fn toast(&mut self, s: impl Into<String>) {
        let s = s.into();
        let exp = self.now_s + toast_seconds(&s);
        self.log_message(&s);
        self.toasts.push_back((s, exp));
    }

    /// A toast that stays until the student closes it; the same text is never shown twice at once.
    pub fn toast_sticky(&mut self, s: impl Into<String>) {
        let s = s.into();
        if self.toasts.iter().any(|(t, e)| *t == s && e.is_infinite()) {
            return;
        }
        self.log_message(&s);
        self.toasts.push_back((s, STICKY));
    }

    fn log_message(&mut self, s: &str) {
        self.message_log.push_back(s.to_string());
        while self.message_log.len() > MESSAGE_LOG_CAP {
            self.message_log.pop_front();
        }
    }
```

**P14 code** (replaces the whole `fn toasts_ui`):
```rust
    fn toasts_ui(&mut self, ctx: &egui::Context) {
        use crate::anim::{toast_phase, TOAST_IN_S, TOAST_OUT_S};
        use crate::icons::Icon;
        use crate::widgets::{self, Kind, Status, ToastKind};
        let rm = self.settings.reduce_motion;
        let now = self.now_s;
        let t = crate::theme::tokens(ctx);
        if self.toasts.is_empty() {
            return;
        }
        for (text, exp) in &self.toasts {
            if exp.is_infinite() {
                continue; // sticky: drawn still, needs no repaint
            }
            let created = *exp - toast_seconds(text);
            if rm {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64((*exp - now).max(0.0)));
                continue;
            }
            if now < created + TOAST_IN_S {
                self.anim_until.extend(created + TOAST_IN_S);
            }
            if now >= *exp - TOAST_OUT_S {
                self.anim_until.extend(*exp);
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64((*exp - TOAST_OUT_S - now).max(0.0)));
            }
        }
        let mut close: Vec<usize> = Vec::new();
        let mut details = false;
        egui::Area::new(egui::Id::unique("toasts"))
            .order(egui::Order::Foreground)
            .pivot(egui::Align2::LEFT_BOTTOM)
            .fixed_pos(self.canvas_rect.left_bottom() + egui::vec2(16.0, -16.0))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                for (k, (text, exp)) in self.toasts.iter().enumerate() {
                    let sticky = exp.is_infinite();
                    let (dx, op) = if sticky { (0.0, 1.0) } else { toast_phase(now, *exp, toast_seconds(text), rm) };
                    let kind = widgets::toast_kind(text);
                    let (st, col) = match kind {
                        ToastKind::Info => (Status::Info, t.info),
                        ToastKind::Success => (Status::Pass, t.success),
                        ToastKind::Warning => (Status::Warning, t.warning),
                        ToastKind::Error => (Status::Error, t.danger),
                    };
                    ui.horizontal(|ui| {
                        ui.add_space(16.0 + dx);
                        ui.scope(|ui| {
                            ui.set_opacity(op);
                            let out = widgets::overlay_frame(&t).show(ui, |ui| {
                                ui.set_min_width(240.0);
                                ui.set_max_width(380.0);
                                ui.horizontal_top(|ui| {
                                    ui.add_space(4.0);
                                    widgets::status_mark(ui, st, now, rm);
                                    ui.add(egui::Label::new(text.as_str()).wrap());
                                });
                                if sticky {
                                    ui.horizontal(|ui| {
                                        ui.add_space(28.0);
                                        if crate::hostclient::is_fallback_text(text) && widgets::button_small(ui, Kind::Secondary, None, TOAST_DETAILS, true).clicked() {
                                            details = true;
                                            close.push(k);
                                        }
                                        if widgets::button_small(ui, Kind::Ghost, None, TOAST_CLOSE, true).clicked() {
                                            close.push(k);
                                        }
                                    });
                                }
                            });
                            let r = out.response.rect;
                            let stripe = egui::Rect::from_min_max(r.min + egui::vec2(1.0, 1.0), egui::pos2(r.min.x + 4.0, r.max.y - 1.0));
                            ui.painter().rect_filled(stripe, egui::CornerRadius { nw: crate::theme::R_LG - 1, sw: crate::theme::R_LG - 1, ne: 0, se: 0 }, col);
                            // a timed toast goes away on a click (it has no buttons that the click could hide)
                            if !sticky && ui.interact(r, egui::Id::new(("toast", k)), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                close.push(k);
                            }
                        });
                    });
                }
            });
        for k in close {
            if let Some(entry) = self.toasts.get_mut(k) {
                entry.1 = now; // removed by the retain at the start of the next toast pass
            }
        }
        if details {
            self.show_engine_info = true;
        }
        let _ = Icon::Info;
    }
```
Note: `self.toasts.retain(|(_, exp)| *exp > self.now_s);` at app.rs:1287 stays as it is (it keeps sticky toasts, whose expiry is infinite).

**P16 code** (replaces app.rs:1459-1483, the `if self.show_settings { … }` block):
```rust
        if self.show_settings {
            let mut open = true;
            let mut confirm = self.settings_confirm_reset;
            let mut s = self.settings.clone();
            let ws_before = self.settings.workspace;
            let mut gf = self.game.core.profile.settings.game_features;
            let student_choice = self.game.core.teacher.game_features == crate::game::profile::GameFeatures::StudentChoice;
            let game_on = self.game.enabled();
            let out = crate::settings::settings_window(ctx, &mut open, &mut s, &mut confirm, student_choice.then_some(&mut gf), self.titlebar_forced, game_on);
            self.game_set_features(gf);
            self.settings_confirm_reset = confirm;
            self.show_settings = open;
            if out.changed {
                let ws = s.workspace;
                self.settings = s;
                crate::settings::apply_to_ctx(ctx, &self.settings);
                crate::storage::write_json(self.paths.settings().as_deref(), &self.settings);
                // only a change of the start workspace itself switches; another setting never throws the student
                // out of a workspace a lesson or a menu opened for this run (D7)
                if ws != ws_before {
                    self.set_workspace(ws);
                }
            }
            if out.reset_progress {
                self.reset_all_progress();
            }
        }
```
and add this method to `impl BioNetApp` right after `start_learning` (app.rs:1531):
```rust
    /// Settings > Reset all progress: the lessons finished (tours, game levels, course), the game profile's stars,
    /// XP, badges and streak. Kept: notes, profile name and avatar, network files (A2).
    pub fn reset_all_progress(&mut self) {
        self.game_reset_profile();
        self.progress = Progress::default();
        crate::storage::write_json(self.paths.progress().as_deref(), &self.progress);
        let st = &mut self.tutorial.store;
        st.lessons.clear();
        st.figures.clear();
        st.last = None;
        let p = self.tutorial.store_path.clone();
        self.tutorial.store.save(p.as_deref());
        self.toast("Progress reset. Your notes and saved networks are kept.");
    }
```

**P17 code** (insert right after `self.file_windows_ui(ctx);`):
```rust
        if self.show_engine_info {
            let mut open = true;
            let out = {
                let cx = crate::splash::EngineInfoCtx {
                    status: &self.status,
                    engine_name: self.engine_name.as_deref(),
                    engine_version: self.engine_version.as_deref(),
                    fallback_reason: self.fallback_reason.as_deref(),
                    can_fall_back: self.status == EngineStatus::Handshaking && self.engine.can_fall_back(),
                    backend: self.settings.backend,
                };
                crate::splash::engine_info_window(ctx, &mut open, &cx)
            };
            self.show_engine_info = open;
            if out == crate::splash::EngineInfoOut::UseBuiltIn {
                self.apply_menu(MenuAction::UsePracticeEngine);
            }
        }
```

**P18 code** (new body of `fallback_reason_reaches_toast_and_pill`; keep the doc comment, change "practice engine" in it to "built-in engine"):
```rust
        let (mut app, inbox, _sent) = make(false);
        app.flush();
        inbox.borrow_mut().push_back(Event::Ready { protocol: PROTOCOL_VERSION, engine: "bionet-julia".into(), engine_version: "1".into() });
        app.pump_engine();
        let reason = crate::hostclient::stopped_text("engine exited with code 1");
        inbox.borrow_mut().push_back(Event::Error { code: "engine_fallback".into(), message: reason.clone() });
        inbox.borrow_mut().push_back(Event::Ready { protocol: PROTOCOL_VERSION, engine: "bionet-ref".into(), engine_version: "1".into() });
        app.pump_engine();
        let want = crate::hostclient::FALLBACK_NOTICE.to_string();
        let notices: Vec<&String> = app.toasts.iter().map(|t| &t.0).filter(|t| crate::hostclient::is_fallback_text(t)).collect();
        assert_eq!(notices, vec![&want], "one friendly notice, no raw reason: {:?}", app.toasts);
        assert!(app.toasts.iter().all(|(t, e)| !crate::hostclient::is_fallback_text(t) || e.is_infinite()), "the notice stays until closed");
        assert_eq!(app.fallback_reason.as_deref(), Some(reason.as_str()));
        assert_eq!(crate::splash::fallback_details(app.fallback_reason.as_deref()), reason);
        assert!(!crate::splash::fallback_details(None).contains("Julia not found"));
```

### 1.3 dock.rs (A10)

| id | closes | file:line | OLD | NEW | risk | test |
|---|---|---|---|---|---|---|
| K1 | A10 | dock.rs:7 | `use crate::app::{dock_max_width, BioNetApp, DOCK_DEFAULT_W, DOCK_MIN_W};` | `use crate::app::{dock_max_width, BioNetApp, CANVAS_MARGIN_W, CANVAS_MIN_FRACTION, DOCK_DEFAULT_FRACTION, DOCK_DEFAULT_W, DOCK_MIN_W};` | L | – |
| K2 | A10 | dock.rs, insert after `shown_width` (after line 34) | (none) | code block K2 | M | T-D1 |

**K2 code:**
```rust
/// The width the dock shows at while the user has not dragged it (`Settings::dock_width` is None), in a window
/// `screen_w` wide where `room` points are left after the left panel. Learn and Sandbox: 30 % of the window, at most
/// `DOCK_DEFAULT_W`; Analyze: `DOCK_DEFAULT_W` (room for its five tab labels). Never so wide that the canvas gets
/// less than `CANVAS_MIN_FRACTION` of the window, and always within `shown_width`'s limits (A10). At 1600 points
/// this is exactly `DOCK_DEFAULT_W` in every workspace.
pub fn default_width(ws: crate::workspace::Workspace, screen_w: f32, room: f32) -> f32 {
    let base = if ws == crate::workspace::Workspace::Research { DOCK_DEFAULT_W } else { (screen_w * DOCK_DEFAULT_FRACTION).min(DOCK_DEFAULT_W) };
    let canvas_cap = room - screen_w * CANVAS_MIN_FRACTION - CANVAS_MARGIN_W;
    shown_width(base.min(canvas_cap), screen_w)
}
```
Do not change `preferred`, `shown_width`, `sanitize`, `prime`, `edge_event`, `dock_edge_event`, `reset_dock_width` or any existing test.

### 1.4 filemenu.rs (save prompt, demo, errors, menus, D7, switcher, recent messages)

| id | closes | file:line | OLD | NEW | risk | test |
|---|---|---|---|---|---|---|
| F1 | A9 | filemenu.rs, insert after the `PendingAction` enum (after line 31) | (none) | code block F1 | L | T-F2 |
| F2 | D14, new | filemenu.rs:46-135 `MenuAction` | variants `SetBackend(crate::settings::Backend)` (lines 111-112) and `ShowProblems` (lines 119-120) with their doc lines | delete both variants and their doc comments; add before `}` of the enum: `/// Simulation > Engine > About the engines, the engine pill and the notice's Details (A1).` / `EngineInfo,` / `/// Help > Recent messages (A18).` / `RecentMessages,`. Also edit doc comments: line 50 `/// Stop waiting for the full engine and switch to the built-in engine (P2-20).`; line 82 `/// File > Document properties (opens the Analyze workspace's Run tab for this run; D7).`; line 93 `/// View > Keep plots scrolled to now.`; line 99 `/// Simulation > Run the whole experiment (WP-C).`; line 107 `/// Simulation > Time steps per press of Step (WP-A).`; line 109 `/// Simulation > Seed and time step (Analyze's Run tab; D7).`; line 115 `/// Tools > Parameter sweep (Analyze's Sweep tab; D7).`; line 117 `/// Tools > Experiment log (Analyze's Log tab; D7).`; lines 121-127: `Tools > Advanced > …` instead of `Tools > …`; line 129 `/// Learn > Glossary / Notes / Textbook map / Profile (WP-A).`; line 131 `/// Help > Analyze workspace guide (docs/guide/research-guide.md).` | M | menubar tests |
| F3 | A9 | filemenu.rs:181-189 (`PendingAction::LoadDemo` arm of `perform`) | `self.load_demo();` / `self.tidy_now(false);` / `}` | `self.load_demo();` / `self.tidy_now(false);` / `// an untouched demo has nothing to save: the next New, Open or lesson asks nothing (A9)` / `self.doc.saved_rev = self.undo.rev;` / `}` (`load_demo()` itself stays dirty: `titlebar.rs:469`, `dirty_after_edit_clean_after_save` and `autosave_written_and_offered` rely on that) | M | T-F1, `request_prompts_when_dirty` (edited) |
| F4 | A18, E-F1, B19 | filemenu.rs:272 | `Err(e) => self.toast(format!("Could not open: {e}")),` (in `open_path`) | `Err(e) => self.toast(format!("Could not open \u{201c}{}\u{201d}: {e}. Check that it is a BioNet network (.bionet.json), or pick another file with File > Open.", file_name(path))),` | L | T-F3 |
| F5 | A18, E-F1 | filemenu.rs:281 and :292 (both in `open_example`) | `self.toast(format!("Could not open: {e}"));` / `Err(e) => self.toast(format!("Could not open: {e}")),` | `self.toast(format!("Could not open the example \u{201c}{}\u{201d}: {e}. Pick another example.", ex.meta.title));` / `Err(e) => self.toast(format!("Could not open the example \u{201c}{}\u{201d}: {e}. Pick another example.", ex.meta.title)),` | L | – |
| F6 | E-F2 | filemenu.rs:332 | `self.toast(format!("Could not save: {e}"));` | `self.toast(format!("Could not save: {e}. Try File > Save as with another name."));` | L | – |
| F7 | E-F4 | filemenu.rs:380 | `Err(e) => self.toast(format!("Could not restore: {e}")),` | `Err(e) => self.toast(format!("Could not restore the recovery copy: {e}. Open a saved network with File > Open.")),` | L | – |
| F8 | A16, D7, D14 | filemenu.rs:403-471 `apply_menu` | arms `MenuAction::DocumentProperties \| MenuAction::SeedAndDt => self.open_research_tab(crate::sidedock::DockTab::Run),` (443), `MenuAction::SetBackend(b) => self.set_backend(b),` (458), `MenuAction::ParameterSweep => self.open_research_tab(crate::sidedock::DockTab::Sweep),` (460), `MenuAction::ExperimentLog => self.open_research_tab(crate::sidedock::DockTab::Log),` (461), `MenuAction::ShowProblems => self.problems_open = true,` (462) | `MenuAction::DocumentProperties \| MenuAction::SeedAndDt => self.open_research_tab_from_menu(crate::sidedock::DockTab::Run),`; delete the `SetBackend` arm; `MenuAction::ParameterSweep => self.open_research_tab_from_menu(crate::sidedock::DockTab::Sweep),`; `MenuAction::ExperimentLog => self.open_research_tab_from_menu(crate::sidedock::DockTab::Log),`; delete the `ShowProblems` arm; add `MenuAction::EngineInfo => self.show_engine_info = true,` and `MenuAction::RecentMessages => self.show_messages = true,` | M | T-W3, menubar tests |
| F9 | D7 | filemenu.rs, add a method after `offer_practice_engine` (after line 561) | (none) | code block F9 | M | T-W3 |
| F10 | A1, A7, E-B20, G17 | filemenu.rs:514-538 (right side of `menu_bar`) | `let offer = self.offer_practice_engine();` / `crate::splash::engine_pill_sized(ui, &self.status, self.engine_name.as_deref(), self.fallback_reason.as_deref(), self.now_s, self.settings.look(), compact && offer);` / `let tip = "The full engine is taking long to start. The practice engine runs the simple neuron types right away.";` / `// the segments are painted left to right inside their rect, so they read Learn \| Lab \| Research here too` / `r.response.on_hover_text(Workspace::ALL.map(\|w\| w.tip()).join("\n"));` | code block F10 | M | T-A3, titlebar tests |
| F11 | A9 | filemenu.rs:683-703 (unsaved prompt) | `ui.label(crate::theme::b("Save your changes?").size(18.0));` / `ui.label(format!("\u{201c}{title}\u{201d} has changes that are not saved yet."));` … `let _ = a;` | `ui.add(egui::Label::new(crate::theme::b(format!("Save \u{201c}{title}\u{201d} before {}?", a.verb())).size(18.0)).wrap());` / `ui.add(egui::Label::new(SAVE_PROMPT_BODY).wrap());`; delete `let _ = a;` (buttons Save / Don't save / Cancel unchanged) | L | T-F2, shot `save_prompt` |
| F12 | A9 | filemenu.rs:712 (restore offer) | `ui.label("BioNet saved your last network automatically.");` | `ui.label("BioNet kept a recovery copy of the network you were working on.");` | L | – |
| F13 | E-G26 | filemenu.rs:740 | `.unwrap_or_else(\|\| "No crash log. Good news!".to_string());` | `.unwrap_or_else(\|\| "No crash log: BioNet has not crashed on this computer.".to_string());` | L | – |
| F14 | A18 | filemenu.rs, inside `file_windows_ui`, right before its final `}` (after the `guide_note` block, line 764) | (none) | code block F14 | L | T-F4 |
| F15 | test | filemenu.rs:820-831 `request_prompts_when_dirty` | `a.load_demo();` (line 824) | `a.request(PendingAction::LoadDemo);` / `let m = a.model.clone();` / `a.undo.record("Move", None, &m); // the student edits the demo` (rest unchanged) | – | itself |

**F1 code:**
```rust
impl PendingAction {
    /// What the unsaved-changes prompt says the action is: "Save “Untitled” before {verb}?" (A9).
    pub fn verb(&self) -> &'static str {
        match self {
            PendingAction::New => "starting a new network",
            PendingAction::Open(_) => "opening another network",
            PendingAction::OpenExample(_) => "opening the example",
            PendingAction::LoadDemo => "loading the demo network",
            PendingAction::StartLesson(_) => "starting the lesson",
            PendingAction::Quit => "closing BioNet",
        }
    }
}

/// Body of the unsaved-changes prompt.
pub const SAVE_PROMPT_BODY: &str = "It has changes that are not saved yet. If you choose Don't save, those changes are lost.";
```

**F9 code:**
```rust
    /// File > Document properties, Simulation > Seed and time step, Tools > Parameter sweep / Experiment log: open
    /// the Analyze workspace's tab for this run only. Settings' start workspace is not changed (D7).
    pub fn open_research_tab_from_menu(&mut self, tab: crate::sidedock::DockTab) {
        use crate::workspace::Workspace;
        let from = self.workspace;
        if from != Workspace::Research {
            self.enter_workspace(Workspace::Research);
            self.toast(format!(
                "Opened the {} workspace, where this tab lives. Press Ctrl+{} to go back to {}.",
                Workspace::Research.label(),
                from.shortcut_digit(),
                from.label()
            ));
        }
        self.dock_tab = tab;
    }
```

**F10 code** (replaces from `// narrow custom bar with the practice-engine offer…` through `r.response.on_hover_text(…);`):
```rust
                // narrow custom bar with the built-in engine offer: the pill shrinks to its icon so the menus keep their room
                let offer = self.offer_practice_engine();
                if crate::splash::engine_pill_sized(ui, &self.status, self.engine_name.as_deref(), self.now_s, self.settings.look(), compact && offer) {
                    out.push(MenuAction::EngineInfo);
                }
                if offer {
                    let tip = "The full engine is taking a long time to start. The built-in engine starts right away with the simple components.";
                    let clicked = if compact {
                        widgets::icon_button(ui, Icon::FastForward, &format!("{}. {tip}", crate::hostclient::USE_PRACTICE_NOW), true, false).clicked()
                    } else {
                        widgets::button_small(ui, Kind::Secondary, None, crate::hostclient::USE_PRACTICE_NOW, true).on_hover_text(tip).clicked()
                    };
                    if clicked {
                        out.push(MenuAction::UsePracticeEngine);
                    }
                }
                ui.separator();
                // the segments are painted left to right inside their rect, so they read Learn | Sandbox | Analyze here too
                let mut w = self.workspace;
                let r = ui.scope(|ui| widgets::segmented(ui, &mut w, &Workspace::ALL.map(|w| (w, w.label()))));
                if r.inner {
                    out.push(MenuAction::SetWorkspace(w));
                }
                // the tip of the hovered segment only (A7); the segments all have the same width
                let rect = r.response.rect;
                let n = Workspace::ALL.len();
                let hovered = ctx.pointer_hover_pos().filter(|p| rect.contains(*p)).map(|p| {
                    let seg_w = ((rect.width() - 4.0) / n as f32).max(1.0);
                    (((p.x - rect.min.x - 2.0) / seg_w).floor().max(0.0) as usize).min(n - 1)
                });
                if let Some(k) = hovered {
                    r.response.on_hover_text(Workspace::ALL[k].tip());
                }
                out
```
(`ctx` is the `let ctx = ui.ctx().clone();` at filemenu.rs:483; the closure already sits inside `menu_bar`, so it can use it. If the borrow checker refuses `ctx` inside the closure, write `ui.ctx().pointer_hover_pos()` instead.)

**F14 code:**
```rust
        if self.show_messages {
            let mut open = true;
            let mut clear = false;
            egui::Window::new(crate::theme::b("Recent messages").size(18.0)).open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
                ui.set_max_width(420.0);
                if self.message_log.is_empty() {
                    ui.weak("No messages yet.");
                }
                egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                    for m in self.message_log.iter().rev() {
                        ui.add(egui::Label::new(m.as_str()).selectable(true).wrap());
                        ui.separator();
                    }
                });
                if !self.message_log.is_empty() && widgets::button_small(ui, Kind::Secondary, None, "Clear", true).clicked() {
                    clear = true;
                }
            });
            if clear {
                self.message_log.clear();
            }
            self.show_messages = open;
        }
```

### 1.5 menubar.rs (menu table, disabled reasons, engine row)

| id | closes | file:line | OLD | NEW | risk | test |
|---|---|---|---|---|---|---|
| M1 | D14 | menubar.rs:6 | `use crate::settings::Backend;` | delete the line | L | compile |
| M2 | A16, D14 | menubar.rs, after `const QUIT_LABEL…` (line 69) | (none) | `/// Tools submenu for component authors (A16, D14): VS Code, generated Julia code, reload, drawing speed.` / `pub const ADVANCED: &str = "Advanced (for component authors)";` | L | T-M1 |
| M3 | all menu text | menubar.rs:137-236 `MENU` | whole table | code block M3 | M | T-M1, `every_menu_action_listed_once`, `menu_shortcut_text_matches_table`, `open_file_menu_shows_shortcuts` |
| M4 | D14 | menubar.rs:252 (`checked`) | `A::SetBackend(b) => Some(app.settings.backend == *b),` | delete the line | L | compile |
| M5 | D12 | menubar.rs:266-291 (`LOCKED_TIP`, `GAME_TIP`, `action_row`) | `const LOCKED_TIP …` / `const GAME_TIP …` and the `let r = if enabled { … };` block in `action_row` | code block M5 | M | T-M2 |
| M6 | A5 | menubar.rs:315-329 (`Dynamic::StandaloneLabs`) | `ui.label(crate::theme::muted("Short labs outside the course.", &t).size(12.0));` / `(format!("Lab {}: {}{}", e.number, l.title, …), true)` / `Err(_) => (format!("Lab {}", e.number), false),` | `ui.label(crate::theme::muted("Short guided tours of BioNet itself, separate from the course.", &t).size(12.0));` / `(format!("Tour {}: {}{}", e.number, l.title, if done { " \u{2014} done" } else { "" }), true)` / `Err(_) => (format!("Tour {}", e.number), false),` | L | – |
| M7 | E-B11 | menubar.rs:339-343 (`Dynamic::EngineStatus`) | `let name = app.engine_name.as_deref().unwrap_or("engine");` … `format!("{name}{ver}: {}", app.status.label())` | `let name = crate::splash::engine_display_name(app.engine_name.as_deref());` / (ver line unchanged) / `ui.label(crate::theme::muted(format!("{name}{ver}: {}", crate::splash::status_words(&app.status)), &t).size(12.0));` | L | – |
| M8 | D12 | menubar.rs:348-374 (`rows`) | start of `fn rows` body: `let mut subs_done: Vec<&str> = Vec::new();` | insert before that line: `let notes = menu_notes(app, menu, sub);` / `if !notes.is_empty() {` / `    let t = crate::theme::tokens(ui.ctx());` / `    for why in &notes {` / `        ui.add(egui::Label::new(crate::theme::muted(*why, &t).size(12.0)).wrap());` / `    }` / `    ui.separator();` / `}` | M | T-M2 |
| M9 | D12 | menubar.rs:378-393 (`menus_ui`) | `ui.add_enabled_ui(enabled, \|ui\| {` / `ui.menu_button(m.label(), \|ui\| { … })` / `});` | `let r = ui.add_enabled_ui(enabled, \|ui\| { … same … });` followed by `if !enabled {` / `    r.response.on_disabled_hover_text(GAME_TIP);` / `}` | L | – |
| M10 | tests | menubar.rs:411-436 (`sample`, `all_actions`) | `sample`: remove `A::ShowProblems \|` from the big arm, add `A::EngineInfo \| A::RecentMessages \|` to it, delete the arm `A::SetBackend(_) => [Backend::Auto, Backend::Cpu, Backend::Gpu].map(A::SetBackend).to_vec(),`. `all_actions`: remove `A::SetBackend(Backend::Auto),` and `A::ShowProblems,`; add `A::EngineInfo, A::RecentMessages,` after `A::ResetDockWidth,` | as described | – | `every_menu_action_listed_once` |
| M11 | tests | menubar.rs:468-469 | `assert_eq!(of("Research").as_deref(), Some("Ctrl+3"));` / `assert_eq!(of("Run to end of protocol").as_deref(), Some("Ctrl+F5"));` | `assert_eq!(of("Analyze").as_deref(), Some("Ctrl+3"));` / `assert_eq!(of("Run the whole experiment").as_deref(), Some("Ctrl+F5"));` | – | itself |

**M3 code** (the new `MENU`; same macros, same enabled functions):
```rust
pub static MENU: &[MenuSpec] = &[
    // ---- File
    row!(File, "", "New", A::New, Some(C::New), not_in_lesson),
    row!(File, "", "Open\u{2026}", A::Open, Some(C::Open), not_in_lesson),
    dynamic!(File, "Open recent", RecentFiles, not_in_lesson),
    row!(File, "", "Open example\u{2026}", A::Examples, Some(C::OpenExample), not_in_lesson),
    sep!(File, ""),
    row!(File, "", "Save", A::Save, Some(C::Save), not_in_lesson),
    row!(File, "", "Save as\u{2026}", A::SaveAs, Some(C::SaveAs), not_in_lesson),
    sep!(File, ""),
    row!(File, "Export", "Spikes as CSV\u{2026}", A::Export(ExportKind::SpikesCsv), Some(C::ExportSpikes), always),
    row!(File, "Export", "Traces as CSV\u{2026}", A::Export(ExportKind::TracesCsv), None, always),
    row!(File, "Export", "Run result for the command-line tool (JSON)\u{2026}", A::Export(ExportKind::RunResult), None, always),
    row!(File, "Export", "Batch-run file for the command-line tool\u{2026}", A::Export(ExportKind::RunInput), None, always),
    row!(File, "Export", "Sweep file for the command-line tool\u{2026}", A::Export(ExportKind::SweepSpec), None, always),
    sep!(File, ""),
    row!(File, "", "Document properties", A::DocumentProperties, None, not_in_lesson),
    sep!(File, ""),
    row!(File, "", QUIT_LABEL, A::Quit, Some(C::Quit), always),
    // ---- Edit
    row!(Edit, "", "Undo", A::Undo, Some(C::Undo), can_undo),
    row!(Edit, "", "Redo", A::Redo, Some(C::Redo), can_redo),
    sep!(Edit, ""),
    row!(Edit, "", "Delete", A::DeleteSelection, Some(C::DeleteSelection), has_any_sel),
    row!(Edit, "", "Select all", A::SelectAll, Some(C::SelectAll), has_pops),
    sep!(Edit, ""),
    row!(Edit, "", "Flip selected groups", A::Flip, Some(C::Flip), has_sel),
    row!(Edit, "", "Tidy up network", A::Tidy, None, has_pops_unlocked),
    sep!(Edit, ""),
    row!(Edit, "", "Settings\u{2026}", A::Settings, Some(C::Settings), always),
    // ---- View
    row!(View, "Workspace", "Learn", A::SetWorkspace(Workspace::Learn), Some(C::WorkspaceLearn), always),
    row!(View, "Workspace", "Sandbox", A::SetWorkspace(Workspace::Lab), Some(C::WorkspaceLab), always),
    row!(View, "Workspace", "Analyze", A::SetWorkspace(Workspace::Research), Some(C::WorkspaceResearch), always),
    sep!(View, ""),
    row!(View, "", "Zoom in", A::ZoomIn, Some(C::ZoomIn), always),
    row!(View, "", "Zoom out", A::ZoomOut, Some(C::ZoomOut), always),
    row!(View, "", "Fit everything", A::Fit, Some(C::FitView), always),
    row!(View, "", "Reset view", A::ResetView, Some(C::ResetView), always),
    sep!(View, ""),
    row!(View, "Panels", "Components", A::TogglePanel(Panel::Components), None, always),
    row!(View, "Panels", "Side panel", A::TogglePanel(Panel::SidePanel), None, always),
    row!(View, "Panels", "Plots", A::TogglePanel(Panel::Plots), None, always),
    row!(View, "Panels", "Problems", A::TogglePanel(Panel::Problems), None, always),
    row!(View, "Panels", "Status bar", A::TogglePanel(Panel::StatusBar), None, always),
    sep!(View, "Panels"),
    row!(View, "Panels", "Reset side panel width", A::ResetDockWidth, None, always),
    row!(View, "", "Keep plots scrolled to now", A::ToggleFollow, None, always),
    // ---- Simulation
    row!(Simulation, "", "Run / Pause", A::ToggleRun, Some(C::ToggleRun), sim_ok),
    row!(Simulation, "", "Step", A::Step, Some(C::Step), sim_ok),
    row!(Simulation, "", "Run the whole experiment", A::RunToEnd, Some(C::RunToEnd), sim_unlocked),
    row!(Simulation, "", "Rewind to start", A::Rewind, Some(C::SeekStart), sim_ok),
    row!(Simulation, "", "Build / rebuild", A::Build, Some(C::Build), sim_ok),
    sep!(Simulation, ""),
    row!(Simulation, "Speed", "1/10\u{d7}", A::SetSpeed(SpeedPreset::Tenth), None, no_game_page),
    row!(Simulation, "Speed", "1\u{d7} (real time)", A::SetSpeed(SpeedPreset::One), None, no_game_page),
    row!(Simulation, "Speed", "10\u{d7}", A::SetSpeed(SpeedPreset::Ten), None, no_game_page),
    row!(Simulation, "Speed", "As fast as possible", A::SetSpeed(SpeedPreset::Max), None, no_game_page),
    row!(Simulation, "", "Time steps per press of Step\u{2026}", A::StepsPerStep, None, no_game_page),
    sep!(Simulation, ""),
    row!(Simulation, "", "Seed and time step", A::SeedAndDt, None, sim_unlocked),
    dynamic!(Simulation, "Engine", EngineStatus, always),
    row!(Simulation, "Engine", "Use the built-in engine now", A::UsePracticeEngine, None, can_fall_back),
    row!(Simulation, "Engine", "About the engines\u{2026}", A::EngineInfo, None, always),
    sep!(Simulation, "Engine"),
    note!(Simulation, "Engine", "Compute device (CPU or GPU): change it in Settings > Advanced"),
    // ---- Tools
    dynamic!(Tools, "Add instrument", Instruments, not_in_lesson),
    row!(Tools, "", "Parameter sweep", A::ParameterSweep, None, not_in_lesson),
    row!(Tools, "", "Experiment log", A::ExperimentLog, None, always),
    sep!(Tools, ""),
    row!(Tools, ADVANCED, "Edit component source in VS Code", A::EditComponentSource, None, always),
    row!(Tools, ADVANCED, "Show the Julia code BioNet makes for this component", A::ShowGeneratedJulia, None, always),
    row!(Tools, ADVANCED, "Open engine folder in VS Code", A::OpenEngineFolder, None, always),
    row!(Tools, ADVANCED, "Reload user components", A::ReloadComponents, Some(C::ReloadComponents), always),
    sep!(Tools, ADVANCED),
    row!(Tools, ADVANCED, "Show drawing speed (frame time)", A::TogglePerf, Some(C::TogglePerf), always),
    // ---- Learn
    row!(Learn, "", "Course", A::OpenLearnPage(LearnPage::Course), None, always),
    row!(Learn, "", "World map", A::Play, None, game_on),
    dynamic!(Learn, "Quick tours", StandaloneLabs, always),
    row!(Learn, "", "Glossary", A::OpenLearnPage(LearnPage::Glossary), None, always),
    row!(Learn, "", "Notes", A::OpenLearnPage(LearnPage::Notes), None, always),
    row!(Learn, "", "Textbook map", A::OpenLearnPage(LearnPage::BookMap), None, always),
    sep!(Learn, ""),
    row!(Learn, "", "Profile\u{2026}", A::OpenLearnPage(LearnPage::Profile), None, game_on),
    row!(Learn, "", "Teacher view (for instructors)\u{2026}", A::TeacherView, None, always),
    // ---- Help
    row!(Help, "", "Keyboard and mouse\u{2026}", A::Help, Some(C::Help), always),
    row!(Help, "", "Student guide", A::StudentGuide, None, always),
    row!(Help, "", "Teacher guide", A::TeacherGuide, None, always),
    row!(Help, "", "Analyze workspace guide", A::ResearchGuide, None, always),
    row!(Help, "", "Component docs", A::ComponentDocs, None, always),
    row!(Help, "", "Recent messages\u{2026}", A::RecentMessages, None, always),
    sep!(Help, ""),
    row!(Help, "", "Show the crash log", A::CrashLog, None, always),
    row!(Help, "", "About BioNet", A::About, None, always),
];
```
`sep!(Tools, ADVANCED)` needs `$sub:expr`, which the macro already takes. If a `static` refuses a `const` in a macro argument, inline the string `"Advanced (for component authors)"` in each row instead and keep the `ADVANCED` const for the test.

**M5 code** (replaces `const LOCKED_TIP…`, `const GAME_TIP…` and the whole `fn action_row`):
```rust
const LOCKED_TIP: &str = "Leave the lesson first.";
const GAME_TIP: &str = "Close the game page first.";
pub const ENGINE_STARTING_TIP: &str = "The engine is still starting. Run, Step and Build turn on when it is ready.";
pub const ENGINE_STOPPED_TIP: &str = "The engine stopped. Click the engine label at the top right for details.";
pub const NO_ENGINE_TIP: &str = "No engine is connected.";

/// Rows that are off while a lesson runs.
fn locked_in_lesson(a: &MenuAction) -> bool {
    matches!(a, A::New | A::Open | A::Examples | A::Save | A::SaveAs | A::DocumentProperties | A::Tidy | A::RunToEnd | A::SeedAndDt | A::ParameterSweep)
}

/// Rows that need an engine that takes commands.
fn needs_engine(a: &MenuAction) -> bool {
    matches!(a, A::ToggleRun | A::Step | A::RunToEnd | A::Rewind | A::Build | A::SeedAndDt)
}

fn engine_tip(s: &crate::engine::EngineStatus) -> &'static str {
    match s {
        crate::engine::EngineStatus::Handshaking => ENGINE_STARTING_TIP,
        crate::engine::EngineStatus::Failed(_) => ENGINE_STOPPED_TIP,
        _ => NO_ENGINE_TIP,
    }
}

/// Why a disabled row is off, when the reason is one the student can act on (D12). Shown as a muted line at the top
/// of the menu (`menu_notes`) and as the row's disabled hover text.
fn disabled_reason(app: &BioNetApp, spec: &MenuSpec) -> Option<&'static str> {
    if (spec.enabled_fn)(app) {
        return None;
    }
    let Item::Action(a) = &spec.item else { return None };
    if app.lesson.is_some() && locked_in_lesson(a) {
        return Some(LOCKED_TIP);
    }
    if needs_engine(a) && !app.status.can_command() {
        return Some(engine_tip(&app.status));
    }
    None
}

/// The distinct reasons of the disabled rows of `menu` at level `sub`, in table order.
fn menu_notes(app: &BioNetApp, menu: Menu, sub: &str) -> Vec<&'static str> {
    let mut v: Vec<&'static str> = Vec::new();
    for spec in MENU.iter().filter(|s| s.menu == menu && s.sub == sub) {
        if let Some(why) = disabled_reason(app, spec) {
            if !v.contains(&why) {
                v.push(why);
            }
        }
    }
    v
}

fn action_row(ui: &mut egui::Ui, app: &BioNetApp, spec: &MenuSpec, a: &MenuAction, out: &mut Vec<MenuAction>) {
    let enabled = (spec.enabled_fn)(app);
    let label = row_label(app, spec);
    // checked entries are drawn selected (highlighted), the unchecked ones of the same kind plain
    let mut b = egui::Button::new(label).selected(checked(app, a) == Some(true));
    if let Some(s) = shortcut_text(spec.cmd) {
        b = b.shortcut_text(s);
    }
    let r = ui.add_enabled(enabled, b);
    let r = match (enabled, disabled_reason(app, spec)) {
        (true, _) => r,
        (false, Some(why)) => r.on_disabled_hover_text(why),
        (false, None) if app.lesson.is_some() => r.on_disabled_hover_text(LOCKED_TIP),
        (false, None) if app.game_page_open() => r.on_disabled_hover_text(GAME_TIP),
        (false, None) => r,
    };
    if r.clicked() {
        out.push(a.clone());
        ui.close();
    }
}
```

### 1.6 settings.rs (A2, A6, A9, A13, E-B7)

| id | closes | file:line | OLD | NEW | risk | test |
|---|---|---|---|---|---|---|
| S1 | A6 | settings.rs:58 | `workspace: crate::workspace::Workspace::Lab,` | `// a first start opens on the course (A6); BioNetApp::new overrides this to Lab for tests and headless runs` / `workspace: crate::workspace::Workspace::Learn,` | H | T-W2, `old_settings_file_loads_new_fields_default` (edited) |
| S2 | E-B7 | settings.rs, in `impl Backend` (after `env_value`, line 47) | (none) | `/// Shown in Settings and the engine window.` / `pub fn label(self) -> &'static str {` / `    match self { Backend::Auto => "Automatic", Backend::Cpu => "CPU", Backend::Gpu => "GPU" }` / `}` | L | – |
| S3 | A2 | settings.rs, after `BENCH_NOTE` (line 97) | (none) | code block S3 | L | T-ST1 |
| S4 | A2, A9, A13, A7, E-B7 | settings.rs:110-193 `settings_window` | whole fn | code block S4 (signature gains `game_on: bool` as last parameter) | M | T-ST1, shot `settings` |
| S5 | test | settings.rs:224 | `assert_eq!(s.workspace, crate::workspace::Workspace::Lab);` | `assert_eq!(s.workspace, crate::workspace::Workspace::Learn, "a file from before workspaces opens on the course");` | – | itself |

**S3 code:**
```rust
/// Settings > PROGRESS confirmation with the game on, and with the game off (A2).
pub const RESET_CONFIRM_GAME: &str = "Reset all progress? BioNet forgets every lesson you finished, in the course and in the tours, and this profile's stars, XP, badges and streak. Your notes and the networks you saved as files are kept. This cannot be undone.";
pub const RESET_CONFIRM_PLAIN: &str = "Reset all progress? BioNet forgets every lesson you finished, in the course and in the tours. Your notes and the networks you saved as files are kept. This cannot be undone.";
pub const RESET_BUTTON: &str = "Reset all progress\u{2026}";
pub const RESET_YES: &str = "Yes, reset everything";
/// Title-bar checkbox and its notes (A13).
pub const TITLEBAR_CHECK: &str = "Use your computer's standard window frame instead of BioNet's own";
pub const TITLEBAR_NOTE: &str = "Try this if you can't drag or resize the window. Takes effect after BioNet restarts.";
pub const TITLEBAR_FORCED: &str = "Your computer's settings force the standard frame for now.";

pub fn reset_confirm_text(game_on: bool) -> &'static str {
    if game_on {
        RESET_CONFIRM_GAME
    } else {
        RESET_CONFIRM_PLAIN
    }
}
```

**S4 code** (replace the doc comment and the whole fn):
```rust
/// Settings window. `confirm_reset` is the inline "reset all progress" confirmation state. `game_features`:
/// the active profile's "Game features" switch (None = hidden, e.g. when the teacher decides).
/// `titlebar_forced`: `BIONET_SYSTEM_TITLEBAR` decides this run. `game_on`: the game layer is on (the reset text
/// names stars, XP, badges and streak only then).
pub fn settings_window(ctx: &egui::Context, open: &mut bool, s: &mut Settings, confirm_reset: &mut bool, game_features: Option<&mut bool>, titlebar_forced: bool, game_on: bool) -> SettingsOut {
    let mut out = SettingsOut::default();
    let t = theme::tokens(ctx);
    let note = |ui: &mut egui::Ui, text: &str, color: egui::Color32| {
        ui.add(egui::Label::new(egui::RichText::new(text).size(12.0).color(color)).wrap());
    };
    // below the two top bars, so the window never covers the menu (P2-22)
    egui::Window::new(theme::b("Settings").size(18.0))
        .fixed_size([420.0, 0.0])
        .resizable(false)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_TOP, [0.0, SETTINGS_TOP])
        .open(open)
        .show(ctx, |ui| {
        ui.label(theme::overline("APPEARANCE", &t));
        ui.label("Theme");
        out.changed |= widgets::segmented(
            ui,
            &mut s.theme,
            &[(ThemeChoice::Dark, "Dark"), (ThemeChoice::Light, "Light"), (ThemeChoice::System, "System"), (ThemeChoice::HighContrast, "High contrast")],
        );
        note(ui, "System follows your computer's light or dark setting.", t.text_muted);
        // ui-polish D3: the bench stays dark on purpose; say so where people choose Light (P2-22)
        note(ui, BENCH_NOTE, t.text_muted);
        ui.add_space(theme::SP_S);
        ui.horizontal(|ui| {
            ui.label("Text size");
            let mut pct = (s.text_scale * 100.0).round();
            if ui.add(egui::Slider::new(&mut pct, 80.0..=160.0).step_by(10.0).custom_formatter(|v, _| pct_label(v)).custom_parser(|t| t.trim().trim_end_matches('%').trim().parse().ok())).changed() {
                s.text_scale = pct / 100.0;
                out.changed = true;
            }
        });
        out.changed |= ui.checkbox(&mut s.reduce_motion, "Reduce motion (no spike flashes, no confetti, no sliding)").changed();
        ui.add_space(theme::SP_S);
        ui.label(theme::overline("SAVING", &t));
        out.changed |= ui.checkbox(&mut s.autosave, "Keep a recovery copy of my network every 10 seconds").changed();
        note(ui, "If BioNet closes unexpectedly, it offers this copy the next time it starts. Use File > Save to keep your work.", t.text_muted);
        ui.add_space(theme::SP_S);
        ui.label(theme::overline("WORKSPACE", &t));
        out.changed |= widgets::segmented(ui, &mut s.workspace, &crate::workspace::Workspace::ALL.map(|w| (w, w.label())));
        note(ui, "BioNet opens in this workspace. Learn: the course, step by step. Sandbox: build your own networks. Analyze: measurements, sweeps and data export. Switch any time at the top right (Ctrl+1, 2, 3).", t.text_muted);
        ui.add_space(theme::SP_S);
        ui.label(theme::overline("WINDOW", &t));
        out.changed |= ui.checkbox(&mut s.system_titlebar, TITLEBAR_CHECK).changed();
        note(ui, TITLEBAR_NOTE, t.text_muted);
        if titlebar_forced {
            note(ui, TITLEBAR_FORCED, t.warning);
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
            ui.add(egui::Label::new("Compute device for the full engine: CPU or graphics card (GPU). Applies the next time BioNet starts.").wrap());
            out.changed |= widgets::segmented(ui, &mut s.backend, &[Backend::Auto, Backend::Cpu, Backend::Gpu].map(|b| (b, b.label())));
            ui.horizontal(|ui| {
                ui.label("Code editor");
                out.changed |= ui.add(egui::TextEdit::singleline(&mut s.editor_command).desired_width(240.0)).changed();
            });
            note(ui, "Leave empty to use VS Code, or type the full path of the program that opens component files.", t.text_muted);
        });
    });
    if out.changed {
        *s = s.clone().sanitized();
    }
    out
}
```
(The section "ENGINE AND EDITOR" is gone; its two controls live in the closed Advanced section.)

### 1.7 workspace.rs (A7, A8, D7, D14, E-B8, E-G24)

| id | closes | file:line | OLD | NEW | risk | test |
|---|---|---|---|---|---|---|
| W1 | A7 | workspace.rs:1 | `//! Workspaces (Learn / Lab / Research), panel toggles, speed presets and the status bar shell. Owner: WP-A.` | `//! Workspaces (shown as Learn / Sandbox / Analyze; enum and serde names Learn / Lab / Research), panel toggles,` / `//! speed presets and the status bar shell. Owner: WP-A.` | none | – |
| W2 | A7 | workspace.rs:21-35 (`label`, `tip`) | `Workspace::Lab => "Lab",` / `Workspace::Research => "Research",` and the three tips | `Workspace::Lab => "Sandbox",` / `Workspace::Research => "Analyze",`; tips: `Workspace::Learn => "Learn: the course and lessons, step by step (Ctrl+1)",` / `Workspace::Lab => "Sandbox: build your own networks freely (Ctrl+2)",` / `Workspace::Research => "Analyze: measurements, sweeps, a log of your runs and data export (Ctrl+3)",` | M (pins in titlebar.rs, shot.rs, menubar.rs: see 1.9) | titlebar tests, shots |
| W3 | D7 | workspace.rs:36-42 (`fn index`) | `fn index(self) -> usize {` … | keep `index` and add after it: `/// The digit of its shortcut: Ctrl+1, Ctrl+2, Ctrl+3.` / `pub fn shortcut_digit(self) -> usize {` / `    self.index() + 1` / `}` | L | T-W3 |
| W4 | A8 | workspace.rs:177-190 (`workspace_defaults`) | `let tabs = dock_tabs(self.workspace, in_lesson);` / `if !tabs.contains(&self.dock_tab) {` | `let tabs = dock_tabs(self.workspace, in_lesson);` / `if self.workspace == Workspace::Learn && !in_lesson && tabs.contains(&DockTab::Reference) {` / `    // Learn is for reading and lessons: open on the reading, not on the canvas tips (A8)` / `    self.dock_tab = DockTab::Reference;` / `} else if !tabs.contains(&self.dock_tab) {` (rest unchanged) | M | T-W1 |
| W5 | D14, E-B8 | workspace.rs:259-267 (`set_backend`) and :314-320 (`backend_label`) | both functions | delete both (Simulation > Engine no longer sets the backend; Settings > Advanced does) | L | compile |
| W6 | E-G24 | workspace.rs:302-303 | `egui::Window::new(crate::theme::b("Steps per Step").size(18.0))` / `ui.label("How many time steps one press of Step runs.");` | `egui::Window::new(crate::theme::b("Time steps per press of Step").size(18.0))` / `ui.label("How many time steps one press of Step runs.");` (second line unchanged) | L | – |
| W7 | wording | workspace.rs:119, 254, 269, 295 doc comments | `Steps per Step`, `Book map` | `Time steps per press of Step`, `Textbook map` | none | – |

### 1.8 game profile flow (A3) and reset comment (A2)

| id | closes | file:line | OLD | NEW | risk | test |
|---|---|---|---|---|---|---|
| G1 | A3 | game/ui/mod.rs:176-178 | `if ctx.input(\|i\| i.key_pressed(egui::Key::Escape)) && !matches!(app.game.screen, GameScreen::Welcome(_)) {` / `acts.push(Action::Close);` / `}` | `if ctx.input(\|i\| i.key_pressed(egui::Key::Escape)) {` / `    // Esc on the welcome card means "not now" (A3); everywhere else it closes the page` / `    if matches!(app.game.screen, GameScreen::Welcome(_)) {` / `        acts.push(Action::Profile(profile::ProfileAction::SkipWelcome));` / `    } else {` / `        acts.push(Action::Close);` / `    }` / `}` | M | T-G1 |
| G2 | A3 | game/ui/profile.rs:285-292 (`SkipWelcome` arm of `apply`) | `ProfileAction::SkipWelcome => {` / `if let Some(store) = app.game.store.clone() {` … `app.game.screen = GameScreen::Closed;` / `}` | `ProfileAction::SkipWelcome => {` / `    // no profile yet: keep the progress under "Me"; from "New profile" nothing new is made` / `    if app.game.index.active.is_none() {` / `        if let Some(store) = app.game.store.clone() {` / `            let p = store.create(&mut app.game.index, "Me", Avatar::default(), "", today, crate::game::profile::now_ns());` / `            app.game.core.set_profile(p, false);` / `            app.game_sync_progress_path();` / `        }` / `    }` / `    // the same place as Start (A3): the world map` / `    app.game.screen = GameScreen::Map;` / `    app.game.map.opened_s = Some(app.now_s);` / `}` | M | T-G2 |
| G3 | A2 | game/mod.rs:547 | `/// Learn's "Reset lesson progress": also resets the active profile's game file.` | `/// Settings > Reset all progress (`BioNetApp::reset_all_progress`): also resets the active profile's game file.` | none | – |

### 1.9 Shared files and test pins in other owned files

| id | file | exact OLD | exact NEW |
|---|---|---|---|
| X1 | shortcuts.rs:55 | `(Modifiers::COMMAND, Key::Num2, WorkspaceLab, "Lab workspace"),` | `(Modifiers::COMMAND, Key::Num2, WorkspaceLab, "Sandbox workspace"),` |
| X2 | shortcuts.rs:56 | `(Modifiers::COMMAND, Key::Num3, WorkspaceResearch, "Research workspace"),` | `(Modifiers::COMMAND, Key::Num3, WorkspaceResearch, "Analyze workspace"),` |
| X3 | shortcuts.rs:57 | `(Modifiers::COMMAND, Key::F5, RunToEnd, "Run to end of protocol"),` | `(Modifiers::COMMAND, Key::F5, RunToEnd, "Run the whole experiment"),` |
| X4 | shortcuts.rs:76 | `(Modifiers::NONE, Key::F12, TogglePerf, "Toggle frame-time overlay"),` | `(Modifiers::NONE, Key::F12, TogglePerf, "Show drawing speed (frame time)"),` |
| X5 | shot.rs:19 and :22 | `pub const SHOTS: [&str; 29] = [` / `    "ws_lab_1180", "ws_research_1180", "titlebar_1180", "titlebar_system",` | `pub const SHOTS: [&str; 30] = [` / `    "ws_lab_1180", "ws_research_1180", "titlebar_1180", "titlebar_system", "engine_builtin",` (if batch 1 changed the length, add one to whatever it is now and append `"engine_builtin"` at the end of the list) |
| X6 | shot.rs `build_scene_themed`, insert a new arm right before `"lesson_picker" => h.app.dock_tab = crate::sidedock::DockTab::Lesson,` | (none) | `"engine_builtin" => {` / `    h.app.engine_name = Some("bionet-ref".into());` / `    h.app.fallback_reason = Some(crate::hostclient::TIMEOUT_TEXT.into());` / `    h.app.toast_sticky(crate::hostclient::FALLBACK_NOTICE);` / `    h.app.show_engine_info = true;` / `}` |
| X7 | shot.rs:380 | `"settings" => &["Settings", "Text size", "Reduce motion", "High contrast", "Theme", "Dark", "Light", "System", "Use the system title bar"],` | `"settings" => &["Settings", "Text size", "Reduce motion", "High contrast", "Theme", "Dark", "Light", "System", "standard window frame", "Reset all progress", "Advanced (compute device, code editor)"],` |
| X8 | shot.rs:381 | `"titlebar_1180" => &["File", "Help", "BioNet", "Research"],` | `"titlebar_1180" => &["File", "Help", "BioNet", "Analyze"],` |
| X9 | shot.rs:382 | `"titlebar_system" => &["File", "Help", "Research"],` | `"titlebar_system" => &["File", "Help", "Analyze"],` |
| X10 | shot.rs:384 | `"save_prompt" => &["Save your changes?", "Don't save"],` | `"save_prompt" => &["before starting a new network?", "Don't save", "If you choose Don't save"],` |
| X11 | shot.rs:386 | `"splash" => &["BioNet", "A simulator for learning how real neurons work.", "Starting the simulation engine", "The first start can take up to a minute", "Did you know?"],` | `"splash" => &["BioNet", "A simulator for learning how real neurons work.", "Starting the simulation engine", "The first start can take up to a minute", "while the full engine loads", "Did you know?"],` |
| X12 | shot.rs:391 | `"toasts" => &["Saved demo.bionet.json", "Could not open", "practice engine"],` | `"toasts" => &["Saved demo.bionet.json", "Could not open", "built-in engine"],` |
| X13 | shot.rs, new line after the `"toasts"` line | (none) | `"engine_builtin" => &["Built-in engine", "work exactly as in the full engine", "is using its built-in engine", "Details", "Close"],` |
| X14 | shot.rs:751 (test `file_menu_is_first`) | `for ws in ["Learn", "Lab", "Research"] {` | `for ws in ["Learn", "Sandbox", "Analyze"] {` |
| X15 | titlebar.rs:471 | `assert!(proj.1.max.x < x("Research").min.x, "{names:?}");` | `assert!(proj.1.max.x < x("Analyze").min.x, "{names:?}");` |
| X16 | titlebar.rs:617 | `assert!(r[k - 2].0 == "Research" \|\| r[k - 1].0 == "Research", "{r:?}");` | `assert!(r[k - 2].0 == "Analyze" \|\| r[k - 1].0 == "Analyze", "{r:?}");` |

Not changed, still valid (checked): `shot.rs:372` (`empty`), `:387` (`engine_starting` "Starting engine"), `:394` (`ws_learn`), `polish_shots.rs:347` (`"Learn"` twice), `polish_shots.rs:447,453` and `titlebar.rs:653` (use `USE_PRACTICE_NOW`), `workspace.rs:364-389` (enums, tab names), `game/shots.rs:286` (`"Skip"`: batch 4 renames it, this batch does not touch `game/copy.rs`).

---

## 2. New and updated tests

Every new test below is complete; paste it as written. Tests that use `Headless` go into a module gated
`#[cfg(all(test, feature = "mock"))]` unless the target module already has that gate.

**T-A1 (app.rs, existing `mod tests`)** toast durations, log, engine error sentence:
```rust
    #[test]
    fn error_toasts_stay_longer_and_every_toast_is_logged() {
        let (mut app, _i, _s) = make(true);
        app.now_s = 10.0;
        app.toast("Could not open \u{201c}x\u{201d}: gone.");
        app.toast("Saved x.bionet.json");
        assert_eq!(app.toasts[0].1, 10.0 + ERROR_TOAST_SECONDS);
        assert_eq!(app.toasts[1].1, 10.0 + TOAST_SECONDS);
        assert_eq!(app.message_log.len(), 2);
        for k in 0..40 {
            app.toast(format!("m{k}"));
        }
        assert_eq!(app.message_log.len(), MESSAGE_LOG_CAP);
        assert_eq!(app.message_log.back().map(String::as_str), Some("m39"));
        app.toast_sticky(crate::hostclient::FALLBACK_NOTICE);
        app.toast_sticky(crate::hostclient::FALLBACK_NOTICE);
        assert_eq!(app.toasts.iter().filter(|(t, e)| t == crate::hostclient::FALLBACK_NOTICE && e.is_infinite()).count(), 1);
    }

    #[test]
    fn engine_errors_start_with_a_sentence() {
        let (mut app, inbox, _s) = make(true);
        inbox.borrow_mut().push_back(ready());
        app.pump_engine();
        inbox.borrow_mut().push_back(Event::Error { code: "unknown_pop".into(), message: "no group p9".into() });
        app.pump_engine();
        let t = &app.toasts.back().expect("toast").0;
        assert_eq!(t, "The engine reported a problem: no group p9 (code unknown_pop).");
        assert_eq!(crate::widgets::toast_kind(t), crate::widgets::ToastKind::Error);
    }
```
(`unknown_pop` leaves the status unchanged, see `engine.rs` `status_build_error`.)

**T-A2, T-A3 (app.rs, new module at the end of the file):**
```rust
#[cfg(all(test, feature = "mock"))]
mod headless_tests {
    use crate::headless::Headless;
    use crate::shot::{collect_texts, visible_texts};

    #[test]
    fn help_window_uses_the_canvas_words() {
        let mut h = Headless::new();
        h.frames(3);
        h.app.show_help = true;
        h.frames(3);
        let texts = collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t.contains("make a link")), "{texts:?}");
        for bad in ["projection", "out port", "box select"] {
            assert!(!texts.iter().any(|t| t.contains(bad)), "{bad:?} in the help window: {texts:?}");
        }
    }

    #[test]
    fn engine_notice_stays_until_closed_and_details_open_the_engine_window() {
        let mut h = Headless::new();
        h.frames(3);
        h.app.engine_name = Some("bionet-ref".into());
        h.app.fallback_reason = Some(crate::hostclient::TIMEOUT_TEXT.into());
        h.app.toast_sticky(crate::hostclient::FALLBACK_NOTICE);
        h.time += 60.0;
        h.frames(3);
        assert!(h.app.toasts.iter().any(|(t, _)| t == crate::hostclient::FALLBACK_NOTICE), "still there after a minute");
        let half = h.screen.height() / 2.0;
        let (_, r) = visible_texts(&h.last_shapes, h.screen).into_iter().find(|(t, r)| t == crate::app::TOAST_DETAILS && r.min.y > half).expect("Details on the notice");
        h.click(r.center());
        h.frames(3);
        assert!(h.app.show_engine_info);
        assert!(!h.app.toasts.iter().any(|(t, _)| t == crate::hostclient::FALLBACK_NOTICE), "Details also closes the notice");
        let texts = collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t.contains("work exactly as in the full engine")), "{texts:?}");
    }

    #[test]
    fn close_removes_the_notice() {
        let mut h = Headless::new();
        h.frames(3);
        h.app.toast_sticky(crate::hostclient::FALLBACK_NOTICE);
        h.frames(3);
        let half = h.screen.height() / 2.0;
        let (_, r) = visible_texts(&h.last_shapes, h.screen).into_iter().find(|(t, r)| t == crate::app::TOAST_CLOSE && r.min.y > half && r.max.x < h.screen.width() / 2.0).expect("Close on the notice");
        h.click(r.center());
        h.frames(3);
        assert!(!h.app.toasts.iter().any(|(t, _)| t == crate::hostclient::FALLBACK_NOTICE));
        assert!(!h.app.show_engine_info);
    }

    #[test]
    fn clicking_the_engine_pill_opens_the_engine_window() {
        let mut h = Headless::new();
        h.frames(3);
        h.app.engine_name = Some("bionet-ref".into());
        h.frames(2);
        let (_, r) = visible_texts(&h.last_shapes, h.screen).into_iter().find(|(t, r)| t == crate::splash::BUILTIN_NAME && r.max.y < crate::theme::TOPBAR_MENU_H).expect("pill");
        h.click(r.center());
        h.frames(2);
        assert!(h.app.show_engine_info);
        assert!(collect_texts(&h.last_shapes).iter().any(|t| t == crate::splash::BUILTIN_WHY_MISSING));
    }
}
```

**T-S2 (splash.rs, new module at the end):**
```rust
#[cfg(all(test, feature = "mock"))]
mod headless_tests {
    use super::*;

    #[test]
    fn splash_offers_the_built_in_engine_after_a_wait() {
        let clock = crate::mock::ManualClock::new();
        let c2 = clock.clone();
        let make_ref: Box<dyn FnOnce() -> Box<dyn crate::engine::EngineClient>> = Box::new(move || Box::new(crate::refclient::RefClient::new(Box::new(c2))));
        let fb = crate::hostclient::FallbackClient::new(Some(Box::new(crate::headless::SilentEngine)), make_ref);
        let mut h = crate::headless::Headless::with_engine(Box::new(fb), clock);
        h.app.splash = Some(SplashState::new(0));
        h.frames(2);
        assert!(!crate::shot::collect_texts(&h.last_shapes).iter().any(|t| t == crate::hostclient::USE_PRACTICE_NOW), "not before 8 s");
        h.time += 9.0;
        h.frames(3);
        let texts = crate::shot::collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t == SPLASH_BUILTIN_CAPTION), "{texts:?}");
        assert!(texts.iter().any(|t| t == SPLASH_HINT), "{texts:?}");
        let (_, r) = crate::shot::visible_texts(&h.last_shapes, h.screen)
            .into_iter()
            .find(|(t, r)| t == crate::hostclient::USE_PRACTICE_NOW && r.min.y > crate::theme::TOPBAR_MENU_H + crate::theme::TOPBAR_TRANSPORT_H)
            .expect("the offer on the splash");
        h.click(r.center());
        h.frames(6);
        assert_eq!(h.app.engine_name.as_deref(), Some("bionet-ref"));
        assert!(h.app.splash.as_ref().is_none_or(|s| s.dismissed_at.is_some()), "the splash closes");
    }
}
```

**T-D1 (dock.rs, add to `headless_tests`):**
```rust
    /// A10: with the default dock width, narrow windows keep at least 40 % of their width for the canvas; at 1600
    /// the default is unchanged.
    #[test]
    fn narrow_windows_keep_the_canvas_wide() {
        for w in [1024.0f32, 1180.0] {
            for ws in [Workspace::Lab, Workspace::Learn, Workspace::Research] {
                let mut h = Headless::new();
                h.screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(w, 768.0));
                h.frames(3);
                h.app.load_demo();
                h.app.set_workspace(ws);
                h.settle(6, 40);
                assert_eq!(h.app.settings.dock_width, None);
                let c = h.app.canvas_rect.width();
                assert!(c >= 0.4 * w - 1.0, "{w} {ws:?}: canvas {c}, dock {}", h.app.dock_rect.width());
            }
        }
        let mut h = Headless::new();
        h.frames(3);
        h.app.load_demo();
        h.settle(6, 40);
        assert!(near(h.app.dock_rect.width(), DOCK_DEFAULT_W), "1600: {}", h.app.dock_rect.width());
    }
```
(and add a pure test in dock.rs `mod tests`:)
```rust
    #[test]
    fn default_width_rules() {
        use crate::workspace::Workspace;
        assert_eq!(default_width(Workspace::Lab, 1600.0, 1380.0), DOCK_DEFAULT_W);
        assert_eq!(default_width(Workspace::Research, 1600.0, 1380.0), DOCK_DEFAULT_W);
        assert!((default_width(Workspace::Lab, 1180.0, 960.0) - 354.0).abs() < 0.01);
        // the canvas share wins over the 30 % default
        assert!((default_width(Workspace::Research, 1024.0, 724.0) - (724.0 - 409.6 - 16.0)).abs() < 0.01);
        // never below the minimum
        assert_eq!(default_width(Workspace::Lab, 700.0, 500.0), DOCK_MIN_W);
    }
```

**T-F1..T-F4 (filemenu.rs `mod tests`):**
```rust
    #[test]
    fn untouched_demo_is_clean() {
        let d = tmp("demo_clean");
        let mut a = app(&d);
        a.request(PendingAction::LoadDemo);
        assert_eq!(a.model.pops.len(), 3);
        assert!(!a.dirty(), "an untouched demo has nothing to save");
        a.request(PendingAction::New);
        assert!(a.pending.is_none(), "no prompt for an untouched demo");
        assert!(a.model.pops.is_empty());
        a.request(PendingAction::LoadDemo);
        let m = a.model.clone();
        a.undo.record("Move", None, &m);
        assert!(a.dirty());
        a.request(PendingAction::New);
        assert_eq!(a.pending, Some(PendingAction::New), "an edited demo asks first");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn save_prompt_names_the_action() {
        assert_eq!(PendingAction::New.verb(), "starting a new network");
        assert_eq!(PendingAction::OpenExample(0).verb(), "opening the example");
        assert_eq!(PendingAction::LoadDemo.verb(), "loading the demo network");
        assert_eq!(PendingAction::StartLesson(0).verb(), "starting the lesson");
        assert_eq!(PendingAction::Quit.verb(), "closing BioNet");
    }

    #[test]
    fn open_error_names_the_file_and_a_next_step() {
        let d = tmp("open_err");
        let mut a = app(&d);
        a.open_path(&d.join("lost.bionet.json"));
        let t = &a.toasts.back().expect("toast").0;
        assert!(t.starts_with("Could not open \u{201c}lost.bionet.json\u{201d}") && t.contains("File > Open"), "{t}");
        assert_eq!(a.message_log.back(), Some(t));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[cfg(feature = "mock")]
    #[test]
    fn prompt_and_recent_messages_on_screen() {
        let mut h = crate::headless::Headless::new();
        h.frames(3);
        h.app.request(PendingAction::LoadDemo);
        let m = h.app.model.clone();
        h.app.undo.record("Move", None, &m);
        h.app.request(PendingAction::OpenExample(0));
        h.frames(2);
        let texts = crate::shot::collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t.contains("before opening the example?")), "{texts:?}");
        assert!(texts.iter().any(|t| t == SAVE_PROMPT_BODY), "{texts:?}");
        h.app.resolve_pending(PendingChoice::Cancel);
        h.app.toast("Saved a.bionet.json");
        h.app.apply_menu(MenuAction::RecentMessages);
        h.frames(2);
        assert!(crate::shot::collect_texts(&h.last_shapes).iter().any(|t| t == "Saved a.bionet.json"));
    }
```

**T-M1, T-M2 (menubar.rs `mod tests`):**
```rust
    #[test]
    fn developer_tools_live_in_the_advanced_submenu() {
        for a in [A::EditComponentSource, A::ShowGeneratedJulia, A::OpenEngineFolder, A::ReloadComponents, A::TogglePerf] {
            let s = MENU.iter().find(|s| s.item == Item::Action(a.clone())).expect("listed");
            assert!(s.menu == Menu::Tools && s.sub == ADVANCED, "{a:?} is in {:?} / {:?}", s.menu, s.sub);
        }
        for s in MENU {
            for bad in ["bionet-cli", "protocol", "Book map", "practice engine", "Stand-alone", "Research"] {
                assert!(!s.label.contains(bad) && !s.sub.contains(bad), "{:?} / {:?} contains {bad:?}", s.sub, s.label);
            }
        }
        for label in ["Parameter sweep", "Seed and time step", "Document properties"] {
            assert!(MENU.iter().any(|s| s.label == label), "{label}: no \u{2026}, it opens a tab, not a dialog");
        }
    }

    #[cfg(feature = "mock")]
    #[test]
    fn disabled_rows_explain_why() {
        let mut h = crate::headless::Headless::silent();
        h.frames(4);
        assert_eq!(h.app.status, crate::engine::EngineStatus::Handshaking);
        let run = MENU.iter().find(|s| s.item == Item::Action(A::ToggleRun)).expect("Run / Pause");
        assert_eq!(disabled_reason(&h.app, run), Some(ENGINE_STARTING_TIP));
        let undo = MENU.iter().find(|s| s.item == Item::Action(A::Undo)).expect("Undo");
        assert_eq!(disabled_reason(&h.app, undo), None, "nothing to undo is not an engine reason");
        let (_, r) = crate::shot::visible_texts(&h.last_shapes, h.screen).into_iter().find(|(t, r)| t == "Simulation" && r.min.y < crate::theme::TOPBAR_MENU_H).expect("Simulation menu");
        h.click(r.center());
        h.frames(2);
        let texts = crate::shot::collect_texts(&h.last_shapes);
        assert_eq!(texts.iter().filter(|t| *t == ENGINE_STARTING_TIP).count(), 1, "one note at the top: {texts:?}");
    }
```
(`disabled_rows_explain_why` uses `Headless::silent()`, whose engine never answers, so the status stays `Handshaking`.)

**T-ST1, T-ST2 (settings.rs, new module at the end):**
```rust
#[cfg(all(test, feature = "mock"))]
mod window_tests {
    use super::*;
    use crate::headless::Headless;
    use crate::shot::{collect_texts, visible_texts};

    fn confirming(game_on: bool) -> Headless {
        let mut h = Headless::new();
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
}
```
If `crate::tutorial::progress::LastPlace` is not reachable (module private), replace that line by `h.app.tutorial.store.last = None;` plus a comment, and keep the other asserts.

**T-W1..T-W3 (workspace.rs, existing `mod tests`, which is already `cfg(all(test, feature = "mock"))`):**
```rust
    #[test]
    fn learn_opens_on_the_reading() {
        use crate::ids::{PopId, SelItem};
        let mut h = Headless::new();
        h.frames(3);
        h.app.load_demo();
        h.app.selection.select_only(SelItem::Pop(PopId(2)));
        h.app.dock_tab = DockTab::Inspector;
        h.app.set_workspace(Workspace::Learn);
        h.frames(3);
        assert_eq!(h.app.dock_tab, DockTab::Reference, "Learn opens on the reading, not the canvas tips");
        // also when BioNet starts in Learn
        let d = tmp("learn_start");
        let paths = crate::storage::Paths { config: Some(d.join("cfg")), docs: Some(d.join("docs")), profile: None };
        let f = paths.settings().unwrap();
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(&f, r#"{"workspace":"learn"}"#).unwrap();
        let b = BioNetApp::startup(Box::new(crate::headless::SilentEngine), paths);
        assert_eq!(b.workspace, Workspace::Learn);
        assert_eq!(b.dock_tab, DockTab::Reference);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn first_start_opens_on_the_course() {
        let d = tmp("first_start");
        let paths = crate::storage::Paths { config: Some(d.join("cfg")), docs: Some(d.join("docs")), profile: None };
        let b = BioNetApp::startup(Box::new(crate::headless::SilentEngine), paths);
        assert_eq!(b.workspace, Workspace::Learn);
        assert!(b.tutorial.active);
        // a saved choice still wins, including the old serde name
        let s: crate::settings::Settings = serde_json::from_str(r#"{"workspace":"lab"}"#).unwrap();
        assert_eq!(s.workspace, Workspace::Lab);
        assert_eq!(Workspace::Lab.label(), "Sandbox");
        assert_eq!(Workspace::Research.label(), "Analyze");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn menu_research_tab_does_not_change_start_workspace() {
        let d = tmp("menu_tab");
        let mut h = Headless::new();
        h.app.paths = crate::storage::Paths { config: Some(d.join("cfg")), docs: Some(d.join("docs")), profile: None };
        h.frames(4);
        assert_eq!(h.app.workspace, Workspace::Lab);
        h.app.apply_menu(crate::filemenu::MenuAction::SeedAndDt);
        h.frames(2);
        assert_eq!(h.app.workspace, Workspace::Research);
        assert_eq!(h.app.dock_tab, DockTab::Run);
        assert_eq!(h.app.settings.workspace, Workspace::Lab, "the start workspace is unchanged");
        assert!(h.app.paths.settings().is_none_or(|p| !p.exists()), "nothing written");
        assert!(h.app.toasts.iter().any(|(t, _)| t.contains("Ctrl+2") && t.contains("Sandbox")), "{:?}", h.app.toasts);
        let _ = std::fs::remove_dir_all(&d);
    }
```

**T-G1, T-G2 (game/ui/profile.rs, new module at the end):**
```rust
#[cfg(all(test, feature = "mock"))]
mod welcome_flow_tests {
    use super::*;
    use crate::theme::ThemeChoice;

    #[test]
    fn esc_on_the_welcome_card_means_not_now() {
        let mut h = crate::game::shots::build("game_welcome", ThemeChoice::Dark).unwrap();
        assert!(matches!(h.app.game.screen, GameScreen::Welcome(_)));
        h.key(egui::Key::Escape);
        h.frames(2);
        assert!(matches!(h.app.game.screen, GameScreen::Map), "{:?}", h.app.game.screen);
    }

    #[test]
    fn start_and_not_now_land_in_the_same_place() {
        let mut a = crate::game::shots::build("game_welcome", ThemeChoice::Dark).unwrap();
        apply(&mut a.app, ProfileAction::Create(WelcomeDraft::default()));
        let mut b = crate::game::shots::build("game_welcome", ThemeChoice::Dark).unwrap();
        apply(&mut b.app, ProfileAction::SkipWelcome);
        assert!(matches!(a.app.game.screen, GameScreen::Map), "{:?}", a.app.game.screen);
        assert!(matches!(b.app.game.screen, GameScreen::Map), "{:?}", b.app.game.screen);
    }
}
```

**Edited tests:** `request_prompts_when_dirty` (F15), `fallback_reason_reaches_toast_and_pill` (P18), `toast_kinds` (C12),
`old_settings_file_loads_new_fields_default` (S5), `menu_shortcut_text_matches_table` (M11), `sample`/`all_actions`
(M10), titlebar `menus_come_first_then_the_title` and `system_mode_is_todays_bar` (X15, X16), shot
`file_menu_is_first` (X14) and `expected_texts` (X7-X13).

---

## 3. Ordered steps

Shell rules: the dn1 login shell is fish, so every remote script goes through `ssh dn1 'bash -s' <<'EOF' … EOF`.
`dn1-build check` syncs the source and runs `cargo check --workspace --all-targets`; run it from the repo root.
Test lane (use the same header every time):
```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
export PATH=$HOME/tools/nextest:$PATH
cd ~/code/BioNet
CARGO_TARGET_DIR=~/code/targets/BioNet-test cargo nextest run -p bionet-app <FILTERS> --no-fail-fast 2>&1 | tail -60
EOF
```
`<FILTERS>` are space-separated substrings of test names (OR). Summarise failures; do not paste whole logs. Fix
compile errors in bulk from one run.

### Group 1: engine texts, pill, engine window, splash (C1-C12, P15, P18)
1. hostclient.rs: C1-C9 and the new test `notices_are_fallback_texts`.
2. engine.rs: C10 (comments only).
3. splash.rs: C11 (a)-(e) and T-S2.
4. widgets.rs: C12 (`toast_kind` and `toast_kinds`).
5. app.rs: P15 (`splash_ui_frame`), P18 (test body). In filemenu.rs only the pill call must compile now: change
   `crate::splash::engine_pill_sized(ui, &self.status, self.engine_name.as_deref(), self.fallback_reason.as_deref(), self.now_s, self.settings.look(), compact && offer);`
   to `let _ = crate::splash::engine_pill_sized(ui, &self.status, self.engine_name.as_deref(), self.now_s, self.settings.look(), compact && offer);`
   (Group 3 replaces it with F10). P18 needs `toast_sticky` (P6), its field `message_log` (P2, P3) and
   `FALLBACK_NOTICE` (C8): do P1, P2, P3 and P6 now too, and P7/P8 (else P18 fails).
6. Verify: `cd /mnt/c/code/BioNet && dn1-build check`, then the test lane with
   `<FILTERS>` = `hostclient:: splash:: toast_kinds fallback_reason_reaches_toast_and_pill`.

### Group 2: app.rs rest and dock.rs (P2-P5, P9-P14, P16, P17, K1-K2)
1. app.rs P4, P5, P9, P10, P11, P12, P13, P14, P17. For P16 change the call to pass `game_on` and add
   `reset_all_progress`, but settings.rs's signature changes only in Group 4: to keep Group 2 compiling, do S4's
   signature change (add `game_on: bool` as the last parameter, unused for now: name it `_game_on`) in this group,
   then rename it to `game_on` in Group 4.
2. dock.rs K1, K2, T-D1 (both tests).
3. app.rs T-A1 tests, T-A2/T-A3 module.
4. Verify: `dn1-build check`; test lane with `<FILTERS>` = `app:: dock::`.
   T-A3 `engine_notice_stays…` needs the Details button, which is drawn by P14: if it is not found, check that the
   sticky toast is `STICKY` (infinite) and that `is_fallback_text(FALLBACK_NOTICE)` is true.

### Group 3: filemenu.rs, menubar.rs, shortcuts.rs (F1-F15, M1-M11, X1-X4)
1. filemenu.rs F1-F15 (F10 replaces the temporary `let _ =` pill call from Group 1).
2. menubar.rs M1-M11. workspace.rs W3 (`shortcut_digit`) and W5 (delete `set_backend`, `backend_label`) are needed
   by F8/F9: do W3 and W5 in this group.
3. shortcuts.rs X1-X4 (exact lines only).
4. Tests T-F1..T-F4, T-M1, T-M2.
5. Verify: `dn1-build check`; test lane with `<FILTERS>` = `filemenu:: menubar:: shortcuts::`.

### Group 4: settings, workspace, game profile flow (S1-S5, W1, W2, W4, W6, W7, G1-G3)
1. settings.rs S1-S5, rename `_game_on` to `game_on` (S4 body).
2. workspace.rs W1, W2, W4, W6, W7; tests T-W1..T-W3.
3. game/ui/mod.rs G1; game/ui/profile.rs G2 and T-G1/T-G2; game/mod.rs G3.
4. titlebar.rs X15, X16. shot.rs X5-X14 (shared file: exact lines only).
5. Verify: `dn1-build check`; test lane with `<FILTERS>` =
   `settings:: workspace:: titlebar:: welcome_flow_tests game::shots shot::tests::file_menu_is_first`.

### Group 5: whole suite, clippy, screenshots
1. Full suite and clippy at the same time (two lanes, two target dirs):
```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
export PATH=$HOME/tools/nextest:$PATH
cd ~/code/BioNet
(CARGO_TARGET_DIR=~/code/targets/BioNet-test cargo nextest run -p bionet-app --no-fail-fast > /tmp/b2-tests.log 2>&1; echo "tests exit $?" >> /tmp/b2-tests.log) &
(CARGO_TARGET_DIR=~/code/targets/BioNet-clippy cargo clippy -p bionet-app --all-targets --no-deps --message-format=short > /tmp/b2-clippy.log 2>&1; echo "clippy exit $?" >> /tmp/b2-clippy.log) &
wait
tail -40 /tmp/b2-tests.log
grep -E "^(warning|error)" /tmp/b2-clippy.log | sort | uniq -c | head -40
tail -3 /tmp/b2-clippy.log
EOF
```
2. Fix every failure and clippy warning in owned files. If a failing test is in a file this batch does not own and it
   pins an old string of this batch (grep the old string), do **not** edit it: write it down for the report
   (section 5 lists the known ones). Known traps:
   - a test that enters Learn and expects `DockTab::Inspector` pins the A8 bug; if it is in an owned file, change the
     expectation to `DockTab::Reference`;
   - a test that counts toasts after an engine fallback now sees one sticky notice instead of the raw reason;
   - `ws_learn_1180` must still show the `"Lesson"` tab label at the narrower default dock (354 pt). If
     `all_scenes` fails on it with `missing "Lesson"`, change `DOCK_DEFAULT_FRACTION` from `0.30` to `0.32` and
     the pure test value `354.0` to `377.6` (1180 x 0.32), and rerun. Do not change anything else for it.
3. Screenshots (section 4), then rerun only what changed.

---

## 4. Definition of done and screenshots

Done when: `dn1-build check` is clean; the full `bionet-app` suite passes; `cargo clippy -p bionet-app --all-targets
--no-deps` has no new warnings; no edited file outside the list in section 0; every table row in section 1 applied;
the screenshots below were rendered and looked at.

Render on dn1 and copy back:
```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet
CARGO_TARGET_DIR=~/code/targets/BioNet-test cargo build -p bionet-app --quiet
mkdir -p ~/code/BioNet/.scratch/screenshots/ux-batch2
for s in splash engine_starting empty ws_learn ws_learn_1180 ws_lab_1180 settings save_prompt toasts titlebar_1180 topbar_narrow engine_builtin; do
  ~/code/targets/BioNet-test/debug/bionet-app --headless --shot $s --theme dark --out-dir ~/code/BioNet/.scratch/screenshots/ux-batch2 || echo "FAILED $s"
done
EOF
mkdir -p /mnt/c/code/BioNet/.scratch/screenshots/ux-batch2 && rsync -a dn1:code/BioNet/.scratch/screenshots/ux-batch2/ /mnt/c/code/BioNet/.scratch/screenshots/ux-batch2/
```
Open each PNG with the Read tool and check:

| scene | check |
|---|---|
| splash | hint reads "…while the full engine loads."; no "Julia" on screen; nothing overlaps. |
| engine_starting | pill "Starting engine…" (blue); no "practice" anywhere. |
| empty | Sandbox workspace: top-right switcher reads `Learn | Sandbox | Analyze`; pill "Mock engine". |
| ws_learn | right dock is on **Reference** (reading text visible, not the "Nothing selected" tips). |
| ws_learn_1180 | Reference selected; tab labels Reference and Lesson visible; canvas clearly wider than before (about 1180 - 280 - 354 = 546 pt). |
| ws_lab_1180 | dock about 354 pt; canvas about 600 pt; Inspector label not cut. |
| settings | order APPEARANCE, SAVING, WORKSPACE, WINDOW, (GAME), PROGRESS, then a closed "Advanced (compute device, code editor)"; checkbox "Use your computer's standard window frame instead of BioNet's own" wraps cleanly inside 420 pt; "Reset all progress…" button. |
| save_prompt | title `Save “Untitled” before starting a new network?` wraps inside the 380 pt modal; body sentence; buttons Save / Don't save / Cancel on one row. |
| toasts | three toasts bottom-left; the fallback one now has a blue (info) stripe, not orange. |
| titlebar_1180 | switcher shows Sandbox and Analyze; the project title is still cut with "…" before the switcher; no overlap with the pill or window buttons. |
| topbar_narrow | 1024 wide: canvas at least 410 pt wide; "Run" visible. |
| engine_builtin | pill "Built-in engine" (blue); engine window with title "Engine", head "Built-in engine", three paragraphs and a closed "Details"; bottom-left notice with "Details" and "Close" buttons. |

---

## 5. Handed to other batches (do not do these here)

Exact strings so the whole app uses one vocabulary: **full engine / built-in engine**, **Learn / Sandbox / Analyze**,
**Quick tours**, **Textbook map**, **Start learning / Continue learning**.

**Batch 1 (Lab: palette.rs, problems.rs, plots.rs, inspector.rs, …; onboarding.rs, transport.rs and sidedock.rs are
not owned by this batch either: whoever owns them):**
- A1.4 / E-B21 `palette.rs:228` tooltip: `Needs the full engine. The built-in engine, running now, has only the leaky integrate-and-fire neuron, random spikes and the standard synapses.`; a muted note under the search box when `ref_active`: `Built-in engine: only the coloured components can run. Hover a grey one to see why.`; sort supported rows first.
- `problems.rs:21` `PRACTICE_WHY`: replace `built-in practice engine` by `built-in engine` and `The practice engine runs` by `The built-in engine runs`; `problems.rs:312` title `The built-in engine cannot run \u{201c}{name}\u{201d}` and its pin `problems.rs:514`.
- A4 (onboarding.rs): Lab button stays `Start learning`; after progress `Continue learning` (pinned exactly as `"Continue"` at `polish_shots.rs:350`: change that line to `"Continue learning"`); Learn's canvas button `Start learning` (replaces "Start the first lesson →"); tip at `onboarding.rs:135`: `New here? Press Start learning in the middle of the screen.`
- A11 (onboarding.rs): under "Your canvas is empty" while `status == Handshaking`: `The engine is still starting. You can already build a network; Run turns on when it is ready.` and add `"Run turns on"` to `shot.rs` `engine_starting`.
- A12 transport.rs tooltips (Run `Run or pause the simulation (Space). Changes to the network are built automatically.`; Step `Advance by the number of steps in the box (.)`; Build `Prepare the network without running it (B). Run does this for you.`; speed slider `Simulation speed: left is slow motion, right is as fast as possible.`) and the inspector tip `Press F1 for all keyboard shortcuts.`; `transport.rs:234` hover `Time steps per press of Step` (matches this batch's menu).
- A14 `transport.rs:191` `Arrange the groups neatly`; A17 plots/problems empty texts and B15 `sidedock.rs:180`; E-G17 `onboarding.rs:63,130` "neuron types" → "components"; E-A6 `sidedock.rs:57`, E-G15 `sidedock.rs:60`.
- A6 palette START HERE group and book-variant folding.

**Batch 3 (instruments/, research/, export.rs, docs/guide):**
- `research/status.rs:107-108`: use `crate::splash::engine_display_name(...)` → `Built-in engine {v}` / `Full engine {v}`; update the pin `research/tests.rs:235` to `starts_with("Built-in engine")`. `research/status.rs:118-120` and `:159` ("Backend") are theirs to decide.
- `instruments/sweep.rs:48` `"practice engine"` → `"built-in engine"` (pin `research/tests.rs:204`), `:91` `"Julia engine"` → `"full engine"`; `instruments/mod.rs:347` (E-B15, with "built-in engine"); `research/sweep_ui.rs:287` (E-B26, with "built-in engine").
- `export.rs:40-42` window titles to match the menu: `Export run result for the command-line tool (JSON)`, `Export batch-run file for the command-line tool`, `Export sweep file for the command-line tool`.
- `research/mod.rs:124-131` `open_research_tab` is no longer called by the menus (they call `open_research_tab_from_menu`, which does not save the workspace); keep it or delete it. If D1 renames the Run tab to "Experiment", the D7 toast (filemenu.rs F9) says "this tab" and needs no change.
- D11 (empty states) and the D12 parts in `research/run.rs:79-84` and Add instrument (`research/mod.rs:144-152`, `instruments/mod.rs:593-596`); use `on_disabled_hover_text` with the reasons `The engine is still starting.` / `Not available during a lesson.` / `Add a group to the network first.`
- Guides: `docs/guide/install-and-troubleshooting.md` §2-3 (engine names, the new notice and reason texts C1-C8, the button `Use the built-in engine now`, the pill colours: built-in is now blue), `docs/guide/student-guide.md` (workspaces Learn | Sandbox | Analyze, menu table with the labels of M3, settings labels of S4, "Reset all progress"), `docs/guide/research-guide.md` (the "Analyze workspace"; Help menu item "Analyze workspace guide").

**Batch 4 (tutorial/, lesson/, game TEXT, glossary):**
- A3 `game/copy.rs`: `SKIP` → `Not now` (pin `game/shots.rs:286`), `SHARED_PC` → `Profiles are not password-protected: anyone using this computer can open them.`, class-code hint `Only if your teacher gave you one.`, new `WELCOME_INTRO` = `BioNet keeps your stars and progress under this name. You can change it later in Learn > Profile.` shown by one `ui.label` right after the title in `game/ui/profile.rs` `welcome_card` (batch 4 may add that one line). Behaviour (Esc, Not now → map) is done here.
- A5: built-in lessons are **Quick tours** (this batch's Learn menu: `Quick tours`, rows `Tour {n}: {title}`, caption `Short guided tours of BioNet itself, separate from the course.`); `lesson/panel.rs:161` heading/subtitle, `LESSON {n}` cards, `CELEBRATE_LESSON`, `BACK_TO_LAB` ("Back to the lab" no longer names a workspace: use `Close map`).
- A4 `tutorial/map.rs` "Start the course" → `Start learning` / `Continue learning`; `tutorial/map.rs:395` button `Components`; E-A22 `tutorial/map.rs:192,416` `Book map` → `Textbook map` (matches this batch's Learn menu; pin `tutorial/shots.rs:36`).
- Engine words: `tutorial/avail.rs:216-222` (`built-in practice engine` → `built-in engine`), `lesson/panel.rs:447` (E-B25), `game/copy.rs:22,49`, `bionet-game-data/src/campaign.rs:55` already says "full engine".
- A15 game header (rank tooltip, Daily practice, "More" → "Profile"); A8 part 2 (Lesson tab without a lesson: `Pick a lesson on the left to begin.`); E-G18 `lesson/run.rs:456` may become `You changed a parameter…`: `widgets::toast_kind` already accepts both prefixes.
- B16 badge text (`game/badges.json:458`, `crates/bionet-game-data/testdata/badges.json:495`): name the workspace **Sandbox** (`…in the Sandbox.`).
- Any course or lesson text that says "Lab workspace" or "Research workspace": `Sandbox` / `Analyze`.

**Batch 5:** nothing from this batch.

**Not done anywhere (out of scope of the requested findings):** C4's title bar text "BioNet — {lesson title}"
(`filemenu.rs:387`, pin `titlebar.rs:491`); D18 restart-pending hint and plot text size; `editor.rs:327`
"Show generated Julia code" hint label (unowned; the menu now reads "Show the Julia code BioNet makes for this
component").

---

## 6. Risks, uncertainties, manual checklist

Risks and how the plan contains them:
1. **Workspace rename (A7).** Display only; serde, enums and shortcuts unchanged. Other batches' text still says
   "Lab"/"Research" until they apply section 5. Pins in owned files are all listed (X8, X9, X14-X16, M11).
2. **First start in Learn (S1).** Only `BioNetApp::startup` without a settings file sees it; `BioNetApp::new` forces
   Lab (P4), so headless tests are unaffected. Old settings files without a `workspace` key now open in Learn.
3. **Reset clears the course records (`reset_all_progress`).** New behaviour: course lesson records, figure results
   and "last place" are cleared; notes are kept. The text says exactly that. If the course map caches progress, it
   shows the old ticks until the next frame that reads the store; T-ST2 checks the store itself.
4. **Narrower default dock (A10).** Only while the user never dragged; saved widths and every existing dock test are
   unchanged (at 1600 pt the default is still 460). The one tuning knob is in Group 5 step 2.
5. **Sticky notice.** Drawn without animation and asks for no repaint (idle test `idle_frames_do_not_spin` stays
   valid). The same text is never stacked twice.
6. **Removed menu actions** (`SetBackend`, `ShowProblems`): the compiler finds every use; none outside
   filemenu/menubar/workspace (checked).
7. **egui details:** `CollapsingHeader::id_salt`, `Response::on_hover_cursor`, `on_disabled_hover_text` and
   `ui.close()` are already used in this crate. Disabled menu rows get both a hover text and a muted note at the top
   of the menu, because a disabled row's hover text is easy to miss.
8. **Esc on the welcome card** also ends text entry in the nickname field; this is intended ("Esc means Not now").

Uncertain (check while executing): the exact pixel width of the dock tab labels at 354 pt (Group 5 step 2); whether
`game_welcome`'s fixture already has an active profile (T-G2 passes either way). Note: course completion on the map
is derived from `app.progress` (`tutorial::done_set`), so resetting `progress` already clears the ticks; clearing the
tutorial store additionally drops step records, figure results and "continue where you stopped".

Manual checklist for the user on Windows (`scripts\run.ps1`, or the installed app):
1. Rename or hide Julia (or use the slim install) and start BioNet: after the splash, one blue notice bottom-left
   says the built-in engine runs; it is still there after a minute and after closing "Who is playing?"; "Details"
   opens the Engine window; "Close" removes it.
2. The top-right pill reads "Built-in engine" in blue; clicking it opens the same window; Details shows the raw reason.
3. With Julia present, on a cold first start: after about 8 s the splash shows "Use the built-in engine now" next to
   "Continue without waiting"; pressing it closes the splash and the pill turns to "Built-in engine".
4. Fresh profile folder: the app opens in Learn with the course on the left and the reading on the right; on the
   "Who is playing?" card, Esc and "Skip" both lead to the world map, as Start does.
5. Load the demo network, then press New: no save prompt. Move a group, press New: the prompt says
   "Save “Untitled” before starting a new network?".
6. Settings: "Reset all progress…" asks with the text that names stars, XP, badges and streak; after "Yes, reset
   everything" the course map and stars are back at zero and your notes are still there.
7. Simulation menu while the engine starts: a muted line at the top says the engine is still starting.
8. Tools menu: VS Code, Julia code, Reload and drawing speed are under "Advanced (for component authors)".
9. Simulation > Seed and time step from Sandbox: Analyze opens with a toast "…Press Ctrl+2 to go back to
   Sandbox."; restart BioNet: it opens in Sandbox, not Analyze.
10. Window at 1280 x 720 with 125 % scaling (1024 pt): the canvas keeps about half the width; the switcher reads
    Learn | Sandbox | Analyze and hovering a segment shows only that segment's tip.
11. Settings > "Use your computer's standard window frame…": restart, the Windows frame is used; untick, restart,
    BioNet's own bar is back (drag, double-click to maximise, Snap).

---

## Executor notes

Applied as planned (all five groups; every table row of section 1 and tests of section 2). Deviations and additions:

1. **P14 `toasts_ui`**: the plan's `egui::Id::new(("toast", k))` is deprecated in egui 0.37; used `ui.scope_id().with_salt(egui::IdSalt::new(("toast", k)))` instead (same intent, no warning).
2. **Backend::label (S2) and `workspace::set_backend` / `backend_label` removal (W5)** done earlier than the group order (needed by splash.rs and the compile); `settings_window` got a temporary `_game_on` parameter in Group 2, renamed in Group 4 as the plan says. Groups 1 and 2 were verified together in one check and one test run (app.rs P-items were edited in one pass).
3. **T-A2 `help_window_uses_the_canvas_words`**: at the default 1600x1000 screen the Help window's mouse rows fall below the visible area and are not drawn (widgets skip painting outside the clip), so the test sets `h.screen` to 1600x1500 first.
4. **T-A3 `close_removes_the_notice`**: the "Close" button sits at x 769..804 of 1600, just over the plan's `max.x < width / 2`; the bound is now `width * 0.6`. The assertion text lists Details/Close rects if it fails.
5. **Esc on the welcome card (G1)**: the plan's edit of `game/ui/mod.rs` alone does not work when the nickname box has focus. egui drops focus in `begin_pass` on Esc, `egui_wants_keyboard_input` is then false, and `collect_shortcuts` consumes Esc as `AppCommand::Escape` before the game frame sees it (test T-G1 failed). Added in `app.rs` `AppCommand::Escape`: when the game screen is `Welcome`, apply `ProfileAction::SkipWelcome` through `game::ui::apply`; otherwise `escape_this_frame = true` as before. The `game/ui/mod.rs` edit is kept (covers Esc when nothing has focus).
6. **Engine window position (P17 / C11)**: opened by default at the top right it covered the engine pill and workspace switcher in the `engine_builtin` shot. `engine_info_window` now anchors `RIGHT_TOP` at `[-16, SETTINGS_TOP]` (below the two top bars).
7. **Extra items assigned to this executor** (onboarding.rs, transport.rs, polish_shots.rs, shot.rs, app.rs call site):
   - onboarding.rs: `start_label(true)` is now `"Continue learning"`; Learn's canvas button uses `start_label(started)` (was "Start the first lesson" / "Continue the course"); tip `New here? Press Start learning in the middle of the screen.` (batch 1 had already changed it to "...on the empty canvas."), plus a new last tip `Press F1 for all keyboard shortcuts.` (the plan says "the inspector tip"; added as one more bullet in `nothing_selected_ui`); "neuron types" -> "components" in the Lab sub-line and the first tip (E-G17); new const `ENGINE_STARTING_NOTE` shown under the sub-line while `status == Handshaking` (new parameter `engine_starting: bool` on `empty_canvas_ui`; its one caller in app.rs updated).
   - transport.rs: consts `RUN_TIP`, `STEP_TIP`, `BUILD_TIP`, `SPEED_TIP` with the plan's strings (Run and Build/Step also get tooltips in the wide mode; narrow icon buttons use the same text), tidy tip "Arrange the groups neatly", step-count hover "Time steps per press of Step".
   - polish_shots.rs: the pin `"Continue"` at the assertion after `progress.lessons.insert` (was line 350, now about 353) -> `"Continue learning"`, and the same word in the text list at about line 329 (empty-overlay-inside-canvas check), which would otherwise silently stop checking that button.
   - shot.rs `engine_starting` expected texts gained `"Run turns on"`.
   - sidedock.rs: **not edited**. The plan's section 5 gives exact strings only for onboarding/transport; for A17 (plots/problems empty texts), B15 (`sidedock.rs:180`), E-A6 (`sidedock.rs:57`) and E-G15 (`sidedock.rs:60`) it gives line references without target text, so nothing was invented.
8. **Tests edited because of the plan** (all listed in section 2): `request_prompts_when_dirty` (F15), `fallback_reason_reaches_toast_and_pill` (P18), `toast_kinds` (C12), `old_settings_file_loads_new_fields_default` (S5), `menu_shortcut_text_matches_table` (M11), menubar `sample`/`all_actions` (M10), titlebar pins (X15, X16), shot `expected_texts` and `file_menu_is_first` (X7-X14), polish_shots pins (item 7). No batch-1 expectation had to be changed.
9. **Learn shot geometry**: `ws_learn_1180` shows Reference and Lesson labels at the 354 pt default dock, so the 0.30 -> 0.32 fallback in Group 5 step 2 was not needed. Canvas there is about 473 pt (the plan estimated 546; Learn's left panel is wider than 280).
10. Old settings files: `{"workspace":"lab"}` and `"research"` still load (T-W2 `first_start_opens_on_the_course`), and a file without a workspace key opens in Learn (S5).
