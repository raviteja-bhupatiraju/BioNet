//! Game screens (plan section 14.5). Every screen reads the app, returns `Action`s, and `frame` applies
//! them. Screens draw as one full page below the top bars (the top bar stays; Escape or "Back to the
//! lab" returns), so the lab's panels are untouched.
pub mod banner;
pub mod cabinet;
pub mod card;
pub mod celebrate;
pub mod map;
pub mod profile;
pub mod review;
pub mod strip;
pub mod teacher;

use crate::app::BioNetApp;
use crate::game::copy;
use crate::game::icons::{self, GameIcon};
use crate::game::{GameEvent, GameOut, GameScreen, LaunchFrom};
use crate::theme::{self, Tokens};
use crate::widgets::{self, Kind};
use egui::{Rect, Sense, Ui};

/// Everything a screen may ask for.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Close,
    Open(GameScreen),
    Play { id: String, step: Option<usize> },
    /// Start the daily experiment: lesson, step id and index.
    DailyExperiment { id: String, step: String, index: Option<usize> },
    Reference { lesson: String, page: Option<u32> },
    Figure(String),
    MiniGame(String),
    SelectWorld(usize),
    SelectNode(Option<String>),
    Emit(GameEvent),
    Profile(profile::ProfileAction),
    Teacher(teacher::TeacherAction),
    Toast(String),
}

/// Rect of the game page: below the two top bars.
pub fn page_rect(ctx: &egui::Context) -> Rect {
    let r = ctx.content_rect();
    Rect::from_min_max(egui::pos2(r.min.x, r.min.y + (crate::theme::TOPBAR_MENU_H + crate::ribbon::BENCH_BAR_H)), r.max)
}

/// Draw `f` as an opaque page covering `rect` (clicks never reach the lab below).
pub fn page<R>(ctx: &egui::Context, id: &str, rect: Rect, f: impl FnOnce(&mut Ui) -> R) -> R {
    let t = theme::tokens(ctx);
    egui::Area::new(egui::Id::unique(("game_page", id)))
        .order(egui::Order::Foreground)
        .fixed_pos(rect.min)
        .interactable(true)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            ui.set_max_size(rect.size());
            ui.painter().rect_filled(rect, 0.0, t.bg_base);
            let _ = ui.interact(rect, egui::Id::unique(("game_page_bg", id)), Sense::click());
            let inner = rect.shrink(theme::SP_XL);
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), f).inner
        })
        .inner
}

/// Three stars in a row (earned filled `warning`, the rest outlined `text_faint`).
pub fn stars_row(ui: &mut Ui, earned: u8, size: f32, t: &Tokens) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(egui::vec2(size * 3.0 + 4.0, size), Sense::hover());
    let p = ui.painter();
    for i in 0..3u8 {
        let c = egui::pos2(r.min.x + size * 0.5 + i as f32 * (size + 2.0), r.center().y);
        icons::paint_star(p, c, size, i < earned, t.warning, t.text_faint);
    }
    resp
}

/// Thin progress bar.
pub fn bar(ui: &mut Ui, frac: f32, width: f32, col: egui::Color32, t: &Tokens) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(width, 6.0), Sense::hover());
    ui.painter().rect_filled(r, 3.0, t.bg_sunken);
    let f = frac.clamp(0.0, 1.0);
    if f > 0.0 {
        ui.painter().rect_filled(Rect::from_min_size(r.min, egui::vec2(r.width() * f, r.height())), 3.0, col);
    }
}

pub fn avatar(ui: &mut Ui, p: &crate::game::profile::GameProfile, size: f32) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    let col = icons::avatar_color(p.avatar.color);
    ui.painter().circle_filled(r.center(), size * 0.5, theme::alpha(col, 60));
    ui.painter().circle_stroke(r.center(), size * 0.5 - 1.0, egui::Stroke::new(1.5, col));
    icons::paint(ui.painter(), r.center(), size * 0.62, icons::avatar(&p.avatar.shape), col);
    resp
}

pub fn game_icon(ui: &mut Ui, icon: GameIcon, size: f32, col: egui::Color32) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    icons::paint(ui.painter(), r.center(), size, icon, col);
    resp
}

/// AccessKit label for a custom widget.
pub fn label_widget(resp: &egui::Response, label: &str) {
    let l = label.to_string();
    resp.widget_info(move || egui::WidgetInfo::labeled(egui::Role::Button, true, l.clone()));
}

