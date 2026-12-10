//! Keyboard shortcuts: one table drives both handling and the help window.
use egui::{Key, Modifiers};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppCommand {
    ToggleRun,
    Step,
    DeleteSelection,
    Escape,
    FitView,
    ResetView,
    ZoomIn,
    ZoomOut,
    SelectAll,
    Build,
    TogglePerf,
    SeekStart,
    Undo,
    Redo,
    Flip,
    Save,
    Open,
    New,
    SaveAs,
    OpenExample,
    ExportSpikes,
    Settings,
    Quit,
    WorkspaceLearn,
    WorkspaceLab,
    WorkspaceResearch,
    RunToEnd,
    ReloadComponents,
    Help,
    NetworkActions,
    CompleteCircuit,
}

use AppCommand::*;

const COMMAND_SHIFT: Modifiers = Modifiers { shift: true, ..Modifiers::COMMAND };

pub const SHORTCUTS: &[(Modifiers, Key, AppCommand, &str)] = &[
    (COMMAND_SHIFT, Key::Z, Redo, "Redo"),
    (Modifiers::COMMAND, Key::Z, Undo, "Undo"),
    (Modifiers::COMMAND, Key::Y, Redo, "Redo"),
    (Modifiers::NONE, Key::H, Flip, "Flip selected groups (inputs \u{2194} outputs)"),
    // Ctrl+Shift before plain Ctrl: consume_key ignores an extra Shift
    (COMMAND_SHIFT, Key::S, SaveAs, "Save as"),
    (COMMAND_SHIFT, Key::O, OpenExample, "Open example"),
    (COMMAND_SHIFT, Key::Enter, CompleteCircuit, "Complete the circuit (a lesson step where you build)"),
    (Modifiers::COMMAND, Key::S, Save, "Save"),
    (Modifiers::COMMAND, Key::O, Open, "Open"),
    (Modifiers::COMMAND, Key::E, ExportSpikes, "Export spikes as CSV"),
    (Modifiers::COMMAND, Key::Comma, Settings, "Settings"),
    (Modifiers::COMMAND, Key::Q, Quit, "Quit"),
    (Modifiers::COMMAND, Key::Num1, WorkspaceLearn, "Home"),
    (Modifiers::COMMAND, Key::Num2, WorkspaceLab, "Lab tools off"),
    (Modifiers::COMMAND, Key::Num3, WorkspaceResearch, "Lab tools on"),
    (Modifiers::COMMAND, Key::F5, RunToEnd, "Run the whole experiment"),
    (Modifiers::COMMAND, Key::R, ReloadComponents, "Reload user components"),
    (Modifiers::NONE, Key::F1, Help, "Keyboard and mouse help"),
    (Modifiers::COMMAND, Key::N, New, "New network"),
    (Modifiers::COMMAND, Key::K, NetworkActions, "Network actions: add, select, probe and connect"),
    (Modifiers::NONE, Key::Space, ToggleRun, "Run / pause"),
    (Modifiers::NONE, Key::F5, ToggleRun, "Run / pause"),
    (Modifiers::NONE, Key::Period, Step, "Step"),
    (Modifiers::NONE, Key::F10, Step, "Step"),
    (Modifiers::NONE, Key::Delete, DeleteSelection, "Delete selection"),
    (Modifiers::NONE, Key::Backspace, DeleteSelection, "Delete selection"),
    (Modifiers::NONE, Key::Escape, Escape, "Cancel gesture / clear selection"),
    (Modifiers::NONE, Key::F, FitView, "Fit selection (or all)"),
    (Modifiers::NONE, Key::Num0, ResetView, "Reset view"),
    (Modifiers::NONE, Key::Plus, ZoomIn, "Zoom in"),
    (Modifiers::NONE, Key::Equals, ZoomIn, "Zoom in"),
    (Modifiers::NONE, Key::Minus, ZoomOut, "Zoom out"),
    (Modifiers::COMMAND, Key::A, SelectAll, "Select all"),
    (Modifiers::NONE, Key::B, Build, "Build / rebuild"),
    (Modifiers::COMMAND, Key::B, Build, "Build / rebuild"),
    (Modifiers::NONE, Key::F12, TogglePerf, "Show drawing speed (frame time)"),
    (Modifiers::NONE, Key::Home, SeekStart, "Seek to step 0"),
];

/// The key as printed on the keyboard ("0", ".", "+", "Esc"), not egui's variant name.
pub fn key_label(k: Key) -> String {
    match k {
        Key::Period => ". (period)".into(),
        Key::Plus => "+".into(),
        Key::Equals => "=".into(),
        Key::Minus => "-".into(),
        Key::Escape => "Esc".into(),
        Key::Comma => ",".into(),
        _ => {
            let d = format!("{k:?}");
            d.strip_prefix("Num").filter(|r| r.len() == 1).map_or(d.clone(), |r| r.to_string())
        }
    }
}

/// One binding as the help window shows it: "Ctrl+Shift+Z", "Space", "0".
pub fn binding_label(m: Modifiers, k: Key) -> String {
    let mut s = String::new();
    if m.command || m.ctrl {
        s.push_str("Ctrl+");
    }
    if m.alt {
        s.push_str("Alt+");
    }
    if m.shift {
        s.push_str("Shift+");
    }
    s.push_str(&key_label(k));
    s
}

