//! Glossary view of the course map (tutorial §10.7): search, term list, expanded card with links.
use super::{math, TutAction, TutorialState};
use crate::theme;
use crate::widgets::{self, Kind};
use egui::{RichText, Ui};

pub fn glossary_view(ui: &mut Ui, st: &mut TutorialState) -> Vec<TutAction> {
    let mut out = Vec::new();
    let t = theme::tokens(ui.ctx());
    ui.label(theme::muted(format!("{} key words of the course, explained in plain language.", st.data.glossary.terms.len()), &t));
    let mut terms: Vec<usize> = (0..st.data.glossary.terms.len()).collect();
    terms.sort_by_key(|i| st.data.glossary.terms[*i].term.to_lowercase());
    let open = st.glossary_open.clone().map(|s| s.to_lowercase());
    for i in terms {
        let g = st.data.glossary.terms[i].clone();
        let is_open = open.as_deref() == Some(g.term.to_lowercase().as_str()) || g.aliases.iter().any(|a| Some(a.to_lowercase().as_str()) == open.as_deref());
        let r = ui.horizontal(|ui| {
            if let Some(s) = &g.symbol {
                math::math_ui(ui, s, 13.0, t.text);
            }
            let txt = RichText::new(&g.term).size(13.5).family(if is_open { theme::bold() } else { egui::FontFamily::Proportional });
            ui.add(egui::Label::new(txt).sense(egui::Sense::click()).selectable(false))
        });
        if r.inner.clicked() {
            st.glossary_open = if is_open { None } else { Some(g.term.clone()) };
            if !is_open {
                out.push(TutAction::Out(super::TutorialOut::GlossaryOpened { term: g.term.clone() }));
            }
        }
        if is_open {
            if !is_open_scrolled(ui, &g.term) {
                r.response.scroll_to_me(Some(egui::Align::Center));
            }
            widgets::card(ui, |ui| {
                ui.add(egui::Label::new(RichText::new(&g.short).size(14.0)).wrap());
                if let Some(l) = &g.long {
                    ui.add(egui::Label::new(theme::muted(l, &t)).wrap());
                }
                if let Some(u) = &g.unit {
                    ui.label(theme::muted(format!("Unit: {u}"), &t));
                }
                if !g.aliases.is_empty() {
                    ui.label(theme::muted(format!("Also called: {}", g.aliases.join(", ")), &t));
                }
                if !g.pages.is_empty() {
                    let p: Vec<String> = g.pages.iter().map(|p| p.to_string()).collect();
                    ui.label(theme::muted(format!("Textbook page: {}", p.join(", ")), &t));
                }
                ui.horizontal_wrapped(|ui| {
                    for l in &g.lessons {
                        let title = st.data.manifest.lesson(l).map_or(l.clone(), |(_, x)| x.title.clone());
                        if widgets::button_small(ui, Kind::Ghost, Some(crate::icons::Icon::Lesson), &title, true).clicked() {
                            out.push(TutAction::OpenLesson { id: l.clone(), step: None, from_map: true });
                        }
                    }
                    for s in &g.see {
                        if widgets::button_small(ui, Kind::Ghost, None, &format!("See: {s}"), true).clicked() {
                            out.push(TutAction::Glossary(s.clone()));
                        }
                    }
                });
            });
        }
    }
    out
}

/// Scroll to the opened term only once (remembered in egui memory per term).
fn is_open_scrolled(ui: &mut Ui, term: &str) -> bool {
    let id = egui::Id::unique(("glossary_scrolled", term));
    let done = ui.ctx().data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    if !done {
        ui.ctx().data_mut(|d| d.insert_temp(id, true));
    }
    done
}

/// Glossary entries for hover text outside the reader (usability review E, section 3): (lower-case names of 3 or more
/// characters, longest first; term; short definition). Filled once from the course data by `TutorialState::with_data`.
static HOVER: std::sync::OnceLock<Vec<(Vec<String>, String, String)>> = std::sync::OnceLock::new();

/// Make the glossary available to `terms_in` (first non-empty glossary wins; later calls are ignored).
pub fn publish(g: &super::data::Glossary) {
    if g.terms.is_empty() {
        return;
    }
    let _ = HOVER.set(hover_list(g));
}

/// Names that start with a capital (part names such as "One spike", "Steady beat") match only as written, so the
/// plain words "one spike" don't chip the shelf part; other names match in any case.
fn as_matched(name: &str) -> String {
    if name.starts_with(char::is_uppercase) { name.to_string() } else { name.to_lowercase() }
}

