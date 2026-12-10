//! Writing-level lint (lessons lane, docs/plans/lessons.md §4; tutorial.md §1.1): learner-facing
//! sentences average at most 12.5 words and none has more than 30.

pub const MEAN_MAX: f64 = 12.5;
pub const LONGEST_MAX: usize = 30;

/// Word counts of the sentences of `text`. A sentence ends at a word ending in `.`, `!`, `?` or
/// `:` (not `...`), at a line break, or at the end of the text (same rule as bionet-lessons-check).
pub fn sentence_lengths(text: &str) -> Vec<usize> {
    let mut lens = Vec::new();
    for para in text.split('\n') {
        let mut cur = 0usize;
        for w in para.split_whitespace() {
            cur += 1;
            if w.ends_with(['.', '!', '?', ':']) && !w.ends_with("...") {
                lens.push(cur);
                cur = 0;
            }
        }
        if cur > 0 {
            lens.push(cur);
        }
    }
    lens
}

/// Like `sentence_lengths`, but line breaks inside a paragraph do not end a sentence (reader prose
/// wraps lines).
pub fn paragraph_sentence_lengths(paragraph: &str) -> Vec<usize> {
    sentence_lengths(&paragraph.split('\n').collect::<Vec<_>>().join(" "))
}

/// (mean, longest, the longest sentence's index) or None for no sentences.
pub fn stats(lens: &[usize]) -> Option<(f64, usize)> {
    if lens.is_empty() {
        return None;
    }
    Some((lens.iter().sum::<usize>() as f64 / lens.len() as f64, *lens.iter().max().unwrap()))
}

/// Error text if the sentences fail the lint.
pub fn lint(what: &str, lens: &[usize], longest_text: impl Fn() -> String) -> Option<String> {
    let (mean, max) = stats(lens)?;
    if mean > MEAN_MAX {
        return Some(format!("{what}: mean sentence length {mean:.1} words (want <= {MEAN_MAX})"));
    }
    if max > LONGEST_MAX {
        return Some(format!("{what}: a sentence has {max} words (want <= {LONGEST_MAX}): {}", longest_text()));
    }
    None
}

/// The first sentence of `text` with more than `LONGEST_MAX` words (for messages).
pub fn longest_sentence(texts: &[String]) -> String {
    for t in texts {
        for para in t.split('\n') {
            let mut cur: Vec<&str> = Vec::new();
            for w in para.split_whitespace() {
                cur.push(w);
                if w.ends_with(['.', '!', '?', ':']) && !w.ends_with("...") {
                    if cur.len() > LONGEST_MAX {
                        return cur.join(" ");
                    }
                    cur.clear();
                }
            }
            if cur.len() > LONGEST_MAX {
                return cur.join(" ");
            }
        }
    }
    String::new()
}

/// Number of words (whitespace-separated tokens).
pub fn words(s: &str) -> usize {
    s.split_whitespace().count()
}

/// Course lesson ids in learner text ("t02_12", "lesson t03_07"); learners see "lesson 2.12" (usability review E 1c).
pub fn lesson_id_refs(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    for i in 0..b.len() {
        if b[i] != b't' || i + 6 > b.len() {
            continue;
        }
        let shape = b[i + 1].is_ascii_digit() && b[i + 2].is_ascii_digit() && b[i + 3] == b'_' && b[i + 4].is_ascii_digit() && b[i + 5].is_ascii_digit();
        let before = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || matches!(b[i - 1], b'_' | b'/' | b'.'));
        let after = i + 6 == b.len() || !(b[i + 6].is_ascii_alphanumeric() || b[i + 6] == b'_');
        if shape && before && after {
            out.push(text[i..i + 6].to_string());
        }
    }
    out
}

/// "lesson 1", "Lesson 4": the extra labs are not numbered for learners (usability review C1).
pub fn lab_number_refs(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    for (i, _) in text.match_indices("esson ") {
        if i == 0 || !matches!(b[i - 1], b'l' | b'L') || (i >= 2 && b[i - 2].is_ascii_alphanumeric()) {
            continue;
        }
        if b.get(i + 6).is_some_and(u8::is_ascii_digit) {
            out.push(text[i - 1..i + 7].to_string());
        }
    }
    out
}

/// Code names of the integrate-and-fire neuron and the plain words that must come with them (usability review C11).
pub const CODE_NAMES: [(&str, &[&str]); 7] = [
    ("t_ref", &["refractory"]),
    ("v_reset", &["reset"]),
    ("v_th", &["threshold"]),
    ("v_rest", &["rest", "resting"]),
    ("i_e", &["current", "push"]),
    ("c_m", &["capacitance"]),
    ("tau_m", &["time constant"]),
];

/// Whole-word match (letters, digits and '_' are word characters); `hay` must be lower case.
pub fn has_word(hay: &str, w: &str) -> bool {
    let b = hay.as_bytes();
    hay.match_indices(w).any(|(i, _)| {
        let j = i + w.len();
        let before = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
        let after = j >= b.len() || !(b[j].is_ascii_alphanumeric() || b[j] == b'_');
        before && after
    })
}

/// Code names in `text` without their plain name in the same text.
pub fn bare_code_names(text: &str) -> Vec<&'static str> {
    let low = text.to_lowercase();
    CODE_NAMES.iter().filter(|(c, plain)| has_word(&low, c) && !plain.iter().any(|p| has_word(&low, p))).map(|(c, _)| *c).collect()
}

/// A prediction explanation that starts by agreeing ("Right.", "Yes!") whatever the learner chose (usability review C2).
pub fn presumes_right(explanation: &str) -> bool {
    let t = explanation.trim_start();
    ["Right", "Correct", "Yes", "Exactly"].iter().any(|w| t.strip_prefix(w).is_some_and(|r| r.starts_with(['.', '!', ',', ':'])))
}

/// Feedback that assumes the guess was right (usability review C2).
pub fn says_as_you_guessed(text: &str) -> bool {
    let l = text.to_lowercase();
    ["as you guessed", "as you predicted", "as you expected"].iter().any(|p| l.contains(p))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lengths() {
        assert_eq!(sentence_lengths("One two. Three four five!\nSix"), vec![2, 3, 1]);
        assert_eq!(sentence_lengths("Wait... and see."), vec![3]);
        assert_eq!(paragraph_sentence_lengths("One two\nthree."), vec![3]);
        assert!(lint("x", &[40], String::new).is_some());
        assert!(lint("x", &[10, 12], String::new).is_none());
    }

    #[test]
    fn learner_rule_helpers() {
        assert_eq!(lesson_id_refs("Lesson t03_07 shows it (t07_08)."), vec!["t03_07", "t07_08"]);
        assert!(lesson_id_refs("tutorial/u02/t02_12_poisson_trains and lesson 2.12").is_empty());
        assert_eq!(lab_number_refs("Remember lesson 1: and Lesson 4."), vec!["lesson 1", "Lesson 4"]);
        assert!(lab_number_refs("lesson 2.12 is a course lesson? no: lessons later").len() == 1);
        assert_eq!(bare_code_names("Set i_e to 250 pA."), vec!["i_e"]);
        assert!(bare_code_names("Set the input current (i_e) to 250 pA.").is_empty());
        assert!(bare_code_names("v_rest + I x R").contains(&"v_rest"));
        assert!(presumes_right("Right. Every figure...") && presumes_right("Yes! Because") && !presumes_right("Exactly one, at 7 ms."));
        assert!(says_as_you_guessed("about 40, as you guessed.") && !says_as_you_guessed("about 40."));
    }

}