/// Header of the map and the other game pages (section 14.5): avatar, nickname, rank, XP bar, streak,
/// daily practice, badges, a "More" menu (profile, teacher view), back.
pub fn header(ui: &mut Ui, app: &BioNetApp, acts: &mut Vec<Action>) {
    let t = theme::tokens(ui.ctx());
    let g = &app.game.core;
    let xp = g.xp();
    let rank = g.rank();
    let today = crate::game::review::today_utc();
    ui.horizontal(|ui| {
        let r = avatar(ui, &g.profile, 28.0);
        if r.interact(Sense::click()).clicked() {
            acts.push(Action::Open(GameScreen::Profile));
        }
        ui.vertical(|ui| {
            ui.label(theme::b(&g.profile.nickname).size(14.0));
            ui.label(egui::RichText::new(g.rank_title(rank)).size(12.0).color(t.accent)).on_hover_text(copy::RANK_TIP);
        });
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(format!("{xp} {}", copy::XP)).size(12.0).color(t.info)).on_hover_text(copy::XP_TIP);
            bar(ui, crate::game::score::rank_progress(xp, &g.ranks), 120.0, t.accent, &t);
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::button(ui, Kind::Ghost, Some(crate::icons::Icon::Close), copy::BACK_TO_LAB, true).clicked() {
                acts.push(Action::Close);
            }
            // the teacher view is for teachers: a quiet "More" menu (and Help > Teacher view), not a header button
            ui.menu_button(copy::MORE, |ui| {
                if ui.button(copy::PROFILE).clicked() {
                    acts.push(Action::Open(GameScreen::Profile));
                    ui.close();
                }
                if ui.button(copy::TEACHER_VIEW).clicked() {
                    acts.push(Action::Open(GameScreen::Teacher(teacher::TeacherUi::default())));
                    ui.close();
                }
            })
            .response
            .on_hover_text(copy::MORE_TIP);
            let (e, n) = crate::game::badges::earned_of(&g.profile, &g.catalog);
            if widgets::button(ui, Kind::Ghost, None, &copy::fill(copy::BADGES_N, &[("n", &e.to_string()), ("m", &n.to_string())]), true).clicked() {
                acts.push(Action::Open(GameScreen::Cabinet(cabinet::CabinetTab::Badges)));
            }
            let due = g.due_review(today).len();
            let caught_up = due == 0 && g.daily_done(today);
            let label = if caught_up { copy::ALL_CAUGHT_UP.to_string() } else if due == 0 { copy::DAILY_EXPERIMENT_ONLY.to_string() } else { copy::fill(copy::DAILY_PRACTICE, &[("n", &due.to_string())]) };
            if widgets::button(ui, Kind::Secondary, None, &label, !caught_up).clicked() {
                acts.push(Action::Open(GameScreen::Review(review::ReviewSession::start(app, today))));
            }
            if g.teacher.show_streaks && g.profile.streak.current > 0 {
                let txt = format!("{}", g.profile.streak.current);
                ui.label(egui::RichText::new(txt).color(t.tab_lesson));
                game_icon(ui, GameIcon::Flame, 16.0, t.tab_lesson);
            }
        });
    });
    ui.separator();
}

/// Per frame: banners, then the open screen; applies the actions.
pub fn frame(app: &mut BioNetApp, ctx: &egui::Context) {
    let mut acts = Vec::new();
    // never a banner over the bench (D3): what was earned stays in the badge cabinet and Profile
    app.game.banner = None;
    app.game.core.banners.clear();
    if app.game.is_open() && (app.game.enabled() || matches!(app.game.screen, GameScreen::Teacher(_) | GameScreen::Welcome(_))) {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            // Esc on the welcome card means "not now" (A3); everywhere else it closes the page
            if matches!(app.game.screen, GameScreen::Welcome(_)) {
                acts.push(Action::Profile(profile::ProfileAction::SkipWelcome));
            } else {
                acts.push(Action::Close);
            }
        }
        let rect = page_rect(ctx);
        let screen = app.game.screen.clone();
        match screen {
            GameScreen::Closed => {}
            GameScreen::Map => page(ctx, "map", rect, |ui| map::map_screen(ui, app, &mut acts)),
            GameScreen::Profile => page(ctx, "profile", rect, |ui| profile::profile_screen(ui, app, &mut acts)),
            GameScreen::Cabinet(tab) => page(ctx, "cabinet", rect, |ui| cabinet::cabinet_screen(ui, app, tab, &mut acts)),
            GameScreen::Board(b) => page(ctx, "board", rect, |ui| profile::board_screen(ui, app, b, &mut acts)),
            GameScreen::Welcome(mut w) => {
                profile::welcome_card(ctx, &mut w, &mut acts);
                if let GameScreen::Welcome(slot) = &mut app.game.screen {
                    *slot = w;
                }
            }
            GameScreen::Review(mut s) => {
                review::review_modal(ctx, app, &mut s, &mut acts);
                if let GameScreen::Review(slot) = &mut app.game.screen {
                    *slot = s;
                }
            }
            GameScreen::Teacher(mut tu) => {
                page(ctx, "teacher", rect, |ui| teacher::teacher_screen(ui, app, &mut tu, &mut acts));
                if let GameScreen::Teacher(slot) = &mut app.game.screen {
                    *slot = tu;
                }
            }
            GameScreen::MiniGame(mut run) => {
                let file = app.game.core.data.minigames.get(&run.id).cloned();
                match file {
                    None => acts.push(Action::Open(GameScreen::Map)),
                    Some(f) => {
                        let mut out = None;
                        modal(ctx, "minigame", 560.0, |ui| out = crate::game::minigame::body_ui(ui, &mut run, &f));
                        match out {
                            Some(crate::game::minigame::MgAction::Solved { first_try }) => acts.push(Action::Emit(GameEvent::MiniGameSolved { id: run.id.clone(), first_try })),
                            Some(crate::game::minigame::MgAction::Close) => acts.push(Action::Open(GameScreen::Map)),
                            None => {}
                        }
                        if let GameScreen::MiniGame(slot) = &mut app.game.screen {
                            *slot = run;
                        }
                    }
                }
            }
        }
    }
    apply(app, acts);
}

