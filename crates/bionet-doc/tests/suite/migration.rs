use crate::common::*;
use bionet_doc::*;

#[test]
fn v0_migrates_to_current() {
    let d = Document::from_json(include_str!("../fixtures/v0_legacy.json")).unwrap();
    let mut e = Document::new("Legacy");
    e.sim = SimSettings { dt_ms: 0.1, seed: 7 };
    e.populations.insert("exc".into(), pop("Exc", "test.lif", 10, &[("tau_m", 12.0)]));
    e.protocol = Protocol { duration_ms: 500.0, steps: vec![] };
    assert_eq!(d, e);
    let j = d.to_json();
    assert!(j.contains("\"schema_version\": 1"));
    assert!(j.contains("\"size\": 10"));
}

#[test]
fn registry_contiguous() {
    for v in 0..CURRENT_SCHEMA_VERSION {
        assert_eq!(MIGRATIONS.iter().filter(|m| m.from == v).count(), 1);
    }
    assert!(MIGRATIONS.iter().all(|m| m.from < CURRENT_SCHEMA_VERSION));
}

#[test]
fn too_new_rejected() {
    let s = fixture().replace("\"schema_version\": 1", "\"schema_version\": 999");
    assert_eq!(Document::from_json(&s), Err(LoadError::TooNew { found: 999, supported: 1 }));
}

#[test]
fn bad_v0_reports_migration_error() {
    let r = Document::from_json("{\"populations\": {}}");
    assert!(matches!(r, Err(LoadError::Migration { from: 0, .. })), "{r:?}");
}

#[test]
fn invalid_id_on_load() {
    let s = fixture().replace("\"exc\"", "\"Exc\"");
    let r = Document::from_json(&s);
    assert!(matches!(r, Err(LoadError::Invalid(DocError::InvalidId { .. }))), "{r:?}");
}
