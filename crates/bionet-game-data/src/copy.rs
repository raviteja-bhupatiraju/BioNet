//! Learner-facing texts produced by the game logic (banners, streak messages, criteria). The app's
//! `game::copy` re-exports these and adds its UI strings; both are checked by `copy_lint`.
//! Plain words, "you" voice, short sentences (plan section 1.2). No symbol glyphs.

pub const STREAK_STARTED: &str = "Streak started! Come back tomorrow to keep it going.";
pub const STREAK_GREW: &str = "{n}-day streak. A little every day beats a lot once.";
pub const STREAK_SAVED: &str = "Streak saved: {n} days. A freeze covered {k} missed days.";
pub const STREAK_SAVED_ONE: &str = "Streak saved: {n} days. A freeze covered 1 missed day.";
pub const STREAK_RESET: &str = "Fresh start. A new streak begins today.";
pub const STREAK_FREEZE: &str = "You earned a freeze. It covers one missed day.";
pub const STREAK_TITLE: &str = "Streak";
pub const RANK_UP_TITLE: &str = "New rank: {rank}";
pub const BADGE_TITLE: &str = "Badge: {title}";
pub const DISCOVERY_TITLE: &str = "New discovery: {title}";
pub const KABOOM_NOTE: &str = "Too big a time step makes this kind of simulation blow up. Cable Coast shows why.";
pub const NEWER_PROFILE: &str = "This profile was saved by a newer BioNet. Progress will not be saved.";

pub const CRIT_FINISHED: &str = "Finished";
pub const CRIT_SCIENTIST: &str = "Scientist: get {k} of {p} predictions right";
pub const CRIT_SCIENTIST_NONE: &str = "Scientist: this level has no predictions";
pub const CRIT_SCIENTIST_ONE: &str = "Scientist: get the prediction right";
pub const CRIT_MASTER: &str = "Master: solve it yourself, at most {h} hints";
pub const CRIT_MASTER_ONE: &str = "Master: solve it yourself, at most 1 hint";
pub const CRIT_MASTER_NONE: &str = "Master: solve it yourself, with no hints";
pub const CRIT_MAX_RUNS: &str = "Pass step {step} in {n} runs or fewer";
pub const CRIT_MAX_TOTAL_RUNS: &str = "Use {n} runs or fewer in total";
pub const CRIT_BONUS: &str = "Win the bonus: {text}";
pub const CAN_STILL_EARN: &str = "This try can still earn {n} stars";
pub const CAN_STILL_EARN_ONE: &str = "This try can still earn 1 star";
pub const HINT_ALLOWANCE: &str = "Master star: {used}/{allowance} hints used";
pub const HINT_OVER: &str = "More hints are fine. This try can still earn {n} stars.";
pub const SHOW_ME_NOTE: &str = "Using the answer is fine. You still finish the level.";

/// `one` when `n == 1`, else `many` with `{n}` filled in (no "(s)" texts, usability P3-25).
pub fn plural(n: u32, one: &str, many: &str) -> String {
    if n == 1 {
        one.to_string()
    } else {
        fill(many, &[("n", &n.to_string())])
    }
}

/// `{name}` placeholders replaced in order.
pub fn fill(t: &str, args: &[(&str, &str)]) -> String {
    let mut s = t.to_string();
    for (k, v) in args {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}

/// Words per sentence (sentence ends at `.`, `!`, `?`); placeholders count as one word.
pub fn sentence_lengths(s: &str) -> Vec<usize> {
    s.split(['.', '!', '?']).map(|x| x.split_whitespace().count()).filter(|n| *n > 0).collect()
}

/// The copy lint of section 1.2: mean <= 12.5 words per sentence, none > 30. Returns failures.
pub fn lint(texts: &[&str]) -> Vec<String> {
    let mut lens = Vec::new();
    let mut fails = Vec::new();
    for t in texts {
        for n in sentence_lengths(t) {
            if n > 30 {
                fails.push(format!("sentence of {n} words in: {t}"));
            }
            lens.push(n);
        }
    }
    if !lens.is_empty() {
        let mean = lens.iter().sum::<usize>() as f64 / lens.len() as f64;
        if mean > 12.5 {
            fails.push(format!("mean sentence length {mean:.1} > 12.5"));
        }
    }
    fails
}

/// Every constant above (for the lint).
pub const ALL: &[&str] = &[
    STREAK_STARTED, STREAK_GREW, STREAK_SAVED, STREAK_RESET, STREAK_FREEZE, STREAK_TITLE, RANK_UP_TITLE, BADGE_TITLE, DISCOVERY_TITLE,
    KABOOM_NOTE, NEWER_PROFILE, CRIT_FINISHED, CRIT_SCIENTIST, CRIT_SCIENTIST_ONE, CRIT_SCIENTIST_NONE, CRIT_MASTER, CRIT_MASTER_ONE, CRIT_MASTER_NONE, STREAK_SAVED_ONE, CRIT_MAX_RUNS, CRIT_MAX_TOTAL_RUNS,
    CRIT_BONUS, CAN_STILL_EARN, CAN_STILL_EARN_ONE, HINT_ALLOWANCE, HINT_OVER, SHOW_ME_NOTE,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_plural_placeholders() {
        assert!(ALL.iter().all(|t| !t.contains("(s)")), "use `plural` instead of (s)");
        assert_eq!(plural(1, "1 hint", "{n} hints"), "1 hint");
        assert_eq!(plural(0, "1 hint", "{n} hints"), "0 hints");
    }

    #[test]
    fn copy_lint() {
        assert_eq!(lint(ALL), Vec::<String>::new());
        let long = "one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty a b c d e f g h i j k.";
        assert_eq!(lint(&[long]).len(), 2);
    }

    #[test]
    fn no_loss_framing() {
        for t in ALL {
            let l = t.to_lowercase();
            assert!(!l.contains("lose") && !l.contains("lost"), "{t}");
        }
    }

    #[test]
    fn fill_placeholders() {
        assert_eq!(fill(STREAK_GREW, &[("n", "3")]), "3-day streak. A little every day beats a lot once.");
    }
}
