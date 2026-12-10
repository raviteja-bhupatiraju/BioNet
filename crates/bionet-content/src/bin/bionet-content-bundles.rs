//! Writes `<out_dir>/<slug>.bundle.json` for every example (input of engine-julia/test/test_content.jl).
//! Usage: bionet-content-bundles <out_dir>
use bionet_content::*;

fn main() {
    let Some(out) = std::env::args().nth(1) else {
        eprintln!("usage: bionet-content-bundles <out_dir>");
        std::process::exit(2);
    };
    let out = std::path::PathBuf::from(out);
    let root = repo_root();
    let run = || -> Result<usize, String> {
        let lib = compile_library(&root)?;
        std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
        let slugs = example_slugs(&root)?;
        for slug in &slugs {
            let ex = load_example(&root, slug)?;
            let compiled = compile_example(&ex, &lib)?;
            let b = make_bundle(&ex, &compiled, &lib)?;
            let text = serde_json::to_string(&b).map_err(|e| e.to_string())?;
            let path = out.join(format!("{slug}.bundle.json"));
            std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        Ok(slugs.len())
    };
    match run() {
        Ok(n) => println!("wrote {n} bundles to {}", out.display()),
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    }
}
