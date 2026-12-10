use crate::common::*;
use bionet_doc::*;

#[test]
fn view_roundtrip_and_prune() {
    let mut v = ViewState::default();
    v.set_pos("exc", [10.0, 20.0]);
    v.set_collapsed("gone", true);
    let back = ViewState::from_json(&v.to_json()).unwrap();
    assert_eq!(back, v);
    let mut p = back;
    p.prune(&sample_document());
    assert!(p.nodes.contains_key("exc") && !p.nodes.contains_key("gone"));
    let r = ViewState::from_json("{\"schema_version\": 99, \"zoom\": 1.0, \"pan\": [0.0, 0.0], \"nodes\": {}}");
    assert!(matches!(r, Err(LoadError::TooNew { found: 99, .. })), "{r:?}");
}

#[test]
fn flipped_roundtrip() {
    let mut v = ViewState::default();
    v.set_pos("exc", [1.0, 2.0]);
    v.set_flipped("inh", true);
    let json = v.to_json();
    let back = ViewState::from_json(&json).unwrap();
    assert_eq!(back, v);
    assert!(back.nodes["inh"].flipped && !back.nodes["exc"].flipped);
    // a view without the key parses as not flipped
    let old = "{\"schema_version\": 1, \"zoom\": 1.0, \"pan\": [0.0, 0.0], \"nodes\": {\"a\": {\"pos\": [0.0, 0.0], \"collapsed\": false}}}";
    assert!(!ViewState::from_json(old).unwrap().nodes["a"].flipped);
    // a non-flipped node serializes without the key
    let mut w = ViewState::default();
    w.set_pos("a", [0.0, 0.0]);
    assert!(!w.to_json().contains("flipped"));
}

#[test]
fn loading_view_rejects_nonpositive_zoom() {
    for zoom in [0.0, -0.0, -1.0] {
        let view = ViewState { zoom, ..ViewState::default() };
        let result = ViewState::from_json(&view.to_json());
        assert!(
            matches!(result, Err(LoadError::Invalid(DocError::InvalidValue { ref what, .. })) if what == "view.zoom"),
            "zoom {zoom}: {result:?}"
        );
    }
    for zoom in [0.05, 1.0, 40.0] {
        let view = ViewState { zoom, ..ViewState::default() };
        assert_eq!(ViewState::from_json(&view.to_json()).unwrap(), view);
    }
}
