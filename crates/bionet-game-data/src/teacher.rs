//! Exports, imports, the class table and the class board (section 12). Pure (I/O is the caller's).
use crate::profile::{day_key, Avatar, GameProfile};
use crate::review::iso_date;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const STUDENT_FORMAT: &str = "bionet-progress-export";
pub const CLASS_FORMAT: &str = "bionet-class-export";
pub const EXPORT_VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExportProfile {
    pub id: String,
    pub nickname: String,
    pub class_code: String,
    pub avatar: Avatar,
    pub show_on_board: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StudentExport {
    pub format: String,
    pub version: u32,
    pub exported_day: i64,
    pub profile: ExportProfile,
    /// GameProfile without `settings`.
    pub game: serde_json::Value,
    /// learn/tutorial Progress without notes.
    pub progress: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<serde_json::Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClassExport {
    pub format: String,
    pub version: u32,
    pub class_code: String,
    pub exported_day: i64,
    pub students: Vec<StudentExport>,
}

/// Keys of learn/tutorial progress that hold the learner's own writing (never exported without the tick).
pub const NOTE_KEYS: &[&str] = &["notes", "reflections"];

/// Build a student export. `progress` is learn/tutorial progress.json as JSON; notes and reflections
/// are split off and included only when `include_notes`.
pub fn student_export(p: &GameProfile, progress: &serde_json::Value, include_notes: bool, today: i64) -> StudentExport {
    let mut game = serde_json::to_value(p).unwrap_or_default();
    if let Some(m) = game.as_object_mut() {
        m.remove("settings");
    }
    let mut prog = progress.clone();
    let mut notes = serde_json::Map::new();
    if let Some(m) = prog.as_object_mut() {
        for k in NOTE_KEYS {
            if let Some(v) = m.remove(*k) {
                notes.insert(k.to_string(), v);
            }
        }
    }
    StudentExport {
        format: STUDENT_FORMAT.into(),
        version: EXPORT_VERSION,
        exported_day: today,
        profile: ExportProfile {
            id: p.id.clone(),
            nickname: p.nickname.clone(),
            class_code: p.class_code.clone(),
            avatar: p.avatar.clone(),
            show_on_board: p.settings.show_on_board,
        },
        game,
        progress: prog,
        notes: (include_notes && !notes.is_empty()).then_some(serde_json::Value::Object(notes)),
    }
}

/// `<nickname>-<date>.bionet-progress.json` with a file-name-safe nickname.
pub fn student_export_file_name(nickname: &str, today: i64) -> String {
    let safe: String = nickname.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
    format!("{}-{}.bionet-progress.json", if safe.is_empty() { "player" } else { &safe }, iso_date(today))
}

impl StudentExport {
    /// The game profile inside (settings reset to defaults).
    pub fn game_profile(&self) -> GameProfile {
        match crate::profile::migrate(&self.game.to_string()) {
            crate::profile::Migrated::Ok { profile, .. } => profile,
            crate::profile::Migrated::Invalid(_) => GameProfile::default(),
        }
    }
}

pub fn class_export(class_code: &str, students: Vec<StudentExport>, today: i64) -> ClassExport {
    ClassExport {
        format: CLASS_FORMAT.into(),
        version: EXPORT_VERSION,
        class_code: class_code.into(),
        exported_day: today,
        students: students.into_iter().map(|mut s| {
            s.notes = None;
            s
        }).collect(),
    }
}

/// Parse a student file or a class file into student exports.
pub fn parse_import(json: &str) -> Result<Vec<StudentExport>, String> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let format = v.get("format").and_then(|f| f.as_str()).unwrap_or_default().to_string();
    let version = v.get("version").and_then(|f| f.as_u64()).unwrap_or(0) as u32;
    if version != EXPORT_VERSION {
        return Err(format!("unsupported version {version}"));
    }
    match format.as_str() {
        STUDENT_FORMAT => serde_json::from_value::<StudentExport>(v).map(|s| vec![s]).map_err(|e| e.to_string()),
        CLASS_FORMAT => serde_json::from_value::<ClassExport>(v).map(|c| c.students).map_err(|e| e.to_string()),
        other => Err(format!("not a BioNet progress file (format \"{other}\")")),
    }
}

/// Merge by profile id: a newer `exported_day` replaces an older import of the same id. Returns true when
/// `new` was taken.
pub fn merge_import(imports: &mut Vec<StudentExport>, new: StudentExport) -> bool {
    match imports.iter_mut().find(|s| s.profile.id == new.profile.id) {
        Some(old) if old.exported_day >= new.exported_day => false,
        Some(old) => {
            *old = new;
            true
        }
        None => {
            imports.push(new);
            true
        }
    }
}

// ---------------------------------------------------------------------------------------------
// CSV
// ---------------------------------------------------------------------------------------------

pub const CLASS_CSV_HEADER: &str = "class_code,profile_id,nickname,world,level_id,level_title,kind,best_stars,finished,scientist,master,attempts,hints_used_best,answers_shown_best,preds_right_first,preds_total,quiz_first_right,quiz_total,minutes_total,first_done_date,last_played_date";
pub const SUMMARY_CSV_HEADER: &str = "class_code,profile_id,nickname,xp,rank,levels_done,stars,bosses,badges,best_streak,review_right_30d,review_answered_30d,open_misconceptions,last_active_date";

/// RFC 4180 quoting; a leading `= + - @` gets a `'` so spreadsheets never run it as a formula.
pub fn csv_field(s: &str) -> String {
    let s = if s.starts_with(['=', '+', '-', '@']) { format!("'{s}") } else { s.to_string() };
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s
    }
}

