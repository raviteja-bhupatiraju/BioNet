//! Loading the component library and the example files, and writing engine bundles.
use crate::example::{ExampleMeta, Expected};
use bionet_core::ir::ComponentIr;
use bionet_doc::{Catalog, CompiledNetwork, Document, ViewState};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The four BNSS-1 native component ids (run natively by both engines, never generated).
pub const BUILTIN_IDS: [&str; 4] = ["bionet.lif", "bionet.poisson", "bionet.exp_cond", "bionet.exp_cond_stdp"];

/// Component files owned by the library lane (docs/plans/library.md), sorted.
pub const LIBRARY_STEMS: [&str; 5] = ["exp_cond", "exp_cond_stdp", "lif", "poisson", "surrogate_lif"];

/// Component files added by the content lane (docs/plans/content.md), sorted.
pub const CONTENT_STEMS: [&str; 16] = [
    "adaptive_lif",
    "adex",
    "alpha_curr",
    "burst_input",
    "delta_curr",
    "exp_curr",
    "exp_curr_inh",
    "hh",
    "izhikevich",
    "lif_curr",
    "perfect_if",
    "qif",
    "rate_unit",
    "regular_input",
    "resonate_fire",
    "single_spike",
];

/// Example directories under `examples/`, sorted.
pub const EXAMPLE_SLUGS: [&str; 19] = [
    "adex_patterns",
    "brunel_ei_balance",
    "burst_vs_regular",
    "coincidence_detector",
    "half_center_oscillator",
    "hh_action_potential",
    "inhibition_stabilized",
    "integrator_types",
    "izhikevich_zoo",
    "lif_fi_curve",
    "poisson_drive",
    "rate_memory",
    "refractory_ceiling",
    "resonance",
    "spike_frequency_adaptation",
    "stdp_learning",
    "synapse_shapes",
    "synfire_chain",
    "winner_take_all",
];

/// Repository root (this crate lives in `crates/bionet-content`).
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// One compiled `.bn` file.
#[derive(Clone, Debug)]
pub struct LibComponent {
    /// File stem (`lif` for `components/lif.bn`).
    pub stem: String,
    /// File text.
    pub src: String,
    /// Compiled IR.
    pub ir: ComponentIr,
    /// Warnings as `(code, message)`.
    pub warnings: Vec<(String, String)>,
}

/// Every component of `components/`, compiled.
#[derive(Clone, Debug)]
pub struct Library {
    /// Components sorted by stem.
    pub components: Vec<LibComponent>,
    /// The same IRs as a bionet-doc catalog.
    pub catalog: Catalog,
}

impl Library {
    /// All IRs, sorted by stem.
    pub fn irs(&self) -> Vec<ComponentIr> {
        self.components.iter().map(|c| c.ir.clone()).collect()
    }

    /// Component by file stem.
    pub fn get(&self, stem: &str) -> Option<&LibComponent> {
        self.components.iter().find(|c| c.stem == stem)
    }
}

fn read(p: &Path) -> Result<String, String> {
    std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
}

fn sorted_entries(dir: &Path) -> Result<Vec<(String, bool)>, String> {
    let rd = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut v = Vec::new();
    for ent in rd {
        let ent = ent.map_err(|e| format!("{}: {e}", dir.display()))?;
        let is_dir = ent.file_type().map_err(|e| e.to_string())?.is_dir();
        v.push((ent.file_name().to_string_lossy().into_owned(), is_dir));
    }
    v.sort();
    Ok(v)
}

/// Sorted stems of `components/*.bn`; any other entry is an error.
pub fn component_stems(root: &Path) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for (name, is_dir) in sorted_entries(&root.join("components"))? {
        match name.strip_suffix(".bn") {
            Some(stem) if !is_dir => out.push(stem.to_string()),
            _ => return Err(format!("components/{name}: only .bn files are allowed")),
        }
    }
    Ok(out)
}

/// Compiles every `components/*.bn` with `bionet_dsl::compile` (completeness required).
pub fn compile_library(root: &Path) -> Result<Library, String> {
    let mut components = Vec::new();
    let mut catalog = Catalog::new();
    for stem in component_stems(root)? {
        let file = format!("{stem}.bn");
        let src = read(&root.join("components").join(&file))?;
        match bionet_dsl::compile(&src) {
            Ok(c) => {
                let warnings = c.warnings.iter().map(|d| (d.code.as_str().to_string(), d.message.clone())).collect();
                catalog.insert(c.ir.clone());
                components.push(LibComponent { stem, src, ir: c.ir, warnings });
            }
            Err(d) => return Err(bionet_dsl::render_diagnostics(&src, &file, &d)),
        }
    }
    Ok(Library { components, catalog })
}

