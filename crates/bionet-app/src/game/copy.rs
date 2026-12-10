//! Every learner-facing Rust string of the game layer (plan section 1.2), in one place for the lint.
//! Texts made by the game logic (banners, criteria, streaks) live in `bionet_game_data::copy`.
pub use bionet_game_data::copy::*;

pub const PLAY: &str = "Play";
pub const PLAY_TIP: &str = "Open the world map. Each world is one unit of the course, from single neurons to dynamics.";
pub const BACK_TO_LAB: &str = "Close map";
pub const BACK_TO_MAP: &str = "Back to the map";
pub const DAILY_PRACTICE: &str = "Daily practice ({n})";
pub const ALL_CAUGHT_UP: &str = "All caught up for today";
pub const BADGES_N: &str = "Badges {n}/{m}";
pub const TEACHER: &str = "Teacher";
pub const MORE: &str = "More";
pub const MORE_TIP: &str = "Profile and teacher view";
pub const REFERENCE: &str = "Lesson reading";
pub const REFERENCE_PP: &str = "Read the lesson page";
pub const REFERENCE_P: &str = "Open lesson reading";
pub const UNIT_N: &str = "UNIT {n}";
pub const TEXTBOOK_PP: &str = "Optional textbook reading: pp. {a}\u{2013}{b}";
pub const STARS_OF: &str = "{a}/{b} stars";
pub const UP_NEXT: &str = "UP NEXT";
pub const COMING_SOON: &str = "Coming soon";
pub const NEEDS_ENGINE: &str = "Needs the full engine";
pub const CLASS_HERE: &str = "Your class is here";
pub const LEVEL_K: &str = "LEVEL {k} \u{b7} {world}";
pub const LESSON_K: &str = "LESSON {k} \u{b7} {world}";
pub const BOSS: &str = "BOSS";
pub const LAB: &str = "EXTRA LAB";
pub const MINI_GAME: &str = "MINI-GAME";
pub const ABOUT_MIN: &str = "about {n} min";
pub const YOU_WILL_LEARN: &str = "You will learn:";
pub const BEST_LINE: &str = "Best: {s} of 3 stars \u{b7} {tries} \u{b7} {time}";
pub const TRY_ONE: &str = "1 try";
pub const TRIES_N: &str = "{n} tries";
pub const UNDER_A_MINUTE: &str = "under a minute";
pub const MINUTES_N: &str = "{n} min";
pub const NOT_PLAYED: &str = "Not played yet.";
pub const SUGGEST_FIRST: &str = "We suggest finishing {x} first.";
pub const PLAY_ANYWAY: &str = "Play anyway";
pub const GO_TO: &str = "Go to {x}";
pub const PLAY_BTN: &str = "Play";
pub const PLAY_AGAIN: &str = "Play again";
pub const TIME_TRIAL: &str = "Time Trial";
pub const FIGURE_HEAD: &str = "Figure {id}";
pub const TIME_TRIAL_TARGETS: &str = "{step}: gold {g} s, silver {s} s, bronze {b} s.";
pub const TIME_TRIAL_NOTE: &str = "Optional. Solve it without hints or answers to earn a medal.";
pub const TIME_TRIAL_BEST: &str = "Your best: {t} s";
pub const SPOT_THE_SLIP: &str = "Spot the slip";
pub const COMING_SOON_CARD: &str = "This level arrives in a later update.";
pub const NEEDS_JULIA_CARD: &str = "This level's experiments need BioNet's full engine, which is not running on this computer. You can still read the lesson and play its widgets.";
pub const OPEN_REFERENCE: &str = "Open lesson reading";
pub const LEVEL_MISSING: &str = "This level is not in this version of BioNet yet.";
pub const NO_SUCH_PROFILE: &str = "There is no profile called {id} on this computer.";
pub const BONUS_MEDALS: &str = "Bonus medals";
pub const CELEBRATE_BOSS: &str = "BOSS DEFEATED!";
pub const CELEBRATE_SUMMIT: &str = "YOU REACHED THE SUMMIT!";
pub const CELEBRATE_LESSON: &str = "LESSON COMPLETE!";
pub const CELEBRATE_LAB: &str = "EXTRA LAB COMPLETE!";
pub const BACK_TO_LESSONS: &str = "Back to lessons";
pub const XP_PLUS: &str = "+{n} XP";
pub const NEW_BADGE: &str = "New badge: {t}";
pub const MORE_BADGES: &str = "+{n} more";
pub const UNLOCKED: &str = "Unlocked on the map: {t}";
pub const RANK_TO_NEXT: &str = "{n} XP to {next}";
pub const TOP_RANK: &str = "You hold the top rank.";
pub const LEVEL_STRIP: &str = "Level {k}";
pub const LESSON_STRIP: &str = "Lesson {k}";
pub const WORLD_CLEARED: &str = "World cleared!";