/// A centred modal card (`overlay_frame`) over a dimmed page.
pub fn modal(ctx: &egui::Context, id: &str, width: f32, f: impl FnOnce(&mut Ui)) {
    let t = theme::tokens(ctx);
    let screen = ctx.content_rect();
    egui::Area::new(egui::Id::unique(("game_modal_bg", id))).order(egui::Order::Foreground).fixed_pos(screen.min).interactable(true).show(ctx, |ui| {
        ui.painter().rect_filled(screen, 0.0, egui::Color32::from_black_alpha(150));
        let _ = ui.interact(screen, egui::Id::unique(("game_modal_block", id)), Sense::click());
    });
    egui::Area::new(egui::Id::unique(("game_modal", id))).order(egui::Order::Tooltip).pivot(egui::Align2::CENTER_CENTER).fixed_pos(screen.center()).show(ctx, |ui| {
        widgets::overlay_frame(&t).corner_radius(egui::CornerRadius::same(theme::R_XL)).inner_margin(egui::Margin::same(20)).show(ui, |ui| {
            ui.set_width(width);
            f(ui);
        });
    });
}

pub fn apply(app: &mut BioNetApp, acts: Vec<Action>) {
    for a in acts {
        match a {
            Action::Close => app.game.screen = GameScreen::Closed,
            Action::Open(s) => {
                if s == GameScreen::Map && app.game.screen != GameScreen::Map {
                    app.game.map.opened_s = Some(app.now_s);
                }
                if matches!(s, GameScreen::Profile | GameScreen::Board(_) | GameScreen::Teacher(_)) {
                    app.game.refresh_peers();
                }
                app.game.screen = s;
            }
            Action::Play { id, step } => app.game.outs.push(GameOut::OpenLesson { id, step, from: LaunchFrom::Map }),
            Action::DailyExperiment { id, step, index } => {
                app.game.daily_target = Some((id.clone(), step));
                app.game.outs.push(GameOut::OpenLesson { id, step: index, from: LaunchFrom::DailyExperiment });
            }
            Action::Reference { lesson, page } => app.game.outs.push(GameOut::OpenReference { lesson, anchor: None, page }),
            Action::Figure(f) => app.game.outs.push(GameOut::OpenFigure { figure: f }),
            Action::MiniGame(id) => {
                if let Some(f) = app.game.core.data.minigames.get(&id) {
                    app.game.screen = GameScreen::MiniGame(crate::game::minigame::MiniGameRun::new(f));
                }
            }
            Action::SelectWorld(i) => {
                app.game.map.world = i;
                app.game.map.selected = None;
            }
            Action::SelectNode(n) => {
                if let Some(id) = &n {
                    let g = &app.game.core;
                    if let Some(w) = g.campaign.worlds.get(app.game.map.world) {
                        if let Some(i) = w.main_path().position(|m| m.id == *id) {
                            app.game.map.focus = i;
                        }
                    }
                }
                app.game.map.selected = n;
            }
            Action::Emit(ev) => app.game_emit(ev),
            Action::Profile(p) => profile::apply(app, p),
            Action::Teacher(t) => teacher::apply(app, t),
            Action::Toast(s) => app.toast(s),
        }
    }
}