/// What the class CSV needs to know about a level id.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelCsvInfo {
    pub world: String,
    pub title: String,
    pub kind: String,
    pub preds_total: u32,
    pub quiz_total: u32,
}

fn date(d: Option<i64>) -> String {
    d.map(iso_date).unwrap_or_default()
}

/// One row per profile x level with an attempt.
pub fn class_csv(profiles: &[&GameProfile], info: &dyn Fn(&str) -> LevelCsvInfo) -> String {
    let mut out = String::from(CLASS_CSV_HEADER);
    out.push('\n');
    for p in profiles {
        for (id, r) in &p.levels {
            if r.attempts == 0 && r.completions == 0 {
                continue;
            }
            let li = info(id);
            let best = r.best.clone().unwrap_or_default();
            let prefix = format!("{id}/");
            let preds_right_first = p.first_preds.iter().filter(|(k, v)| k.starts_with(&prefix) && **v).count();
            let quiz_right = p.first_quiz.iter().filter(|(k, v)| k.starts_with(&prefix) && **v).count();
            let row = [
                csv_field(&p.class_code),
                csv_field(&p.id),
                csv_field(&p.nickname),
                csv_field(&li.world),
                csv_field(id),
                csv_field(&li.title),
                csv_field(&li.kind),
                r.best_stars.to_string(),
                best.finished.to_string(),
                best.scientist.to_string(),
                best.master.to_string(),
                r.attempts.to_string(),
                best.hints_used.to_string(),
                best.answers_shown.to_string(),
                preds_right_first.to_string(),
                li.preds_total.to_string(),
                quiz_right.to_string(),
                li.quiz_total.to_string(),
                format!("{:.1}", r.seconds_total / 60.0),
                date(r.first_done_day),
                date(r.last_day),
            ];
            out.push_str(&row.join(","));
            out.push('\n');
        }
    }
    out
}

/// Totals of one profile for the class table, the summary CSV and the board.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProfileSummary {
    pub class_code: String,
    pub profile_id: String,
    pub nickname: String,
    pub xp: u32,
    pub rank: String,
    pub levels_done: u32,
    pub stars: u32,
    pub bosses: u32,
    pub badges: u32,
    pub best_streak: u32,
    pub review_right_30d: u32,
    pub review_answered_30d: u32,
    pub open_misconceptions: u32,
    pub hints_per_level: f64,
    pub last_active: Option<i64>,
    pub imported: bool,
}

