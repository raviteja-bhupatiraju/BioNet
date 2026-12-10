use crate::common::*;
use bionet_doc::*;

#[test]
fn sample_serializes_to_golden() {
    assert_eq!(sample_document().to_json(), fixture());
}

#[test]
fn sample_hash_constant() {
    assert_eq!(
        sample_document().content_hash(),
        "sha256:71f58220689094a7c93b7150f9bcf2c2bc319b13d248e1fc80e9ad8ede865a75"
    );
}

#[test]
fn golden_parses_to_sample() {
    assert_eq!(Document::from_json(&fixture()), Ok(sample_document()));
}
