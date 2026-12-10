//! Shared helpers: the compiled library and the loaded examples, computed once per test binary.
use bionet_content::*;
use bionet_doc::CompiledNetwork;
use std::path::PathBuf;
use std::sync::OnceLock;

pub fn root() -> PathBuf {
    repo_root()
}

pub fn lib() -> &'static Library {
    static LIB: OnceLock<Library> = OnceLock::new();
    LIB.get_or_init(|| compile_library(&root()).unwrap_or_else(|e| panic!("component library does not compile:\n{e}")))
}

/// Every example, loaded and compiled, in slug order.
pub fn examples() -> &'static Vec<(ExampleFiles, CompiledNetwork)> {
    static EX: OnceLock<Vec<(ExampleFiles, CompiledNetwork)>> = OnceLock::new();
    EX.get_or_init(|| {
        let slugs = example_slugs(&root()).unwrap_or_else(|e| panic!("{e}"));
        slugs
            .iter()
            .map(|s| {
                let ex = load_example(&root(), s).unwrap_or_else(|e| panic!("{e}"));
                let c = compile_example(&ex, lib()).unwrap_or_else(|e| panic!("{e}"));
                (ex, c)
            })
            .collect()
    })
}

/// Panics with every message if `errs` is not empty.
pub fn assert_none(what: &str, errs: &[String]) {
    assert!(errs.is_empty(), "{what}:\n  {}", errs.join("\n  "));
}