/// The three files of one example, raw and parsed.
#[derive(Clone, Debug)]
pub struct ExampleFiles {
    /// Directory name.
    pub slug: String,
    /// Raw `network.json`.
    pub network_text: String,
    /// Raw `example.json`.
    pub meta_text: String,
    /// Raw `view.json`.
    pub view_text: String,
    /// Parsed document.
    pub doc: Document,
    /// Parsed metadata.
    pub meta: ExampleMeta,
    /// Parsed view.
    pub view: ViewState,
}

/// Sorted directory names under `examples/`; a plain file there is an error.
pub fn example_slugs(root: &Path) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for (name, is_dir) in sorted_entries(&root.join("examples"))? {
        if !is_dir {
            return Err(format!("examples/{name}: only example directories are allowed"));
        }
        out.push(name);
    }
    Ok(out)
}

/// Sorted file names inside `examples/<slug>/`.
pub fn example_file_names(root: &Path, slug: &str) -> Result<Vec<String>, String> {
    Ok(sorted_entries(&root.join("examples").join(slug))?.into_iter().map(|(n, _)| n).collect())
}

/// Reads and parses `examples/<slug>/{network,example,view}.json`.
pub fn load_example(root: &Path, slug: &str) -> Result<ExampleFiles, String> {
    let dir = root.join("examples").join(slug);
    let network_text = read(&dir.join("network.json"))?;
    let meta_text = read(&dir.join("example.json"))?;
    let view_text = read(&dir.join("view.json"))?;
    let doc = Document::from_json(&network_text).map_err(|e| format!("{slug}/network.json: {e:?}"))?;
    let meta = ExampleMeta::from_json(&meta_text).map_err(|e| format!("{slug}/{e}"))?;
    let view = ViewState::from_json(&view_text).map_err(|e| format!("{slug}/view.json: {e:?}"))?;
    Ok(ExampleFiles { slug: slug.to_string(), network_text, meta_text, view_text, doc, meta, view })
}

/// Compiles an example's document against the library catalog.
pub fn compile_example(ex: &ExampleFiles, lib: &Library) -> Result<CompiledNetwork, String> {
    ex.doc.compile(&lib.catalog).map_err(|e| format!("{}: compile failed: {e:?}", ex.slug))
}

/// Number of engine steps for the run: `round(duration_ms / dt_ms)`.
pub fn run_steps(c: &CompiledNetwork) -> u64 {
    (c.duration_ms / c.spec.dt_ms).round() as u64
}

/// Everything the Julia content test needs to run one example.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bundle {
    /// Example slug.
    pub slug: String,
    /// Steps to run.
    pub steps: u64,
    /// Protocol command lines: one `LoadComponent` per used component (sorted by id), then `Build`.
    pub commands: Vec<String>,
    /// `(population id, size)` in spec order.
    pub pops: Vec<(String, u32)>,
    /// Copied from `example.json`.
    pub expected: Expected,
}

/// Builds the bundle of one compiled example.
pub fn make_bundle(ex: &ExampleFiles, compiled: &CompiledNetwork, lib: &Library) -> Result<Bundle, String> {
    let mut commands = Vec::new();
    for id in &compiled.components {
        let ir = lib.catalog.get(id).ok_or_else(|| format!("{}: unknown component {id}", ex.slug))?;
        let cmd = bionet_proto::Command::LoadComponent(ir.clone());
        commands.push(serde_json::to_string(&cmd).map_err(|e| e.to_string())?);
    }
    let build = bionet_proto::Command::Build(compiled.spec.clone());
    commands.push(serde_json::to_string(&build).map_err(|e| e.to_string())?);
    Ok(Bundle {
        slug: ex.slug.clone(),
        steps: run_steps(compiled),
        commands,
        pops: compiled.spec.pops.iter().map(|p| (p.id.clone(), p.size)).collect(),
        expected: ex.meta.expected.clone(),
    })
}
