//! Welcome card, profile chip/menu actions, profile screen (rank and skills) and the class board
//! (plan section 12).
use super::Action;
use crate::app::BioNetApp;
use crate::game::copy;
use crate::game::icons;
use crate::game::profile::{clean_class_code, Avatar, AVATAR_COLORS, AVATAR_SHAPES, CLASS_CODE_MAX, NICKNAME_MAX};
use crate::game::teacher::BoardTab;
use crate::game::GameScreen;
use crate::theme;
use crate::widgets::{self, Kind};
use egui::Ui;

/// Default: an empty nickname, not prefilled (typing must never mix with a placeholder name, "PlaLeoyer 1").
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WelcomeDraft {
    pub nickname: String,
    pub color: u8,
    pub shape: usize,
    pub class_code: String,
    /// The nickname field got the keyboard focus once (it opens focused, usability P2-10).
    pub focused: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoardUi {
    pub tab: BoardTab,
}

impl Default for BoardUi {
    fn default() -> Self {
        BoardUi { tab: BoardTab::ThisWeek }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ProfileAction {
    Create(WelcomeDraft),
    SkipWelcome,
    Switch(String),
    Remove(String),
    SetShowOnBoard(bool),
    Export { include_notes: bool },
}

pub fn welcome_card(ctx: &egui::Context, w: &mut WelcomeDraft, acts: &mut Vec<Action>) {
    super::modal(ctx, "welcome", 440.0, |ui| {
        let t = theme::tokens(ui.ctx());
        ui.label(theme::b(copy::WHO_IS_PLAYING).size(20.0));
        ui.label("Choose the first lesson on the map. Press Run and watch a neuron fire.");
        ui.label("Your progress stays on this computer. A name is optional.");
        ui.label(copy::NICKNAME);
        let r = ui.add(egui::TextEdit::singleline(&mut w.nickname).hint_text(copy::NICKNAME_HINT).char_limit(NICKNAME_MAX).desired_width(240.0));
        if !w.focused {
            r.request_focus();
            w.focused = true;
        }
        if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            acts.push(Action::Profile(ProfileAction::Create(w.clone())));
        }
        ui.collapsing("Personalize avatar (optional)", |ui| {
            ui.label(copy::AVATAR);
            ui.horizontal_wrapped(|ui| {
                for c in 0..AVATAR_COLORS {
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
                    ui.painter().circle_filled(rect.center(), 9.0, icons::avatar_color(c));
                    if w.color == c {
                        ui.painter().circle_stroke(rect.center(), 11.0, egui::Stroke::new(2.0, t.accent));
                    }
                    super::label_widget(&resp, &format!("{} {}", copy::AVATAR, c + 1));
                    if resp.clicked() {
                        w.color = c;
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                for (k, s) in AVATAR_SHAPES.iter().enumerate() {
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(30.0, 30.0), egui::Sense::click());
                    let col = if w.shape == k { icons::avatar_color(w.color) } else { t.text_muted };
                    icons::paint(ui.painter(), rect.center(), 22.0, icons::avatar(s), col);
                    if w.shape == k {
                        ui.painter().rect_stroke(rect, 6.0, egui::Stroke::new(2.0, t.accent), egui::StrokeKind::Inside);
                    }
                    super::label_widget(&resp, s);
                    if resp.clicked() {
                        w.shape = k;
                    }
                }
            });
        });
        ui.collapsing(copy::CLASS_CODE, |ui| {
            ui.label("Use the code your teacher gives you to group progress on this computer and in exported files. It does not join an online class or sync progress.");
            let mut cc = w.class_code.clone();
            if ui.add(egui::TextEdit::singleline(&mut cc).char_limit(CLASS_CODE_MAX).desired_width(120.0)).changed() {
                w.class_code = clean_class_code(&cc);
            }
        });
        ui.label(theme::muted(copy::SHARED_PC, &t).size(12.0));
        ui.add_space(theme::SP_S);
        ui.horizontal_wrapped(|ui| {
            if widgets::button(ui, Kind::Primary, None, copy::START, true).clicked() {
                acts.push(Action::Profile(ProfileAction::Create(w.clone())));
            }
            if widgets::button(ui, Kind::Ghost, None, copy::SKIP, true).clicked() {
                acts.push(Action::Profile(ProfileAction::SkipWelcome));
            }
        });
    });
}

pub fn profile_screen(ui: &mut Ui, app: &BioNetApp, acts: &mut Vec<Action>) {
    super::header(ui, app, acts);
    let t = theme::tokens(ui.ctx());
    let g = &app.game.core;
    let p = &g.profile;
    let xp = g.xp();
    let rank = g.rank();
    egui::ScrollArea::vertical().id_salt("profile_screen").show(ui, |ui| {
        ui.horizontal(|ui| {
            super::avatar(ui, p, 56.0);
            ui.vertical(|ui| {
                ui.label(theme::b(&p.nickname).size(20.0));
                ui.label(egui::RichText::new(g.rank_title(rank)).color(t.accent).size(15.0));
                ui.label(egui::RichText::new(format!("{xp} {}", copy::XP)).color(t.info));
                super::bar(ui, crate::game::score::rank_progress(xp, &g.ranks), 260.0, t.accent, &t);
                match crate::game::score::xp_to_next(xp, &g.ranks) {
                    Some((i, n)) => ui.label(theme::muted(copy::fill(copy::RANK_TO_NEXT, &[("n", &n.to_string()), ("next", g.rank_title(i))]), &t)),
                    None => ui.label(theme::muted(copy::TOP_RANK, &t)),
                };
            });
        });
        let (e, n) = crate::game::badges::earned_of(p, &g.catalog);
        let levels = p.levels.values().filter(|r| r.done()).count();
        let bosses = p.levels.iter().filter(|(id, r)| r.done() && g.boss_ids().contains(*id)).count();
        ui.label(copy::fill(
            copy::TOTALS,
            &[("s", &g.total_stars().to_string()), ("l", &levels.to_string()), ("b", &bosses.to_string()), ("g", &format!("{e}/{n}")), ("k", &p.streak.best.to_string())],
        ));
        ui.add_space(theme::SP_M);
        ui.label(theme::overline(copy::SKILLS, &t));
        for w in &g.campaign.worlds {
            let (earned, max) = super::map::world_stars(w, p);
            ui.horizontal(|ui| {
                super::game_icon(ui, icons::from_name(&w.icon), 18.0, icons::world_color(&w.color, &t));
                ui.add_sized(egui::vec2(170.0, 18.0), egui::Label::new(&w.title));
                super::bar(ui, if max > 0 { earned as f32 / max as f32 } else { 0.0 }, 200.0, icons::world_color(&w.color, &t), &t);
                ui.label(format!("{}%", (100 * earned).checked_div(max).unwrap_or(0)));
            });
        }
        let mut recent: Vec<(i64, &String)> = p.levels.iter().filter_map(|(id, r)| r.last_day.filter(|_| r.done()).map(|d| (d, id))).collect();
        recent.sort_by_key(|r| std::cmp::Reverse(r.0));
        ui.horizontal_wrapped(|ui| {
            for (_, id) in recent.into_iter().take(3) {
                let recap = g.lessons.get(id.as_str()).and_then(|l| l.recap.first().or(l.learning_goals.first()).cloned()).unwrap_or_else(|| id.clone());
                widgets::tag_chip(ui, &copy::fill(copy::YOU_LEARNED_ABOUT, &[("t", &super::card::truncate(&recap, 40))]));
            }
        });
        ui.add_space(theme::SP_M);
        let mut board = p.settings.show_on_board;
        if ui.checkbox(&mut board, copy::SHOW_ON_BOARD).changed() {
            acts.push(Action::Profile(ProfileAction::SetShowOnBoard(board)));
        }
        ui.horizontal_wrapped(|ui| {
            if widgets::button(ui, Kind::Secondary, None, copy::BADGES, true).clicked() {
                acts.push(Action::Open(GameScreen::Cabinet(super::cabinet::CabinetTab::Badges)));
            }
            if widgets::button(ui, Kind::Secondary, None, copy::CODEX, true).clicked() {
                acts.push(Action::Open(GameScreen::Cabinet(super::cabinet::CabinetTab::Codex)));
            }
            if widgets::button(ui, Kind::Secondary, None, copy::BOARD, true).clicked() {
                acts.push(Action::Open(GameScreen::Board(BoardUi::default())));
            }
            let id = ui.make_persistent_id("export_notes");
            let mut notes = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
            if widgets::button(ui, Kind::Secondary, None, copy::EXPORT_MY_PROGRESS, app.game.store.is_some()).clicked() {
                acts.push(Action::Profile(ProfileAction::Export { include_notes: notes }));
            }
            if ui.checkbox(&mut notes, copy::INCLUDE_NOTES).changed() {
                ui.data_mut(|d| d.insert_temp(id, notes));
            }
        });
        ui.add_space(theme::SP_M);
        if app.game.index.order.len() > 1 || app.game.store.is_some() {
            ui.label(theme::overline(copy::SWITCH_PROFILE, &t));
            for id in &app.game.index.order {
                let nick = if *id == p.id { p.nickname.clone() } else { app.game.peers.iter().find(|x| x.id == *id).map_or_else(|| id.clone(), |x| x.nickname.clone()) };
                ui.horizontal(|ui| {
                    let active = app.game.index.active.as_deref() == Some(id.as_str());
                    if ui.selectable_label(active, &nick).clicked() && !active {
                        acts.push(Action::Profile(ProfileAction::Switch(id.clone())));
                    }
                    if !active {
                        confirm_remove(ui, id, &nick, acts);
                    }
                });
            }
            if widgets::button_small(ui, Kind::Ghost, None, copy::NEW_PROFILE, app.game.store.is_some()).clicked() {
                acts.push(Action::Open(GameScreen::Welcome(WelcomeDraft::default())));
            }
        }
    });
}

fn confirm_remove(ui: &mut Ui, id: &str, nick: &str, acts: &mut Vec<Action>) {
    let key = ui.make_persistent_id(("remove_confirm", id));
    let asking = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(false);
    if !asking {
        if widgets::button_small(ui, Kind::Ghost, None, copy::REMOVE_PROFILE, true).clicked() {
            ui.data_mut(|d| d.insert_temp(key, true));
        }
        return;
    }
    ui.label(copy::fill(copy::REMOVE_CONFIRM, &[("name", nick)]));
    if widgets::button_small(ui, Kind::Danger, None, copy::REMOVE_PROFILE, true).clicked() {
        acts.push(Action::Profile(ProfileAction::Remove(id.to_string())));
        ui.data_mut(|d| d.insert_temp(key, false));
    }
    if widgets::button_small(ui, Kind::Secondary, None, copy::CANCEL, true).clicked() {
        ui.data_mut(|d| d.insert_temp(key, false));
    }
}

/// Local profiles of this machine (the active one live) plus imported files.
pub fn class_profiles(app: &BioNetApp) -> Vec<(crate::game::profile::GameProfile, bool)> {
    let mut v: Vec<(crate::game::profile::GameProfile, bool)> = Vec::new();
    v.push((app.game.core.profile.clone(), false));
    for p in &app.game.peers {
        v.push((p.clone(), false));
    }
    for imp in &app.game.imports {
        let mut p = imp.game_profile();
        p.settings.show_on_board = imp.profile.show_on_board;
        v.push((p, true));
    }
    v
}

pub fn board_screen(ui: &mut Ui, app: &BioNetApp, mut b: BoardUi, acts: &mut Vec<Action>) {
    super::header(ui, app, acts);
    let t = theme::tokens(ui.ctx());
    ui.label(theme::b(copy::BOARD).size(18.0));
    if !app.game.core.teacher.board_enabled {
        ui.label(copy::BOARD_OFF);
        return;
    }
    if widgets::segmented(ui, &mut b.tab, &[(BoardTab::ThisWeek, copy::THIS_WEEK), (BoardTab::Stars, copy::STARS), (BoardTab::MostImproved, copy::MOST_IMPROVED)]) {
        acts.push(Action::Open(GameScreen::Board(b.clone())));
    }
    let profiles = class_profiles(app);
    let refs: Vec<&crate::game::profile::GameProfile> = profiles.iter().map(|(p, _)| p).collect();
    let me = &app.game.core.profile;
    let view = crate::game::teacher::board(&refs, &me.class_code, &me.id, b.tab, crate::game::review::today_utc());
    egui::Grid::new("board").striped(true).show(ui, |ui| {
        for (place, e) in &view.top {
            ui.label(place.to_string());
            ui.label(if e.you { theme::b(format!("{} ({})", e.nickname, copy::YOU)) } else { egui::RichText::new(&e.nickname) });
            ui.label(e.value.to_string());
            ui.end_row();
        }
    });
    if let Some((place, e)) = &view.you {
        ui.separator();
        ui.label(theme::b(format!("{place}. {} ({}) {}", e.nickname, copy::YOU, e.value)));
    }
    if view.more > 0 {
        ui.label(theme::muted(copy::fill(copy::BOARD_MORE, &[("n", &view.more.to_string())]), &t));
    }
    ui.add_space(theme::SP_M);
    ui.label(theme::muted(copy::BOARD_NOTE, &t));
}

pub fn apply(app: &mut BioNetApp, a: ProfileAction) {
    let today = crate::game::review::today_utc();
    match a {
        ProfileAction::Create(w) => {
            let avatar = Avatar { color: w.color, shape: AVATAR_SHAPES[w.shape.min(AVATAR_SHAPES.len() - 1)].to_string() };
            if let Some(store) = app.game.store.clone() {
                app.game.save_now();
                let p = store.create(&mut app.game.index, &w.nickname, avatar, &w.class_code, today, crate::game::profile::now_ns());
                app.game.core.set_profile(p, false);
                app.game_sync_progress_path();
            } else {
                let p = &mut app.game.core.profile;
                p.nickname = crate::game::profile::clean_nickname(&w.nickname);
                p.avatar = avatar;
                p.class_code = clean_class_code(&w.class_code);
            }
            app.game.screen = GameScreen::Map;
            app.game.map.opened_s = Some(app.now_s);
        }
        ProfileAction::SkipWelcome => {
            // no profile yet: keep the progress under "Me"; from "New profile" nothing new is made
            if app.game.index.active.is_none() {
                if let Some(store) = app.game.store.clone() {
                    let p = store.create(&mut app.game.index, "Me", Avatar::default(), "", today, crate::game::profile::now_ns());
                    app.game.core.set_profile(p, false);
                    app.game_sync_progress_path();
                }
            }
            // the same place as Start (A3): the world map
            app.game.screen = GameScreen::Map;
            app.game.map.opened_s = Some(app.now_s);
        }
        ProfileAction::Switch(id) => {
            if app.lesson.is_some() {
                app.leave_lesson();
            }
            if app.game.select_profile(&id) {
                app.game_sync_progress_path();
            }
        }
        ProfileAction::Remove(id) => {
            if let Some(store) = app.game.store.clone() {
                store.remove(&mut app.game.index, &id);
            }
        }
        ProfileAction::SetShowOnBoard(on) => {
            app.game.core.profile.settings.show_on_board = on;
            app.game.core.dirty = true;
        }
        ProfileAction::Export { include_notes } => {
            let progress: serde_json::Value = app.game.progress_path().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(serde_json::json!({}));
            let e = crate::game::teacher::student_export(&app.game.core.profile, &progress, include_notes, today);
            let name = crate::game::teacher::student_export_file_name(&app.game.core.profile.nickname, today);
            let dir = app.paths.docs.clone().unwrap_or_else(|| std::path::PathBuf::from("."));
            let path = dir.join(name);
            let msg = match serde_json::to_string_pretty(&e).map_err(std::io::Error::other).and_then(|s| crate::storage::write_atomic(&path, s.as_bytes())) {
                Ok(()) => copy::fill(copy::EXPORTED_TO, &[("path", &path.display().to_string())]),
                Err(err) => copy::fill(copy::EXPORT_FAILED, &[("e", &err.to_string())]),
            };
            app.toast(msg);
        }
    }
}

impl BioNetApp {
    /// `--profile <id>`: select a profile at startup and move learn's progress to its folder.
    pub fn game_select_profile(&mut self, id: &str) {
        if self.game.select_profile(id) {
            self.game_sync_progress_path();
        } else {
            self.toast(copy::fill(copy::NO_SUCH_PROFILE, &[("id", id)]));
        }
    }
}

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
