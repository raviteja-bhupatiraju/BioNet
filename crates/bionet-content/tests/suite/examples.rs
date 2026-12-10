//! Example files: exact directory contents, canonical JSON, compilation and example.json rules.
use crate::common::*;
use bionet_content::*;
use std::collections::BTreeSet;

#[test]
fn examples_directory_is_exact() {
    // The content-lane examples must all be present; book lanes add `book_*` examples (book-gap.md section 7.4).
    let got = example_slugs(&root()).unwrap();
    for s in EXAMPLE_SLUGS {
        assert!(got.iter().any(|g| g == s), "examples/{s} missing");
    }
    for g in &got {
        assert!(EXAMPLE_SLUGS.contains(&g.as_str()) || g.starts_with("book_"), "unexpected example dir {g}");
    }
    for s in &got {
        let s = s.as_str();
        assert_eq!(example_file_names(&root(), s).unwrap(), ["example.json", "network.json", "view.json"], "{s}");
    }
}

#[test]
fn examples_are_canonical_json() {
    let mut errs = Vec::new();
    for (ex, _) in examples() {
        if ex.network_text != ex.doc.to_json() {
            errs.push(format!("{}/network.json is not canonical", ex.slug));
        }
        if ex.meta_text != ex.meta.to_json() {
            errs.push(format!("{}/example.json is not canonical", ex.slug));
        }
        if ex.view_text != ex.view.to_json() {
            errs.push(format!("{}/view.json is not canonical", ex.slug));
        }
    }
    assert_none("canonical form", &errs);
}

#[test]
fn examples_validate() {
    let mut errs = Vec::new();
    for (ex, c) in examples() {
        for e in validate_example(&ex.meta, &ex.doc, c, &lib().catalog) {
            errs.push(format!("{}: {e}", ex.slug));
        }
    }
    assert_none("example.json rules", &errs);
}

#[test]
fn views_cover_every_population() {
    let mut errs = Vec::new();
    for (ex, _) in examples() {
        if ex.view.schema_version != 1 {
            errs.push(format!("{}: view schema_version", ex.slug));
        }
        for id in ex.view.nodes.keys() {
            if !ex.doc.contains_id(id) {
                errs.push(format!("{}: view node {id} is not in the document", ex.slug));
            }
        }
        for id in ex.doc.populations.keys() {
            if !ex.view.nodes.contains_key(id) {
                errs.push(format!("{}: population {id} has no view position", ex.slug));
            }
        }
    }
    assert_none("views", &errs);
}

#[test]
fn every_content_component_is_used_by_an_example() {
    let used: BTreeSet<&str> = examples().iter().flat_map(|(_, c)| c.components.iter().map(|s| s.as_str())).collect();
    let missing: Vec<String> =
        CONTENT_STEMS.iter().map(|s| format!("bionet.{s}")).filter(|id| !used.contains(id.as_str())).collect();
    assert!(missing.is_empty(), "unused components: {missing:?}");
}

#[test]
fn examples_span_all_difficulties() {
    let ex = examples();
    assert!(ex.len() >= 15);
    for d in 1..=3u8 {
        let n = ex.iter().filter(|(e, _)| e.meta.difficulty == d).count();
        assert!(n >= 4, "difficulty {d}: only {n} examples");
    }
    let builtin = ex.iter().filter(|(e, _)| e.meta.expected.engines == Engines::RefAndJulia).count();
    assert!(builtin >= 8, "only {builtin} builtin-only examples");
}