/// `catalog` gives the badge count (the same `BadgeCatalog::earned_count` the cabinet shows).
pub fn summarize(p: &GameProfile, xp: u32, rank: &str, boss_ids: &std::collections::BTreeSet<String>, today: i64, catalog: &crate::badges::BadgeCatalog) -> ProfileSummary {
    let (mut right, mut answered) = (0, 0);
    for d in (today - 29)..=today {
        if let Some(r) = p.review_log.get(&day_key(d)) {
            right += r.right;
            answered += r.answered;
        }
    }
    let done: Vec<_> = p.levels.values().filter(|r| r.done()).collect();
    let hints: u32 = done.iter().map(|r| r.best.as_ref().map_or(0, |b| b.hints_used)).sum();
    ProfileSummary {
        class_code: p.class_code.clone(),
        profile_id: p.id.clone(),
        nickname: p.nickname.clone(),
        xp,
        rank: rank.into(),
        levels_done: done.len() as u32,
        stars: p.levels.values().map(|r| r.best_stars as u32).sum(),
        bosses: p.levels.iter().filter(|(id, r)| r.done() && boss_ids.contains(*id)).count() as u32,
        badges: catalog.earned_count(p) as u32,
        best_streak: p.streak.best,
        review_right_30d: right,
        review_answered_30d: answered,
        open_misconceptions: open_misconceptions(p).len() as u32,
        hints_per_level: if done.is_empty() { 0.0 } else { hints as f64 / done.len() as f64 },
        last_active: p.last_active_day(),
        imported: false,
    }
}

/// Lesson ids whose misconception card is in box 0 or 1.
pub fn open_misconceptions(p: &GameProfile) -> Vec<String> {
    p.review.iter().filter(|(id, c)| id.starts_with("myth:") && c.level <= 1).map(|(id, _)| id.trim_start_matches("myth:").to_string()).collect()
}

pub fn summary_csv(rows: &[ProfileSummary]) -> String {
    let mut out = String::from(SUMMARY_CSV_HEADER);
    out.push('\n');
    for s in rows {
        let row = [
            csv_field(&s.class_code),
            csv_field(&s.profile_id),
            csv_field(&s.nickname),
            s.xp.to_string(),
            csv_field(&s.rank),
            s.levels_done.to_string(),
            s.stars.to_string(),
            s.bosses.to_string(),
            s.badges.to_string(),
            s.best_streak.to_string(),
            s.review_right_30d.to_string(),
            s.review_answered_30d.to_string(),
            s.open_misconceptions.to_string(),
            date(s.last_active),
        ];
        out.push_str(&row.join(","));
        out.push('\n');
    }
    out
}

