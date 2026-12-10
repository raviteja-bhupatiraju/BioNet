//! Per-option feedback (`option_why`, backlog 3): for a choice prediction or a quick-check question, one line per
//! option that names the misconception behind each wrong option. The app shows the line of the picked option after a
//! wrong pick; without it the generic "Not quite" text stays. `validate` checks the shape (L015, L347); the checker
//! crates check the writing with `reveals_answer`.
use crate::{Answer, Lesson, StepBody};

/// The line for option `k`, if there is a non-empty one.
pub fn why_for(option_why: &[String], k: usize) -> Option<&str> {
    option_why.get(k).map(|w| w.trim()).filter(|w| !w.is_empty())
}

/// True when `option_why` has one entry per option, an empty one for the right option and a non-empty one for every
/// other option.
pub fn shape_ok(option_why: &[String], n_options: usize, correct: usize) -> bool {
    option_why.len() == n_options && option_why.iter().enumerate().all(|(k, w)| (k == correct) == w.trim().is_empty())
}

/// One choice question of a lesson: a choice prediction step or a quiz question.
#[derive(Clone, Debug, PartialEq)]
pub struct ChoiceItem<'a> {
    /// "step <id>" or "quiz #<i>".
    pub place: String,
    pub options: &'a [String],
    pub correct: usize,
    pub option_why: &'a [String],
}

/// Every choice prediction step and every quiz question of `lesson`, steps first, in file order.
pub fn choice_items(lesson: &Lesson) -> Vec<ChoiceItem<'_>> {
    let mut v = Vec::new();
    for s in &lesson.steps {
        if let StepBody::Prediction { answer: Answer::Choice { options, correct }, option_why, .. } = &s.body {
            v.push(ChoiceItem { place: format!("step {}", s.id), options, correct: *correct, option_why });
        }
    }
    for (i, q) in lesson.quiz.iter().enumerate() {
        v.push(ChoiceItem { place: format!("quiz #{i}"), options: &q.options, correct: q.correct, option_why: &q.option_why });
    }
    v
}

/// Numbers written in `s`: runs of digits with at most one inner '.', not glued to a letter or '_' ("x3", "V0" and
/// "t_ref" hold none; "e^-2" holds "2"; "0.08" is one number).
pub fn numbers(s: &str) -> Vec<&str> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_alphabetic() || b[i] == b'_' {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
        } else if b[i].is_ascii_digit() {
            let start = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            if i + 1 < b.len() && b[i] == b'.' && b[i + 1].is_ascii_digit() {
                i += 1;
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
            }
            out.push(&s[start..i]);
        } else {
            i += 1;
        }
    }
    out
}

/// True when `why` gives the right option away: it contains the right option's text as whole words (4 or more
/// characters, case ignored, a final full stop dropped) or one of the right option's numbers.
pub fn reveals_answer(why: &str, correct_option: &str) -> bool {
    let c = correct_option.trim().trim_end_matches('.').to_lowercase();
    let w = why.to_lowercase();
    if c.chars().count() >= 4 {
        let wb = w.as_bytes();
        let mut from = 0;
        while let Some(p) = w[from..].find(&c) {
            let i = from + p;
            let j = i + c.len();
            let before = i == 0 || !(wb[i - 1].is_ascii_alphanumeric() || wb[i - 1] == b'.' || wb[i - 1] == b'_');
            let after = j >= wb.len() || !wb[j].is_ascii_alphanumeric();
            if before && after {
                return true;
            }
            from = i + w[i..].chars().next().map_or(1, char::len_utf8);
        }
    }
    let nw = numbers(why);
    numbers(correct_option).iter().any(|n| nw.contains(n))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_reveals() {
        assert_eq!(numbers("e^-2, about 13.5 percent"), vec!["2", "13.5"]);
        assert_eq!(numbers("x3 and V0 and t_ref at 0.08 mV"), vec!["0.08"]);
        assert!(reveals_answer("It is 500 Hz.", "500 Hz"));
        assert!(!reveals_answer("50 Hz is too low.", "500 Hz"));
        assert!(!reveals_answer("80 megaohms is 0.08 mV per pA.", "8 mV"));
        assert!(reveals_answer("This one is Inhibitory, as you see.", "inhibitory"));
        assert!(!reveals_answer("Layer I is the thin top layer.", "IV"));
        assert!(!reveals_answer("It weakens.", "weak"));
        assert!(reveals_answer("Strength can only weaken.", "weaken"));
        assert!(!reveals_answer("The ring pushes r3 down.", "A small spot on x3"));
    }

    #[test]
    fn why_for_and_shape() {
        let w = vec!["a".to_string(), " ".to_string(), "c".to_string()];
        assert_eq!(why_for(&w, 0), Some("a"));
        assert_eq!(why_for(&w, 1), None);
        assert_eq!(why_for(&w, 7), None);
        assert!(shape_ok(&w, 3, 1));
        assert!(!shape_ok(&w, 3, 0));
        assert!(!shape_ok(&w[..2], 3, 1));
        assert!(!shape_ok(&["a".to_string(), "b".to_string(), "c".to_string()], 3, 1));
    }
}