pub const WHO_IS_PLAYING: &str = "Make your first neuron fire";
pub const NICKNAME: &str = "Nickname (optional)";
/// Hint of the empty nickname field (an empty name becomes this name, `clean_nickname`).
pub const NICKNAME_HINT: &str = "Player 1";
pub const AVATAR: &str = "Avatar";
pub const CLASS_CODE: &str = "Class code (optional)";
pub const START: &str = "Start learning";
pub const SKIP: &str = "Continue without a name";
pub const SHARED_PC: &str = "Anyone on this computer can open this profile.";
pub const SWITCH_PROFILE: &str = "Switch profile";
pub const NEW_PROFILE: &str = "New profile";
pub const REMOVE_PROFILE: &str = "Remove";
pub const REMOVE_CONFIRM: &str = "Remove {name} and all their progress from this computer?";
pub const CANCEL: &str = "Cancel";
pub const PROFILE: &str = "Profile";
pub const XP: &str = "XP";
pub const SKILLS: &str = "Skills";
pub const YOU_LEARNED_ABOUT: &str = "You learned about {t}";
pub const EXPORT_MY_PROGRESS: &str = "Export my progress";
pub const INCLUDE_NOTES: &str = "Include my notes and reflections";
pub const EXPORTED_TO: &str = "Saved your progress file to {path}.";
pub const EXPORT_FAILED: &str = "The file could not be saved: {e}";
pub const SHOW_ON_BOARD: &str = "Show my nickname on the class board";
pub const TOTALS: &str = "{s} stars \u{b7} {l} levels \u{b7} {b} bosses \u{b7} {g} badges \u{b7} best streak {k}";
pub const CODEX: &str = "Collection";
pub const BADGES: &str = "Badges";
pub const DISCOVERIES: &str = "Discoveries";
pub const FIGURE_ALBUM: &str = "Figure Album";
pub const HIDDEN_BADGE: &str = "???";
pub const EARNED_ON: &str = "Earned {d}";
pub const CODEX_COUNTS: &str = "{g} words \u{b7} {e} equations \u{b7} {t} tables \u{b7} {s} textbook slips found \u{b7} {r} further-reading cards";
pub const FIGURES_EMPTY: &str = "Figures you view or reproduce in Lesson reading appear here.";
pub const BOARD: &str = "Class board";
pub const THIS_WEEK: &str = "This week";
pub const STARS: &str = "Stars";
pub const MOST_IMPROVED: &str = "Most improved";
pub const BOARD_NOTE: &str = "Everyone learns at their own speed. The board is just for fun.";
pub const BOARD_MORE: &str = "and {n} more learners";
pub const BOARD_OFF: &str = "Your teacher has not turned on the class board.";
pub const YOU: &str = "You";

