//! The Reference tab: the book-companion reader (tutorial §10.4; game G-D9 names it "Reference").
pub mod parse;
pub mod view;

pub use parse::{parse, Doc, Inline, Node};
pub use view::{reference_ui, ReaderCtx};

/// Split `text` into segments, linking the first use per section of each glossary term or alias (whole words,
/// case-insensitive). `names` = (lower-case name, term index), longest first; `used` = term indices already linked.
pub fn autolink(text: &str, names: &[(String, usize)], used: &mut std::collections::BTreeSet<usize>) -> Vec<(String, Option<usize>)> {
    let lower = text.to_lowercase();
    // lowercase may change byte lengths for non-ASCII; fall back to no links then
    if lower.len() != text.len() {
        return vec![(text.to_string(), None)];
    }
    let b = lower.as_bytes();
    let is_word = |c: u8| c.is_ascii_alphanumeric() || c == b'-' || c >= 0x80;
    let mut out = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < b.len() {
        if i == 0 || !is_word(b[i - 1]) {
            let hit = names.iter().find(|(n, idx)| {
                !used.contains(idx) && lower[i..].starts_with(n.as_str()) && (i + n.len() == b.len() || !is_word(b[i + n.len()]))
            });
            if let Some((n, idx)) = hit {
                if start < i {
                    out.push((text[start..i].to_string(), None));
                }
                out.push((text[i..i + n.len()].to_string(), Some(*idx)));
                used.insert(*idx);
                i += n.len();
                start = i;
                continue;
            }
        }
        i += 1;
    }
    if start < text.len() {
        out.push((text[start..].to_string(), None));
    }
    out
}

/// (name, index) pairs of a glossary, longest name first.
pub fn link_names(g: &super::data::Glossary) -> Vec<(String, usize)> {
    let mut v: Vec<(String, usize)> = g.names().into_iter().filter(|(n, _)| n.len() >= 3).collect();
    v.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then(a.0.cmp(&b.0)));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn first_use_per_section_whole_words() {
        let names = vec![("time constant".to_string(), 1), ("spike".to_string(), 0)];
        let mut used = BTreeSet::new();
        let s = autolink("A spike, then spikes and another spike. The time constant matters.", &names, &mut used);
        let linked: Vec<&str> = s.iter().filter(|(_, l)| l.is_some()).map(|(t, _)| t.as_str()).collect();
        assert_eq!(linked, vec!["spike", "time constant"]);
        assert_eq!(s.iter().map(|(t, _)| t.as_str()).collect::<String>(), "A spike, then spikes and another spike. The time constant matters.");
        // same section: no second link
        let s2 = autolink("spike again", &names, &mut used);
        assert!(s2.iter().all(|(_, l)| l.is_none()));
        // case-insensitive
        let mut u2 = BTreeSet::new();
        assert_eq!(autolink("Spike!", &names, &mut u2)[0], ("Spike".to_string(), Some(0)));
    }
}
