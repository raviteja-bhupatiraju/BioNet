//! Mini-games (plan section 8.3): one implementation per kind, data from `game/minigames/*.json`.
//! `MiniGameRun` is the state and the checking logic (pure, tested); `body_ui` draws it.
use crate::game::copy;
use crate::theme;
use crate::widgets::{self, Kind, Status};
use bionet_game_data::data::{MiniGameFile, SlipQuestion};
use bionet_game_data::events::Closeness;

#[derive(Clone, Debug, PartialEq)]
pub enum MgState {
    /// `order[i]` = card index shown at position i; `marks` after Check.
    Sequence { order: Vec<usize>, selected: Option<usize>, marks: Option<Vec<bool>> },
    /// Current prompt; `missed` = a wrong click happened on some prompt.
    Hotspot { prompt: usize, last_wrong: Option<String> },
    Slip { choice: Option<usize>, numeric: f64, verdict: Option<bool> },
    /// `log10` of the guess on the slider.
    Estimate { log_value: f64, verdict: Option<Closeness> },
}

#[derive(Clone, Debug, PartialEq)]
pub struct MiniGameRun {
    pub id: String,
    pub state: MgState,
    pub checks: u32,
    pub solved: bool,
    /// Solved on the first check without "Show me".
    pub first_try: bool,
    pub shown: bool,
    /// `MiniGameSolved` was emitted.
    pub reported: bool,
}

/// Ratio closeness of an estimate (section 8.3): within x1.5 Bullseye, within x3 Close, else Far.
pub fn estimate_closeness(guess: f64, answer: f64) -> Closeness {
    if guess <= 0.0 || answer <= 0.0 {
        return Closeness::Far;
    }
    let r = (guess / answer).max(answer / guess);
    if r <= 1.5 {
        Closeness::Bullseye
    } else if r <= 3.0 {
        Closeness::Close
    } else {
        Closeness::Far
    }
}

impl MiniGameRun {
    pub fn new(file: &MiniGameFile) -> MiniGameRun {
        let id = file.id().to_string();
        let seed = bionet_game_data::profile::fnv1a64(id.as_bytes());
        let state = match file {
            MiniGameFile::Sequence(g) => {
                let n = g.cards.len();
                let mut order = bionet_game_data::review::shuffled(n, seed);
                if n > 1 && order.iter().enumerate().all(|(i, k)| i == *k) {
                    order.rotate_left(1);
                }
                MgState::Sequence { order, selected: None, marks: None }
            }
            MiniGameFile::HotspotHunt(_) => MgState::Hotspot { prompt: 0, last_wrong: None },
            MiniGameFile::SpotTheSlip(_) => MgState::Slip { choice: None, numeric: 0.0, verdict: None },
            MiniGameFile::Estimate(g) => MgState::Estimate { log_value: ((g.range[0].ln() + g.range[1].ln()) * 0.5) / std::f64::consts::LN_10, verdict: None },
        };
        MiniGameRun { id, state, checks: 0, solved: false, first_try: false, shown: false, reported: false }
    }

    fn mark_solved(&mut self) {
        if !self.solved {
            self.solved = true;
            self.first_try = self.checks == 1 && !self.shown;
        }
    }

    pub fn move_card(&mut self, pos: usize, up: bool) {
        if let MgState::Sequence { order, selected, marks } = &mut self.state {
            let to = if up { pos.checked_sub(1) } else { Some(pos + 1).filter(|p| *p < order.len()) };
            if let Some(to) = to {
                order.swap(pos, to);
                *selected = Some(to);
                *marks = None;
            }
        }
    }

    /// Check the current answer (sequence order, slip choice/number, estimate). Returns solved.
    pub fn check(&mut self, file: &MiniGameFile) -> bool {
        self.checks += 1;
        let ok = match (&mut self.state, file) {
            (MgState::Sequence { order, marks, .. }, MiniGameFile::Sequence(_)) => {
                let m: Vec<bool> = order.iter().enumerate().map(|(i, k)| i == *k).collect();
                let all = m.iter().all(|x| *x);
                *marks = Some(m);
                all
            }
            (MgState::Slip { choice, numeric, verdict }, MiniGameFile::SpotTheSlip(g)) => {
                let v = match &g.question {
                    SlipQuestion::Choice { correct, .. } => *choice == Some(*correct),
                    SlipQuestion::Numeric { answer, tol, .. } => (*numeric - answer).abs() <= *tol,
                };
                *verdict = Some(v);
                v
            }
            (MgState::Estimate { log_value, verdict }, MiniGameFile::Estimate(g)) => {
                let c = estimate_closeness(10f64.powf(*log_value), g.answer);
                *verdict = Some(c);
                c == Closeness::Bullseye
            }
            _ => false,
        };
        if ok {
            self.mark_solved();
        }
        ok
    }