pub const QUESTION_I_OF_N: &str = "Question {i} of {n} \u{b7} from \u{201c}{t}\u{201d}";
pub const RIGHT_YES: &str = "Yes! {why}";
pub const NOT_QUITE: &str = "Not quite. Think about it and try another answer.";
pub const NEXT_QUESTION: &str = "Next question";
pub const END_RIGHT: &str = "{r} of {n} right the first time";
pub const END_NOTE: &str = "Questions you missed come back tomorrow. That is how memories are built.";
pub const DONE: &str = "Done";
pub const DAILY_EXPERIMENT: &str = "Daily experiment: {goal}";
pub const TRY_IT: &str = "Try it";
pub const HERE_IS_WHY: &str = "Here is the idea: {why}";
pub const NOT_QUITE_WHY: &str = "Not quite. {why}";
pub const TRY_ANOTHER: &str = "Try another answer.";
pub const MAP_LEGEND: &str = "Crown: boss \u{b7} Diamond: extra lab \u{b7} Square: mini-game \u{b7} Dotted ring: try an earlier level first";
pub const MG_PREFIX: &str = "Mini-game: {t}";
pub const DAILY_EXPERIMENT_ONLY: &str = "Daily practice: today's experiment";
pub const FIG_MATCHED: &str = "Matched the published curve";
pub const FIG_VIEWED: &str = "Viewed";
pub const XP_TIP: &str = "XP means experience points. You earn them by finishing levels, predicting and reviewing.";
pub const RANK_TIP: &str = "Your rank. Earn XP to reach the next one.";

pub const CHECK: &str = "Check";
pub const SHOW_ME: &str = "Show me";
pub const CLOSE: &str = "Close";
pub const MG_RIGHT: &str = "Right! You solved it.";
pub const MG_SOME_WRONG: &str = "Some cards are not in place yet. Move them and check again.";
pub const MG_PLACE_OK: &str = "In place";
pub const MG_PLACE_WRONG: &str = "Not here";
pub const MG_FAR: &str = "Far";
pub const MG_CLOSE: &str = "Near";
pub const MG_BULLSEYE: &str = "Bullseye";
pub const MG_FIND: &str = "Find: {t}";
pub const MG_ESTIMATE: &str = "Your estimate: {v} {u}";
pub const MG_MOVE_UP: &str = "Move up";
pub const MG_MOVE_DOWN: &str = "Move down";

pub const TEACHER_VIEW: &str = "Teacher view";
pub const PIN_SET: &str = "Choose a PIN of 4 to 8 digits.";
pub const PIN_ENTER: &str = "Enter the teacher PIN.";
pub const PIN_NOTE: &str = "This PIN keeps students out of teacher settings by accident. It is not strong security.";
pub const PIN_WRONG: &str = "That PIN is not right.";
pub const UNLOCK: &str = "Unlock";
pub const CLASS_TAB: &str = "Class";
pub const MISCONCEPTIONS_TAB: &str = "Misconceptions";
pub const EXPORT_TAB: &str = "Export / import";
pub const SETTINGS_TAB: &str = "Class settings";
pub const EXPORT_CLASS_CSV: &str = "Export class CSV";
pub const EXPORT_SUMMARY_CSV: &str = "Export summary CSV";
pub const EXPORT_CLASS_JSON: &str = "Export class JSON";
pub const REMOVE_IMPORTED: &str = "Remove imported";
pub const IMPORTED_N: &str = "Imported {n} student files.";
pub const IMPORTED_ONE: &str = "Imported 1 student file.";
pub const IMPORTED_CHIP: &str = "imported";
pub const CLASS_FILTER: &str = "Class code";
pub const GAME_FEATURES: &str = "Game features";
pub const GF_ON: &str = "On";
pub const GF_OFF: &str = "Off";
pub const GF_CHOICE: &str = "Student's choice";
pub const BOARD_SETTING: &str = "Class board";
pub const STREAKS_SETTING: &str = "Streaks";
pub const TIME_TRIALS_SETTING: &str = "Time Trials";
pub const HIGHLIGHT_WORLD: &str = "Highlight world";
pub const NONE: &str = "None";
pub const DAILY_SIZE: &str = "Daily practice size";
pub const MISC_EMPTY: &str = "No open misconceptions. Nice work, class.";
pub const CLASS_EXPORTED_TO: &str = "Saved the class file to {path}.";
pub const NO_STUDENTS: &str = "No student profiles yet. Import student files on the Export / import tab.";
pub const EXPORT_FOLDER: &str = "Exports are saved in:";
pub const CHANGE_FOLDER: &str = "Change folder\u{2026}";
pub const CHOOSE_FILES: &str = "Choose student files\u{2026}";
pub const PICK_FOLDER_TITLE: &str = "Choose a folder";
pub const PICK_FILES_TITLE: &str = "Choose student files";
pub const UP_FOLDER: &str = "Up one folder";
pub const USE_THIS_FOLDER: &str = "Use this folder";
pub const IMPORT_SELECTED: &str = "Import selected";
pub const IMPORT_WHOLE_FOLDER: &str = "Import all files here";
pub const NO_STUDENT_FILES: &str = "No student files in this folder.";
pub const NO_FOLDER: &str = "(no folder)";
pub const REFLECTION_OPTIONAL: &str = "The debrief is optional.";
pub const SKIP_IT: &str = "Skip it";
pub const REFLECTION_SKIPPED: &str = "(skipped)";
pub const SUGGESTED_LATER: &str = "suggested later";
pub const MISC_ROW: &str = "{n} students still hold this idea";
pub const MISC_ROW_ONE: &str = "1 student still holds this idea";