/// The help window's keyboard rows: all bindings of one command description joined by " / ", in table order.
pub fn help_rows() -> Vec<(String, &'static str)> {
    let mut out: Vec<(String, &'static str)> = Vec::new();
    for (_, _, _, desc) in SHORTCUTS {
        if out.iter().any(|(_, d)| d == desc) {
            continue;
        }
        let keys: Vec<String> = SHORTCUTS.iter().filter(|s| s.3 == *desc).map(|s| binding_label(s.0, s.1)).collect();
        out.push((keys.join(" / "), desc));
    }
    // Undo before Redo (the table lists Ctrl+Shift+Z first so it is matched before Ctrl+Z)
    if let (Some(u), Some(r)) = (out.iter().position(|x| x.1 == "Undo"), out.iter().position(|x| x.1 == "Redo")) {
        if u > r {
            let undo = out.remove(u);
            out.insert(r, undo);
        }
    }
    out
}

/// Runs at the start of the frame, before any widget, so consumed keys never reach a focused button.
pub fn collect_shortcuts(ctx: &egui::Context) -> Vec<AppCommand> {
    if ctx.egui_wants_keyboard_input() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (mods, key, cmd, _) in SHORTCUTS {
        if ctx.input_mut(|i| i.consume_key(*mods, *key)) {
            out.push(*cmd);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_unique() {
        for (i, a) in SHORTCUTS.iter().enumerate() {
            for b in &SHORTCUTS[i + 1..] {
                assert!(!(a.0 == b.0 && a.1 == b.1), "duplicate binding {:?}", a.1);
            }
        }
    }

    #[test]
    fn help_rows_use_friendly_labels() {
        let rows = help_rows();
        let get = |d: &str| rows.iter().find(|r| r.1 == d).map(|r| r.0.clone()).unwrap();
        assert_eq!(get("Redo"), "Ctrl+Shift+Z / Ctrl+Y");
        assert_eq!(get("Undo"), "Ctrl+Z");
        assert_eq!(get("Reset view"), "0");
        assert_eq!(get("Step"), ". (period) / F10");
        assert_eq!(get("Zoom in"), "+ / =");
        assert_eq!(get("Zoom out"), "-");
        assert_eq!(get("Cancel gesture / clear selection"), "Esc");
        let pos = |d: &str| rows.iter().position(|r| r.1 == d).unwrap();
        assert!(pos("Undo") < pos("Redo"));
        for (k, _) in &rows {
            for raw in ["Num", "Period", "Plus", "Equals", "Minus", "Escape"] {
                assert!(!k.contains(raw), "raw key name in help: {k}");
            }
        }
    }

    /// A Ctrl+Shift binding must come before the plain Ctrl binding of the same key (consume_key ignores extra Shift).
    #[test]
    fn shift_variants_first() {
        for (i, a) in SHORTCUTS.iter().enumerate() {
            if a.0 == COMMAND_SHIFT {
                assert!(!SHORTCUTS[..i].iter().any(|b| b.0 == Modifiers::COMMAND && b.1 == a.1), "Ctrl+Shift+{:?} listed after Ctrl+{:?}", a.1, a.1);
            }
        }
    }

    #[test]
    fn design_bindings() {
        let has = |m: Modifiers, k: Key, c: AppCommand| SHORTCUTS.iter().any(|s| s.0 == m && s.1 == k && s.2 == c);
        assert!(has(COMMAND_SHIFT, Key::S, SaveAs));
        assert!(has(COMMAND_SHIFT, Key::O, OpenExample));
        assert!(has(Modifiers::COMMAND, Key::E, ExportSpikes));
        assert!(has(Modifiers::COMMAND, Key::Comma, Settings));
        assert!(has(Modifiers::COMMAND, Key::Q, Quit));
        assert!(has(Modifiers::COMMAND, Key::Num3, WorkspaceResearch));
        assert!(has(Modifiers::NONE, Key::F5, ToggleRun));
        assert!(has(Modifiers::NONE, Key::F10, Step));
        assert!(has(Modifiers::COMMAND, Key::F5, RunToEnd));
        assert!(has(Modifiers::COMMAND, Key::B, Build));
        assert!(has(Modifiers::COMMAND, Key::R, ReloadComponents));
        assert!(has(Modifiers::NONE, Key::F1, Help));
        let rows = help_rows();
        let get = |d: &str| rows.iter().find(|r| r.1 == d).map(|r| r.0.clone()).unwrap();
        assert_eq!(get("Settings"), "Ctrl+,");
        assert_eq!(get("Run / pause"), "Space / F5");
        assert_eq!(get("Build / rebuild"), "B / Ctrl+B");
    }

    #[test]
    fn every_command_bound() {
        let all = [
            ToggleRun, Step, DeleteSelection, Escape, FitView, ResetView, ZoomIn, ZoomOut, SelectAll, Build, TogglePerf, SeekStart, Undo, Redo, Flip, Save, Open, New,
            SaveAs, OpenExample, ExportSpikes, Settings, Quit, WorkspaceLearn, WorkspaceLab, WorkspaceResearch, RunToEnd, ReloadComponents, Help, NetworkActions,
        ];
        for c in all {
            assert!(SHORTCUTS.iter().any(|s| s.2 == c), "{c:?} unbound");
        }
    }
}