pub fn hover_list(g: &super::data::Glossary) -> Vec<(Vec<String>, String, String)> {
    g.terms
        .iter()
        .map(|t| {
            let mut names: Vec<String> = std::iter::once(&t.term).chain(&t.aliases).map(|s| as_matched(s)).filter(|s| s.chars().count() >= 3).collect();
            names.sort_by_key(|n| std::cmp::Reverse(n.len()));
            (names, t.term.clone(), t.short.clone())
        })
        .collect()
}

/// Up to `max` glossary terms named in `text` (whole words, case-insensitive), in order of first use: (word, short).
/// The word is the one the text uses ("firing line", not "threshold"), unless that is just a form of the term
/// ("spikes") or the term is a part's name ("One spike").
pub fn terms_in(text: &str, max: usize) -> Vec<(String, String)> {
    terms_in_list(HOVER.get().map(|v| v.as_slice()).unwrap_or(&[]), text, max)
}

pub fn terms_in_list(list: &[(Vec<String>, String, String)], text: &str, max: usize) -> Vec<(String, String)> {
    let low = text.to_lowercase();
    let mut hits: Vec<(usize, &String, &String, &String)> = list
        .iter()
        .filter_map(|(names, term, short)| names.iter().filter_map(|n| find_word(if n.starts_with(char::is_uppercase) { text } else { &low }, n).map(|p| (p, n))).min_by_key(|h| h.0).map(|(p, n)| (p, n, term, short)))
        .collect();
    hits.sort_by_key(|h| h.0);
    hits.into_iter().take(max).map(|(_, n, t, s)| (shown_word(n, t), s.clone())).collect()
}

fn shown_word(name: &str, term: &str) -> String {
    if term.starts_with(char::is_uppercase) || name.starts_with(&term.to_lowercase()) { term.to_string() } else { name.to_string() }
}

/// Byte offset of the first whole-word occurrence of `needle` in `hay`.
fn find_word(hay: &str, needle: &str) -> Option<usize> {
    let mut from = 0;
    while let Some(i) = hay[from..].find(needle) {
        let a = from + i;
        let b = a + needle.len();
        let before = hay[..a].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
        let after = hay[b..].chars().next().is_none_or(|c| !c.is_alphanumeric());
        if before && after {
            return Some(a);
        }
        from = b;
    }
    None
}

#[cfg(test)]
mod hover_tests {
    use super::*;
    use crate::tutorial::data::{Glossary, GlossaryEntry};

    fn g() -> Glossary {
        let e = |term: &str, aliases: &[&str], short: &str| GlossaryEntry { term: term.into(), aliases: aliases.iter().map(|s| s.to_string()).collect(), short: short.into(), ..Default::default() };
        Glossary { schema: 1, terms: vec![e("spike", &["spikes", "AP"], "A short pulse."), e("threshold", &["firing line"], "The firing voltage."), e("neuron", &["neurons"], "A cell.")] }
    }

    #[test]
    fn finds_whole_words_in_order() {
        let l = hover_list(&g());
        let got = terms_in_list(&l, "Neurons send spikes when the voltage reaches the threshold.", 6);
        assert_eq!(got.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), vec!["neuron", "spike", "threshold"]);
        assert!(terms_in_list(&l, "A spiked thresholds AP", 6).is_empty(), "no partial words, no names under 3 characters");
        assert_eq!(terms_in_list(&l, "spike threshold neuron", 2).len(), 2);
        let parts = Glossary { schema: 1, terms: vec![GlossaryEntry { term: "One spike".into(), aliases: vec!["single spike".into()], short: "A shelf part.".into(), ..Default::default() }] };
        let l = hover_list(&parts);
        assert!(terms_in_list(&l, "It gets one spike from the sender.", 6).is_empty(), "plain words are not the part");
        assert_eq!(terms_in_list(&l, "Drop a One spike on the outline.", 6).len(), 1);
        assert_eq!(terms_in_list(&l, "A single spike.", 6)[0].0, "One spike", "a part keeps its own name");
    }

    #[test]
    fn a_chip_says_the_word_the_text_uses() {
        let l = hover_list(&g());
        let got = terms_in_list(&l, "Spikes start at the firing line.", 6);
        assert_eq!(got.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), vec!["spike", "firing line"]);
    }
}