/// Every constant of this file (the lint and the glyph test read them).
pub const UI: &[&str] = &[
    PLAY, PLAY_TIP, BACK_TO_LAB, BACK_TO_MAP, DAILY_PRACTICE, ALL_CAUGHT_UP, BADGES_N, TEACHER, REFERENCE, REFERENCE_PP, REFERENCE_P, UNIT_N, TEXTBOOK_PP,
    STARS_OF, UP_NEXT, TRY_ONE, TRIES_N, UNDER_A_MINUTE, MINUTES_N, IMPORTED_ONE, MISC_ROW_ONE, MORE, MORE_TIP, COMING_SOON, NEEDS_ENGINE, CLASS_HERE, LEVEL_K, BOSS, LAB, MINI_GAME, ABOUT_MIN, YOU_WILL_LEARN, BEST_LINE, NOT_PLAYED,
    SUGGEST_FIRST, PLAY_ANYWAY, GO_TO, PLAY_BTN, PLAY_AGAIN, TIME_TRIAL, FIGURE_HEAD, TIME_TRIAL_TARGETS, TIME_TRIAL_NOTE, TIME_TRIAL_BEST, SPOT_THE_SLIP, COMING_SOON_CARD, NEEDS_JULIA_CARD, OPEN_REFERENCE,
    LEVEL_MISSING, NO_SUCH_PROFILE, BONUS_MEDALS, CELEBRATE_BOSS, CELEBRATE_SUMMIT, CELEBRATE_LESSON, BACK_TO_LESSONS, XP_PLUS, NEW_BADGE,
    MORE_BADGES, UNLOCKED, RANK_TO_NEXT, TOP_RANK, LEVEL_STRIP, WORLD_CLEARED, WHO_IS_PLAYING, NICKNAME, NICKNAME_HINT, AVATAR, CLASS_CODE, START, SKIP,
    SHARED_PC, SWITCH_PROFILE, NEW_PROFILE, REMOVE_PROFILE, REMOVE_CONFIRM, CANCEL, PROFILE, XP, SKILLS, YOU_LEARNED_ABOUT, EXPORT_MY_PROGRESS,
    INCLUDE_NOTES, EXPORTED_TO, EXPORT_FAILED, SHOW_ON_BOARD, TOTALS, CODEX, BADGES, DISCOVERIES, FIGURE_ALBUM, HIDDEN_BADGE, EARNED_ON,
    CODEX_COUNTS, FIGURES_EMPTY, BOARD, THIS_WEEK, STARS, MOST_IMPROVED, BOARD_NOTE, BOARD_MORE, BOARD_OFF, YOU, QUESTION_I_OF_N, RIGHT_YES,
    NOT_QUITE, NEXT_QUESTION, END_RIGHT, END_NOTE, DONE, DAILY_EXPERIMENT, TRY_IT, CHECK, SHOW_ME, CLOSE, MG_RIGHT, MG_SOME_WRONG,
    MG_PLACE_OK, MG_PLACE_WRONG, MG_FAR, MG_CLOSE, MG_BULLSEYE, MG_FIND, MG_ESTIMATE, MG_MOVE_UP, MG_MOVE_DOWN, TEACHER_VIEW, PIN_SET,
    PIN_ENTER, PIN_NOTE, PIN_WRONG, UNLOCK, CLASS_TAB, MISCONCEPTIONS_TAB, EXPORT_TAB, SETTINGS_TAB, EXPORT_CLASS_CSV, EXPORT_SUMMARY_CSV,
    EXPORT_CLASS_JSON, REMOVE_IMPORTED, IMPORTED_N, IMPORTED_CHIP, CLASS_FILTER, GAME_FEATURES, GF_ON, GF_OFF,
    GF_CHOICE, BOARD_SETTING, STREAKS_SETTING, TIME_TRIALS_SETTING, HIGHLIGHT_WORLD, NONE, DAILY_SIZE, MISC_EMPTY, MISC_ROW,
    CLASS_EXPORTED_TO, NO_STUDENTS, EXPORT_FOLDER, CHANGE_FOLDER, CHOOSE_FILES, PICK_FOLDER_TITLE, PICK_FILES_TITLE, UP_FOLDER, USE_THIS_FOLDER,
    IMPORT_SELECTED, IMPORT_WHOLE_FOLDER, NO_STUDENT_FILES, NO_FOLDER, REFLECTION_OPTIONAL, SKIP_IT, REFLECTION_SKIPPED, SUGGESTED_LATER,
    LESSON_K, LESSON_STRIP, HERE_IS_WHY, MAP_LEGEND, MG_PREFIX, DAILY_EXPERIMENT_ONLY, FIG_MATCHED, FIG_VIEWED, XP_TIP, RANK_TIP,
    NOT_QUITE_WHY, TRY_ANOTHER, CELEBRATE_LAB,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_lint() {
        let mut all: Vec<&str> = UI.to_vec();
        all.extend_from_slice(bionet_game_data::copy::ALL);
        assert_eq!(lint(&all), Vec::<String>::new());
    }

    #[test]
    fn no_loss_framing_or_countdowns() {
        for t in UI {
            let l = t.to_lowercase();
            let words: Vec<&str> = l.split(|c: char| !c.is_alphabetic()).collect();
            for bad in ["lose", "lost", "hurry"] {
                assert!(!words.contains(&bad), "{t}");
            }
            for bad in ["only today", "last chance"] {
                assert!(!l.contains(bad), "{t}");
            }
        }
    }

    #[test]
    fn no_plural_placeholders() {
        for t in UI {
            assert!(!t.contains("(s)"), "{t}: use `plural`");
        }
        assert_eq!(plural(1, IMPORTED_ONE, IMPORTED_N), "Imported 1 student file.");
        assert_eq!(plural(3, MISC_ROW_ONE, MISC_ROW), "3 students still hold this idea");
    }

    #[test]
    fn learn_texts_kept() {
        assert_eq!(CELEBRATE_LESSON, "LESSON COMPLETE!");
        assert_eq!(BACK_TO_LESSONS, "Back to lessons");
    }
}