    /// Hotspot click: right advances to the next prompt; the first wrong click on a prompt costs "first try".
    pub fn click_hotspot(&mut self, file: &MiniGameFile, hotspot: &str) -> bool {
        let MiniGameFile::HotspotHunt(g) = file else { return false };
        let MgState::Hotspot { prompt, last_wrong } = &mut self.state else { return false };
        let Some(p) = g.prompts.get(*prompt) else { return false };
        if self.checks == 0 {
            self.checks = 1;
        }
        if p.hotspot == hotspot {
            *prompt += 1;
            *last_wrong = None;
            if *prompt >= g.prompts.len() {
                self.mark_solved();
            }
            true
        } else {
            *last_wrong = Some(hotspot.to_string());
            self.checks += 1;
            false
        }
    }

    /// Reveal the answer: solved later (5 XP), never first try.
    pub fn show_me(&mut self, file: &MiniGameFile) {
        self.shown = true;
        match (&mut self.state, file) {
            (MgState::Sequence { order, marks, .. }, _) => {
                order.sort();
                *marks = Some(vec![true; order.len()]);
            }
            (MgState::Slip { choice, numeric, verdict }, MiniGameFile::SpotTheSlip(g)) => {
                match &g.question {
                    SlipQuestion::Choice { correct, .. } => *choice = Some(*correct),
                    SlipQuestion::Numeric { answer, .. } => *numeric = *answer,
                }
                *verdict = Some(true);
            }
            (MgState::Estimate { log_value, verdict }, MiniGameFile::Estimate(g)) => {
                *log_value = g.answer.log10();
                *verdict = Some(Closeness::Bullseye);
            }
            (MgState::Hotspot { prompt, .. }, MiniGameFile::HotspotHunt(g)) => *prompt = g.prompts.len(),
            _ => {}
        }
        if !self.solved {
            self.solved = true;
            self.first_try = false;
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MgAction {
    Solved { first_try: bool },
    Close,
}

/// The modal body of a mini-game (560 px card is drawn by the caller).
pub fn body_ui(ui: &mut egui::Ui, run: &mut MiniGameRun, file: &MiniGameFile) -> Option<MgAction> {
    let t = theme::tokens(ui.ctx());
    let mut act = None;
    ui.label(theme::overline(copy::MINI_GAME, &t));
    ui.label(theme::b(file.title()).size(17.0));
    match file {
        MiniGameFile::Sequence(g) => {
            ui.label(&g.prompt);
            let (order, selected, marks) = match &run.state {
                MgState::Sequence { order, selected, marks } => (order.clone(), *selected, marks.clone()),
                _ => (vec![], None, None),
            };
            let mut mv: Option<(usize, bool)> = None;
            let mut sel: Option<usize> = None;
            for (pos, k) in order.iter().enumerate() {
                ui.horizontal(|ui| {
                    let r = ui.selectable_label(selected == Some(pos), format!("{}. {}", pos + 1, g.cards[*k]));
                    if r.clicked() {
                        sel = Some(pos);
                    }
                    if let Some(m) = marks.as_ref().and_then(|m| m.get(pos)) {
                        widgets::status_mark(ui, if *m { Status::Pass } else { Status::Fail }, 0.0, true);
                        ui.label(theme::muted(if *m { copy::MG_PLACE_OK } else { copy::MG_PLACE_WRONG }, &t));
                    }
                    if widgets::icon_button_sized(ui, crate::icons::Icon::ChevronDown, copy::MG_MOVE_DOWN, pos + 1 < order.len(), false, 22.0, 12.0).clicked() {
                        mv = Some((pos, false));
                    }
                    if widgets::icon_button_sized(ui, crate::icons::Icon::ChevronRight, copy::MG_MOVE_UP, pos > 0, false, 22.0, 12.0).clicked() {
                        mv = Some((pos, true));
                    }
                });
            }
            if let (Some(p), MgState::Sequence { selected, .. }) = (sel, &mut run.state) {
                *selected = Some(p);
            }
            // keyboard: Up/Down move the selected card
            if let Some(p) = selected {
                if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                    mv = Some((p, true));
                } else if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                    mv = Some((p, false));
                }
            }
            if let Some((p, up)) = mv {
                run.move_card(p, up);
            }
            if run.solved {
                if let Some(e) = &g.explain {
                    ui.label(e);
                }
            }
        }
        MiniGameFile::HotspotHunt(g) => {
            if let Some(p) = &g.prompt {
                ui.label(p);
            }
            let (prompt, wrong) = match &run.state {
                MgState::Hotspot { prompt, last_wrong } => (*prompt, last_wrong.clone()),
                _ => (0, None),
            };
            if let Some(p) = g.prompts.get(prompt) {
                ui.label(theme::b(copy::fill(copy::MG_FIND, &[("t", &p.text)])));
            }
            // The diagram widget comes from L-tutorial-ui (`diagram` spec); until then the hotspots are buttons.
            let mut ids: Vec<&str> = g.prompts.iter().map(|p| p.hotspot.as_str()).collect();
            ids.sort();
            ids.dedup();
            let mut clicked = None;
            ui.horizontal_wrapped(|ui| {
                for id in ids {
                    if widgets::button_small(ui, Kind::Secondary, None, &id.replace('_', " "), !run.solved).clicked() {
                        clicked = Some(id.to_string());
                    }
                }
            });
            if let Some(id) = clicked {
                run.click_hotspot(file, &id);
            }
            if wrong.is_some() {
                widgets::callout(ui, Status::Info, copy::NOT_QUITE);
            }
        }
        MiniGameFile::SpotTheSlip(g) => {
            ui.label(theme::muted(copy::fill(copy::REFERENCE_P, &[("a", &g.page.to_string())]), &t));
            ui.label(&g.claim);
            let solved = run.solved;
            if let MgState::Slip { choice, numeric, .. } = &mut run.state {
                match &g.question {
                    SlipQuestion::Choice { prompt, options, .. } => {
                        if let Some(p) = prompt {
                            ui.label(p);
                        }
                        for (k, o) in options.iter().enumerate() {
                            if ui.add_enabled(!solved, egui::RadioButton::new(*choice == Some(k), o)).clicked() {
                                *choice = Some(k);
                            }
                        }
                    }
                    SlipQuestion::Numeric { prompt, unit, .. } => {
                        if let Some(p) = prompt {
                            ui.label(p);
                        }
                        ui.horizontal(|ui| {
                            ui.add_enabled(!solved, egui::DragValue::new(numeric).speed(0.1));
                            ui.label(unit);
                        });
                    }
                }
            }
            if run.solved {
                widgets::callout(ui, Status::Pass, &g.correction);
            }
        }
        MiniGameFile::Estimate(g) => {
            ui.label(&g.question);
            let (lo, hi) = (g.range[0].log10(), g.range[1].log10());
            let solved = run.solved;
            if let MgState::Estimate { log_value, .. } = &mut run.state {
                ui.add_enabled(!solved, egui::Slider::new(log_value, lo..=hi).show_value(false));
                ui.label(copy::fill(copy::MG_ESTIMATE, &[("v", &format_sig(10f64.powf(*log_value))), ("u", &g.unit)]));
            }
            if let MgState::Estimate { verdict: Some(v), .. } = &run.state {
                let (s, txt) = match v {
                    Closeness::Bullseye => (Status::Pass, copy::MG_BULLSEYE),
                    Closeness::Close => (Status::Warning, copy::MG_CLOSE),
                    Closeness::Far => (Status::Info, copy::MG_FAR),
                };
                widgets::callout(ui, s, txt);
            }
            if run.solved {
                ui.label(&g.explain);
            }
        }
    }
    if let (MgState::Sequence { marks: Some(m), .. }, false) = (&run.state, run.solved) {
        if m.iter().any(|x| !x) {
            widgets::callout(ui, Status::Info, copy::MG_SOME_WRONG);
        }
    }
    if run.solved && !run.shown {
        widgets::callout(ui, Status::Pass, copy::MG_RIGHT);
    }
    ui.separator();
    ui.horizontal(|ui| {
        let checkable = !matches!(file, MiniGameFile::HotspotHunt(_));
        if checkable && widgets::button(ui, Kind::Primary, None, copy::CHECK, !run.solved).clicked() {
            run.check(file);
        }
        if widgets::button(ui, Kind::Secondary, None, copy::SHOW_ME, !run.solved).clicked() {
            run.show_me(file);
        }
        if widgets::button(ui, Kind::Ghost, None, copy::CLOSE, true).clicked() {
            act = Some(MgAction::Close);
        }
    });
    if run.solved && !run.reported {
        run.reported = true;
        act = Some(MgAction::Solved { first_try: run.first_try });
    }
    act
}

/// Three significant digits, no trailing zeros.
pub fn format_sig(x: f64) -> String {
    if x == 0.0 || !x.is_finite() {
        return "0".into();
    }
    let mag = x.abs().log10().floor() as i32;
    let decimals = (2 - mag).max(0) as usize;
    let p = 10f64.powi(mag - 2);
    let r = (x / p).round() * p;
    let s = format!("{r:.decimals$}");
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seq() -> MiniGameFile {
        serde_json::from_str(r#"{"kind":"sequence","id":"mg_t","title":"T","prompt":"p","cards":["a","b","c","d"]}"#).unwrap()
    }

    #[test]
    fn sequence_first_try_and_moves() {
        let f = seq();
        let mut r = MiniGameRun::new(&f);
        let MgState::Sequence { order, .. } = &r.state else { panic!() };
        assert_ne!(order, &vec![0, 1, 2, 3], "never starts solved");
        // bubble sort with moves
        loop {
            let MgState::Sequence { order, .. } = r.state.clone() else { panic!() };
            match (0..order.len() - 1).find(|&i| order[i] > order[i + 1]) {
                Some(i) => r.move_card(i, false),
                None => break,
            }
        }
        assert!(r.check(&f));
        assert!(r.solved && r.first_try);
    }

    #[test]
    fn sequence_wrong_then_right_is_later() {
        let f = seq();
        let mut r = MiniGameRun::new(&f);
        assert!(!r.check(&f));
        let MgState::Sequence { marks: Some(m), .. } = &r.state else { panic!() };
        assert!(m.iter().any(|x| !x));
        r.show_me(&f);
        assert!(r.solved && !r.first_try);
    }

    #[test]
    fn estimate_bands() {
        assert_eq!(estimate_closeness(140.0, 100.0), Closeness::Bullseye);
        assert_eq!(estimate_closeness(70.0, 100.0), Closeness::Bullseye);
        assert_eq!(estimate_closeness(250.0, 100.0), Closeness::Close);
        assert_eq!(estimate_closeness(400.0, 100.0), Closeness::Far);
        let f: MiniGameFile = serde_json::from_str(r#"{"kind":"estimate","id":"e","title":"t","question":"q","answer":500,"unit":"Hz","range":[1,10000],"explain":"x","page":17}"#).unwrap();
        let mut r = MiniGameRun::new(&f);
        if let MgState::Estimate { log_value, .. } = &mut r.state {
            *log_value = 520f64.log10();
        }
        assert!(r.check(&f));
        assert!(r.first_try);
    }

    #[test]
    fn slip_and_hotspot() {
        let f: MiniGameFile = serde_json::from_str(r#"{"kind":"spot_the_slip","id":"s","title":"t","lesson":"l","page":51,"claim":"c","question":{"kind":"choice","options":["a","b"],"correct":1},"correction":"x"}"#).unwrap();
        let mut r = MiniGameRun::new(&f);
        if let MgState::Slip { choice, .. } = &mut r.state {
            *choice = Some(0);
        }
        assert!(!r.check(&f));
        if let MgState::Slip { choice, .. } = &mut r.state {
            *choice = Some(1);
        }
        assert!(r.check(&f));
        assert!(!r.first_try);
        let h: MiniGameFile = serde_json::from_str(r#"{"kind":"hotspot_hunt","id":"h","title":"t","diagram":"d","prompts":[{"text":"layer IV","hotspot":"l4"},{"text":"layer VI","hotspot":"l6"}]}"#).unwrap();
        let mut r = MiniGameRun::new(&h);
        assert!(r.click_hotspot(&h, "l4"));
        assert!(r.click_hotspot(&h, "l6"));
        assert!(r.solved && r.first_try);
        let mut r = MiniGameRun::new(&h);
        assert!(!r.click_hotspot(&h, "l6"));
        r.click_hotspot(&h, "l4");
        r.click_hotspot(&h, "l6");
        assert!(r.solved && !r.first_try);
    }

    #[test]
    fn sig_format() {
        assert_eq!(format_sig(523.4), "523");
        assert_eq!(format_sig(3.6), "3.6");
        assert_eq!(format_sig(0.012345), "0.0123");
        assert_eq!(format_sig(12000.0), "12000");
    }
}
