//! Engine bundles for the Julia content test.
use crate::common::*;
use bionet_content::*;

#[test]
fn bundles_have_one_load_per_component_then_build() {
    for (ex, c) in examples() {
        let b = make_bundle(ex, c, lib()).unwrap();
        assert_eq!(b.commands.len(), c.components.len() + 1, "{}", ex.slug);
        for (cmd, id) in b.commands.iter().zip(&c.components) {
            assert!(cmd.starts_with("{\"LoadComponent\":{\"id\":\""), "{}", ex.slug);
            assert!(cmd.contains(&format!("\"id\":\"{id}\"")), "{}", ex.slug);
        }
        assert!(b.commands.last().unwrap().starts_with("{\"Build\":"), "{}", ex.slug);
        assert_eq!(b.steps, run_steps(c));
        let back: Bundle = serde_json::from_str(&serde_json::to_string(&b).unwrap()).unwrap();
        assert_eq!(back, b);
    }
}
