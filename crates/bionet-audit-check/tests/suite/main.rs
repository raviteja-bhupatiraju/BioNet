//! bionet-audit-check suite (lane L-audit). Default: the recorded audit (data/gaps.json) must match
//! the repository exactly, so fixing a gap forces the record to be updated. `AUDIT_STRICT=1`: fail
//! while any book item is not playable or any mandate list is non-empty (prints the full gap list).
use bionet_audit_check::*;

fn same(name: &str, recorded: Vec<String>, computed: Vec<String>) {
    assert_eq!(recorded, computed, "{name}: data/gaps.json disagrees with the repository; re-audit and update it");
}

#[test]
fn every_appendix_a_item_is_audited() {
    let root = root();
    let a = appendix_a(&root);
    assert_eq!(a.len(), 125, "book-gap Appendix A should list 125 items");
    let g = gaps();
    let mut recorded = std::collections::BTreeMap::new();
    for it in g["items"].as_array().unwrap() {
        recorded.insert(it["id"].as_str().unwrap().to_string(), it["core"].as_bool().unwrap());
    }
    assert_eq!(a, recorded, "gaps.json items (and core flags) must match Appendix A");
}

#[test]
fn evidence_resolves_and_status_matches_steps() {
    let errs = check_items(&root(), &gaps());
    assert!(errs.is_empty(), "{} problem(s):\n{}", errs.len(), errs.join("\n"));
}

#[test]
fn non_playable_items_carry_a_fix() {
    let g = gaps();
    let bad: Vec<String> = g["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|it| it["status"] != "playable" && it["fix"].as_str().unwrap_or("").is_empty() && it["core"] == true)
        .map(|it| it["id"].as_str().unwrap().to_string())
        .collect();
    assert!(bad.is_empty(), "core items without a fix: {bad:?}");
}

#[test]
fn hidden_steps_match_record() {
    same("hidden_steps", str_list(&gaps()["hidden_steps"]), hidden_steps(&root()));
}

#[test]
fn game_coverage_nodes_match_record() {
    same("game_missing_nodes", str_list(&gaps()["game_missing_nodes"]), game_missing_nodes(&root()));
}

#[test]
fn reading_cards_match_record() {
    same("reading_cards_without_exception", str_list(&gaps()["reading_cards_without_exception"]), reading_cards_without_exception(&root()));
}

#[test]
fn narrative_only_coverage_rows_match_record() {
    same("narrative_only_rows", str_list(&gaps()["narrative_only_rows"]), narrative_only_rows(&root()));
}

#[test]
fn stale_needs_match_record() {
    same("stale_needs", str_list(&gaps()["stale_needs"]), stale_needs(&root()));
}

#[test]
fn report_and_strict_gate() {
    let g = gaps();
    let s = summary(&g);
    println!("coverage by chapter (status counts):");
    for (k, v) in &s {
        println!("  {k}: {v:?}");
    }
    let mut gaps_list = Vec::new();
    for it in g["items"].as_array().unwrap() {
        if it["status"] != "playable" || it.get("gap").is_some() {
            gaps_list.push(format!(
                "  {} [{}{}] {} -- {} => {} ({})",
                it["id"].as_str().unwrap(),
                it["status"].as_str().unwrap(),
                if it["core"] == true { "" } else { ", opt" },
                it["pages"].as_str().unwrap_or(""),
                it["gap"].as_str().unwrap_or(""),
                it["fix"].as_str().unwrap_or(""),
                it["lane"].as_str().unwrap_or("")
            ));
        }
    }
    println!("items with gaps ({}):\n{}", gaps_list.len(), gaps_list.join("\n"));
    let lists = ["hidden_steps", "game_missing_nodes", "reading_cards_without_exception", "narrative_only_rows", "stale_needs", "unauthored_plan_steps"];
    for l in lists {
        println!("{l}: {:?}", str_list(&g[l]));
    }
    if strict() {
        let not_playable = g["items"].as_array().unwrap().iter().filter(|it| it["status"] != "playable").count();
        let open: usize = lists.iter().map(|l| str_list(&g[*l]).len()).sum();
        assert!(not_playable == 0 && open == 0, "AUDIT_STRICT: {not_playable} item(s) not fully playable and {open} open mandate entries (see the list above)");
    }
}