/// Per lesson: how many profiles have its misconception open (descending).
pub fn misconception_counts(profiles: &[&GameProfile]) -> Vec<(String, u32)> {
    let mut m: BTreeMap<String, u32> = BTreeMap::new();
    for p in profiles {
        for l in open_misconceptions(p) {
            *m.entry(l).or_default() += 1;
        }
    }
    let mut v: Vec<(String, u32)> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

// ---------------------------------------------------------------------------------------------
// Class board (opt-in)
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardTab {
    ThisWeek,
    Stars,
    MostImproved,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoardEntry {
    pub profile_id: String,
    pub nickname: String,
    pub value: i64,
    pub you: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoardView {
    /// (place, entry), top 10.
    pub top: Vec<(usize, BoardEntry)>,
    /// You, when not in the top 10.
    pub you: Option<(usize, BoardEntry)>,
    /// Others not shown ("and {n} more learners").
    pub more: usize,
}

pub fn xp_between(p: &GameProfile, from: i64, to: i64) -> i64 {
    (from..=to).filter_map(|d| p.xp_log.get(&day_key(d))).map(|x| *x as i64).sum()
}

/// Board candidates: same class code and opted in (`show_on_board`); `you` is always a candidate for
/// your own view (shown as "You" even when not opted in? no: only when opted in).
pub fn board(profiles: &[&GameProfile], class_code: &str, you: &str, tab: BoardTab, today: i64) -> BoardView {
    let mut entries: Vec<BoardEntry> = profiles
        .iter()
        .filter(|p| p.class_code == class_code && p.settings.show_on_board)
        .map(|p| {
            let week = xp_between(p, today - 6, today);
            let last = xp_between(p, today - 13, today - 7);
            let value = match tab {
                BoardTab::ThisWeek => week,
                BoardTab::Stars => p.levels.values().map(|r| r.best_stars as i64).sum(),
                BoardTab::MostImproved => week - last,
            };
            BoardEntry { profile_id: p.id.clone(), nickname: p.nickname.clone(), value, you: p.id == you }
        })
        .filter(|e| tab != BoardTab::MostImproved || e.value > 0)
        .collect();
    entries.sort_by(|a, b| b.value.cmp(&a.value).then(a.nickname.cmp(&b.nickname)));
    let mut view = BoardView::default();
    for (i, e) in entries.into_iter().enumerate() {
        if i < 10 {
            view.top.push((i + 1, e));
        } else if e.you {
            view.you = Some((i + 1, e));
        } else {
            view.more += 1;
        }
    }
    view
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::{BestRecord, LevelRecord, ProfileSettings, ReviewDay};
    use crate::review::ReviewCard;

    fn prof(id: &str, nick: &str) -> GameProfile {
        let mut p = GameProfile::new(id, nick, 20000);
        p.class_code = "7B".into();
        p
    }

    #[test]
    fn csv_headers_exact() {
        assert_eq!(class_csv(&[], &|_| LevelCsvInfo::default()).trim_end(), CLASS_CSV_HEADER);
        assert_eq!(CLASS_CSV_HEADER.split(',').count(), 21);
        assert_eq!(summary_csv(&[]).trim_end(), SUMMARY_CSV_HEADER);
        assert_eq!(SUMMARY_CSV_HEADER.split(',').count(), 14);
    }

    #[test]
    fn csv_escaping() {
        assert_eq!(csv_field("Ada"), "Ada");
        assert_eq!(csv_field("Ada, the \"great\""), "\"Ada, the \"\"great\"\"\"");
        assert_eq!(csv_field("=1+1"), "'=1+1");
        let mut p = prof("p-1", "Lee, \"Jr\"");
        p.levels.insert(
            "L".into(),
            LevelRecord { best_stars: 2, attempts: 3, seconds_total: 90.0, first_done_day: Some(20405), last_day: Some(20406), best: Some(BestRecord { finished: true, scientist: true, hints_used: 2, ..Default::default() }), ..Default::default() },
        );
        p.first_preds.insert("L/a".into(), true);
        p.first_preds.insert("L/b".into(), false);
        p.first_quiz.insert("L/0".into(), true);
        let csv = class_csv(&[&p], &|_| LevelCsvInfo { world: "w1".into(), title: "One, two".into(), kind: "level".into(), preds_total: 2, quiz_total: 3 });
        let line = csv.lines().nth(1).unwrap();
        assert_eq!(line, "7B,p-1,\"Lee, \"\"Jr\"\"\",w1,L,\"One, two\",level,2,true,true,false,3,2,0,1,2,1,3,1.5,2025-11-13,2025-11-14");
    }

    #[test]
    fn export_strips_settings_and_notes() {
        let mut p = prof("p-1", "Ada");
        p.settings = ProfileSettings { show_on_board: true, ..Default::default() };
        let progress = serde_json::json!({"lessons": {"x": {"completed": true}}, "notes": {"x": "secret"}});
        let e = student_export(&p, &progress, false, 20405);
        assert!(e.game.get("settings").is_none());
        assert!(e.progress.get("notes").is_none());
        assert!(e.notes.is_none());
        assert!(e.profile.show_on_board);
        let e2 = student_export(&p, &progress, true, 20405);
        assert_eq!(e2.notes.as_ref().unwrap()["notes"]["x"], "secret");
        let back = parse_import(&serde_json::to_string(&e).unwrap()).unwrap();
        assert_eq!(back[0].profile.id, "p-1");
        assert_eq!(back[0].game_profile().nickname, "Ada");
        let class = class_export("7B", vec![e2.clone()], 20406);
        assert!(class.students[0].notes.is_none(), "class files never carry notes");
        assert_eq!(parse_import(&serde_json::to_string(&class).unwrap()).unwrap().len(), 1);
        assert!(parse_import(r#"{"format":"x","version":1}"#).is_err());
        assert_eq!(student_export_file_name("Ada L.", 20405), "Ada_L_-2025-11-13.bionet-progress.json");
    }

    #[test]
    fn import_merge_newer_replaces() {
        let p = prof("p-1", "Ada");
        let old = student_export(&p, &serde_json::json!({}), false, 100);
        let newer = student_export(&p, &serde_json::json!({}), false, 101);
        let mut v = vec![];
        assert!(merge_import(&mut v, newer.clone()));
        assert!(!merge_import(&mut v, old.clone()));
        assert_eq!(v[0].exported_day, 101);
        let mut v = vec![old];
        assert!(merge_import(&mut v, newer));
        assert_eq!((v.len(), v[0].exported_day), (1, 101));
    }

    #[test]
    fn board_rules() {
        let today = 1000;
        let mut ps: Vec<GameProfile> = (0..13).map(|i| prof(&format!("p-{i}"), &format!("N{i:02}"))).collect();
        for (i, p) in ps.iter_mut().enumerate() {
            p.settings.show_on_board = true;
            p.xp_log.insert(day_key(today - 1), 10 * i as u32);
            p.xp_log.insert(day_key(today - 8), 50);
        }
        ps[3].settings.show_on_board = false;
        ps[4].class_code = "8A".into();
        let refs: Vec<&GameProfile> = ps.iter().collect();
        let v = board(&refs, "7B", "p-0", BoardTab::ThisWeek, today);
        assert_eq!(v.top.len(), 10);
        assert_eq!(v.top[0].1.nickname, "N12");
        assert_eq!(v.you.as_ref().unwrap().1.nickname, "N00");
        assert_eq!(v.you.as_ref().unwrap().0, 11);
        assert_eq!(v.more, 0);
        let imp = board(&refs, "7B", "p-0", BoardTab::MostImproved, today);
        assert!(imp.top.iter().all(|(_, e)| e.value > 0), "only positive improvements");
        assert_eq!(imp.top.len(), 7, "60..120 minus 50 is positive for N06..N12");
    }

    #[test]
    fn summary_and_misconceptions() {
        let mut p = prof("p-1", "Ada");
        p.levels.insert("boss".into(), LevelRecord { best_stars: 2, best: Some(BestRecord { hints_used: 3, ..Default::default() }), last_day: Some(20400), ..Default::default() });
        p.levels.insert("l".into(), LevelRecord { best_stars: 1, best: Some(BestRecord { hints_used: 1, ..Default::default() }), ..Default::default() });
        p.review_log.insert(day_key(20400), ReviewDay { right: 3, answered: 4 });
        p.review_log.insert(day_key(20300), ReviewDay { right: 9, answered: 9 });
        p.review.insert("myth:l".into(), ReviewCard { level: 1, ..Default::default() });
        p.review.insert("myth:m".into(), ReviewCard { level: 3, ..Default::default() });
        let bosses = ["boss".to_string()].into_iter().collect();
        let s = summarize(&p, 500, "Spike Starter", &bosses, 20405, &Default::default());
        assert_eq!((s.levels_done, s.stars, s.bosses), (2, 3, 1));
        assert_eq!((s.review_right_30d, s.review_answered_30d), (3, 4));
        assert_eq!(s.open_misconceptions, 1);
        assert_eq!(s.hints_per_level, 2.0);
        assert_eq!(s.last_active, Some(20400));
        let line = summary_csv(&[s]);
        assert!(line.lines().nth(1).unwrap().starts_with("7B,p-1,Ada,500,Spike Starter,2,3,1,0,0,3,4,1,"));
        let q = prof("p-2", "Bo");
        let mut q2 = q.clone();
        q2.review.insert("myth:l".into(), ReviewCard::default());
        assert_eq!(misconception_counts(&[&p, &q2]), vec![("l".to_string(), 2)]);
    }
}
