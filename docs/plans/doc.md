# Lane `doc` plan: `crates/bionet-doc`

Executor: you are a Sonnet agent with no other context. Follow this plan step by step. Every design decision has already been made here. If something is truly impossible as written, stop and write the problem into `docs/NEEDS.md` of your lane copy. Do not invent an alternative design.

---

## 0. Ground rules

- Read first: `docs/CONTRACT.md`, `crates/bionet-core/src/{ir,ports,units}.rs`, `crates/bionet-proto/src/lib.rs`. These are **frozen**. Never edit anything outside `crates/bionet-doc/` and `docs/NEEDS.md`.
- **Lane directory.** Work in the lane copy the coordinator gave you. If you were not given one, create it with
  `rsync -a --exclude target --exclude dist /mnt/c/code/BioNet/ /mnt/c/code/BioNet-doc/` and work in `/mnt/c/code/BioNet-doc`. Below, `<LANE>` is the absolute path of that directory and `<DIR>` is its basename (for example `BioNet-doc`).
- No Rust compiling on this host. Every check, test and clippy run happens on dn1 (section 15).
- New dependencies: **none**. Use only `bionet-core`, `bionet-proto`, `serde` and `serde_json` (all already in the workspace). Use no dev-dependencies either: no proptest and no sha2.
- Edition 2021. No `unsafe`. No `unwrap()` in library code except in the one place this plan allows it (the batch rollback `expect`). Tests may use `unwrap`.
- The workspace `Cargo.toml` has `members = ["crates/*"]`, so the new crate is picked up automatically. Do not edit the root `Cargo.toml`.

---

## 1. Decisions and their reasons (final)

| # | Decision | Reason |
|---|---|---|
| D1 | **Format: JSON via `serde_json`**, pretty-printed with 2-space indent, **object keys sorted recursively**, one trailing `\n`. | It is already a workspace dependency, so nothing new is added. The engine protocol is JSON as well. LLMs and scripts read and write it reliably. Sorted keys plus maps keyed by ID give byte-stable output and clean line diffs. RON and TOML would each add a dependency, and TOML cannot express the nested enums well. |
| D2 | Canonicalisation sorts keys **explicitly** (`to_value`, then a recursive key sort, then `to_string_pretty`). | This does not rely on `serde_json::Map` being a `BTreeMap`. If any crate in the workspace ever turns on serde_json's `preserve_order` feature, feature unification would otherwise silently change the output order. |
| D3 | Every collection of entities is a `BTreeMap<String, T>` keyed by a stable string ID. The ID is the map key and is **not** repeated inside `T`. Sets are `BTreeSet`. | The order is defined by content, never by insertion, so the hash is stable when insertion order changes. |
| D4 | **IDs are human-readable slugs** (`exc`, `poisson_in`, `in_to_exc`), unique across the whole document. Every `Add*` command carries its ID, chosen by the caller with `make_id(doc, label, fallback)`. Collisions get the suffix `_2`, `_3`, and so on. No counters are stored in the document. | Diffs show `exc` rather than `pop_17`. Because commands are fully determined, replay, undo and redo are deterministic. With no stored counters, two documents with the same content always serialize identically. |
| D5 | **Content hash: hand-written SHA-256** over the canonical JSON bytes, formatted `"sha256:<64 lowercase hex>"`. | No new dependency, and about 80 lines checked against NIST test vectors. Unlike FNV-1a-64, it is collision-resistant, so it can later serve safely as a cache key for compiled networks and as the identity of a lesson checkpoint that is shared between users. |
| D6 | `schema_version: u32` lives in the document. `CURRENT_SCHEMA_VERSION = 1`. Migrations work on `serde_json::Value`, one step `from -> from+1` each, in a static registry. A missing `schema_version` means version 0. | Migrations must run before typed deserialization, because older shapes do not fit the current structs. |
| D7 | Commands are one `enum Command` that is serde-serializable (`#[serde(tag = "op", rename_all = "snake_case")]`). The **same enum** is the GUI edit API, the scripting API and the LLM API. `Command::apply(&self, &mut Document, &Catalog) -> Result<Command /*inverse*/, DocError>`. | The inverse is produced by `apply`, because removals must capture the state they remove. A separate `invert` without the previous state cannot be correct. |
| D8 | A failed command leaves the document **unchanged**: simple commands validate before they mutate; group commands validate on a clone; a `Batch` rolls back using the inverses it has collected. | This makes undo and redo trustworthy, and the property test asserts it. |
| D9 | Undo coalescing: consecutive `SetParam` commands with the same `(node, name)`, consecutive `SetWeight` commands for the same projection and consecutive `SetDelay` commands for the same projection merge into one log entry, unless `Editor::seal()` was called in between. The UI calls `seal()` when a slider drag ends. Nothing is time-based. | It stays deterministic and testable. |
| D10 | Link typing is checked when a link is created (`AddProjection`, `AddInstrument`, group ports) **and again** at compile time, by the same functions in `validate.rs`. | One source of truth. A document loaded from disk can still be invalid, so compile must re-check. |
| D11 | Synapse shape convention: a `Kind::Synapse` component is valid if (a) it has **exactly one `Out` port whose type is not `Spikes`**: that is its **post-side** port; and (b) it can receive presynaptic spikes, which means it has at least one `OnPre` event rule **or** at least one `In` port of type `Spikes`. An `In Spikes` port is **not** required: a codegen-style synapse with only `Out g` and an `OnPre` rule is valid. The **pre side always accepts `Spikes`**. Other `In` ports (e.g. `v_post: Voltage`) and `Out` ports of type `Spikes` are allowed and ignored. Any other shape is a `SynapseShape` error. | `NetworkSpec`/`ProjSpec` names only a synapse component, with no ports. Engines deliver pre spikes through `on_pre` (julia-engine D3/D5), not through a port; the library synapses (`In pre: Spikes`, `In v_post: Voltage`, `Out i_syn: Current`) and generated synapses (`Out g` only) both fit. Recorded in `NEEDS.md` (section 18). |
| D12 | The document needs a component catalog (`Catalog`, a map from component ID to `ComponentIr`) **passed in** to `apply` and `compile`. bionet-doc does not depend on bionet-dsl. | That keeps the dependency graph within the lane boundaries. The app fills the catalog from bionet-dsl output. Tests use hand-built `ComponentIr` fixtures. |
| D13 | View state (`ViewState`: positions, zoom, pan, group collapse) lives in its own struct, its own file (`view.rs`) and its own JSON file on disk. It is not part of `Document` and is never hashed. View edits are **not** in the command log in v0. | The requirement is that the view never affects the document hash. Even "collapsed" is a view property. |
| D14 | Groups: a group has **members** (any entities, nesting allowed), its own **typed ports** (each binds to an inner endpoint) and **params** (each with a `Dim`, a value, and bindings to member params). Compilation flattens groups: group ports resolve to inner population ports, and group param values override the bound member params. A **group value takes precedence** over the member's own override, which takes precedence over the component default. A node belongs to at most one group. Templates and instancing (the same subnetwork used twice with namespaced IDs) are deferred and not modelled. | Minimal but forward-compatible. |
| D15 | Instruments are built-in document node kinds (`spike_raster`, `state_probe`), not catalog components. They compile to `RasterPlan`/`ProbePlan` (a probe converts to `bionet_proto::Command::Probe`), not to `NetworkSpec`, which has no instrument field. | `NetworkSpec` is frozen. |
| D16 | Protocol is a **stub**: `duration_ms` plus a time-sorted list of `set_param` steps. It is validated at command time and compile time. Only `duration_ms` is emitted in `CompiledNetwork`. Steps are not emitted in v0. | A placeholder for the lesson and host lanes. |
| D17 | All floats are `f64`, including the view. Non-finite values are rejected by commands. `-0.0` is normalised to `0.0` on entry (`canon_f64`). | serde_json writes NaN and Inf as `null`, which breaks round-trip. `-0.0 == 0.0` in `PartialEq` but serializes differently, which would break "equal documents give equal hashes". f32 values pass through `to_value` with ugly widening (`0.10000000149011612`). |
| D18 | `PopSpec.params` and `ProjSpec.params` contain the **fully resolved** list for every `ParamDecl` of the component, in the component's declaration order. | The engine never has to know defaults, and the order is deterministic. |
| D19 | Plain doc structs carry `#[serde(deny_unknown_fields)]`. **Enums never do.** | Typos from scripts or LLMs, or a stray `"view"` key, fail loudly. serde's internally tagged enums and `deny_unknown_fields` interact badly. |

---

## 2. Crate layout

```
crates/bionet-doc/
  Cargo.toml
  src/
    lib.rs        module list, re-exports, CURRENT_SCHEMA_VERSION, canon_f64
    model.rs      Document and all document types, Document helper methods
    id.rs         slugify, is_valid_id, make_id
    canon.rs      to_canonical_json, sort_keys
    sha256.rs     sha256(&[u8]) -> [u8;32], hex
    error.rs      DocError, LoadError, Display, std::error::Error
    catalog.rs    Catalog
    validate.rs   shared checks used by both commands and compile
    command.rs    Command, MergeKey, apply, describe, remove_cascade
    editor.rs     Editor, Outcome, undo/redo log, merging
    migrate.rs    Migration, MIGRATIONS, Document::from_json
    compile.rs    compile, CompiledNetwork, RasterPlan, ProbePlan
    view.rs       ViewState, NodeView
  tests/
    fixtures/sample_v1.json
    fixtures/v0_legacy.json
    suite/main.rs     declares the submodules below
    suite/common.rs   fixture components, catalog(), sample_document(), SplitMix64
    suite/golden.rs
    suite/roundtrip.rs
    suite/hash.rs
    suite/links.rs
    suite/commands.rs
    suite/undo.rs
    suite/migration.rs
    suite/compile.rs
    suite/groups.rs
    suite/view.rs
```

`crates/bionet-doc/Cargo.toml` (exact):

```toml
[package]
name = "bionet-doc"
version.workspace = true
edition.workspace = true
license.workspace = true
autotests = false

[dependencies]
serde = { workspace = true }
serde_json = { workspace = true }
bionet-core = { path = "../bionet-core" }
bionet-proto = { path = "../bionet-proto" }

[[test]]
name = "suite"
path = "tests/suite/main.rs"
```

`src/lib.rs` contents:
- `//!` crate doc of 3 to 5 lines: what the Document is, and that the view is separate and never hashed.
- `pub mod canon; pub mod catalog; pub mod command; pub mod compile; pub mod editor; pub mod error; pub mod id; pub mod migrate; pub mod model; mod sha256; pub mod validate; pub mod view;`
- `pub const CURRENT_SCHEMA_VERSION: u32 = 1;`
- `pub fn canon_f64(x: f64) -> f64 { if x == 0.0 { 0.0 } else { x } }` (this turns -0.0 into 0.0)
- Re-exports: `pub use catalog::Catalog; pub use command::{remove_cascade, Command, MergeKey}; pub use compile::{compile, CompiledNetwork, ProbePlan, RasterPlan}; pub use editor::{Editor, Outcome}; pub use error::{DocError, LoadError}; pub use id::{is_valid_id, make_id, slugify}; pub use migrate::{Migration, MIGRATIONS}; pub use model::*; pub use view::{NodeView, ViewState};`
- `pub use sha256::sha256_hex;` (the only thing exported from sha256)

---

## 3. Type definitions (`model.rs`)

All structs: `#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]` and `#[serde(deny_unknown_fields)]`. All enums: `#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]` with the serde attributes shown. Do **not** derive `Default` on `Document`. Field declaration order does not matter for output, because keys are sorted, but keep the order shown.

```rust
use std::collections::{BTreeMap, BTreeSet};
use bionet_core::{ports::{PortDir, PortType}, units::Dim};

pub struct Document {
    pub schema_version: u32,
    pub meta: Meta,
    pub sim: SimSettings,
    pub populations: BTreeMap<String, Population>,
    pub projections: BTreeMap<String, Projection>,
    pub groups: BTreeMap<String, Group>,
    pub instruments: BTreeMap<String, Instrument>,
    pub protocol: Protocol,
}

pub struct Meta { pub title: String, pub description: String }

pub struct SimSettings { pub dt_ms: f64, pub seed: u64 }

/// A single neuron is a population of size 1.
pub struct Population {
    pub label: String,
    pub component: String,                 // ComponentIr.id, kind Neuron or Input
    pub size: u32,                         // >= 1
    pub params: BTreeMap<String, f64>,     // overrides only, internal units
}

/// A reference to a port on a population or on a group (group port).
#[derive(... , Eq, PartialOrd, Ord, Hash)]   // in addition to the common derives
pub struct Endpoint { pub node: String, pub port: String }

pub struct Projection {
    pub label: String,
    pub pre: Endpoint,                     // must resolve to an Out port
    pub post: Endpoint,                    // must resolve to an In port
    pub synapse: String,                   // ComponentIr.id, kind Synapse
    pub conn: Connectivity,
    pub weight: f64,
    pub delay_ms: f64,                     // >= 0; compile also needs round_ties_away(delay_ms / dt_ms) >= 1
    pub params: BTreeMap<String, f64>,     // overrides of synapse params
}

#[serde(tag = "type", rename_all = "snake_case")]
pub enum Connectivity {
    AllToAll,
    FixedProb { p: f64 },                  // 0 <= p <= 1
    OneToOne,                              // pre.size == post.size (checked at compile)
    FixedInDegree { k: u32 },              // 1 <= k (k <= pre.size checked at compile)
}

pub struct Group {
    pub label: String,
    pub members: BTreeSet<String>,                 // ids of pops, projections, instruments, groups
    pub ports: BTreeMap<String, GroupPort>,        // port name (valid id) -> port
    pub params: BTreeMap<String, GroupParam>,      // param name (valid id) -> param
}

pub struct GroupPort { pub dir: PortDir, pub ty: PortType, pub inner: Endpoint }

pub struct GroupParam {
    pub dim: Dim,
    pub unit_label: String,                        // display only
    pub value: f64,                                // internal units
    pub bindings: BTreeSet<ParamRef>,
}

#[derive(... , Eq, PartialOrd, Ord, Hash)]
pub struct ParamRef { pub node: String, pub param: String }   // node = population or projection id

pub struct Instrument { pub label: String, pub kind: InstrumentKind }

#[serde(tag = "type", rename_all = "snake_case")]
pub enum InstrumentKind {
    SpikeRaster { target: Endpoint },                                     // Out port of type Spikes
    StateProbe { target: String, state: String, neurons: BTreeSet<u32> }, // target = population id
}

pub struct Protocol { pub duration_ms: f64, pub steps: Vec<ProtocolStep> }  // steps non-decreasing in at_ms
pub struct ProtocolStep { pub at_ms: f64, pub action: ProtocolAction }

#[serde(tag = "type", rename_all = "snake_case")]
pub enum ProtocolAction { SetParam { node: String, name: String, value: f64 } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]   // not serialized
pub enum EntityKind { Population, Projection, Group, Instrument }
```

`Dim` serializes as `[t, v, i]`, `PortType` as `"Spikes"` and so on, and `PortDir` as `"In"`/`"Out"`. These are the core crate's defaults. Do not change them.

### `impl Document` (in model.rs)

| fn | behavior |
|---|---|
| `pub fn new(title: &str) -> Document` | `schema_version: CURRENT_SCHEMA_VERSION`, `meta {title, description: ""}`, `sim {dt_ms: 0.1, seed: 1}`, empty maps, `protocol {duration_ms: 1000.0, steps: []}`. |
| `pub fn kind_of(&self, id: &str) -> Option<EntityKind>` | Looks in populations, projections, groups and instruments, in that order. |
| `pub fn contains_id(&self, id: &str) -> bool` | `kind_of(id).is_some()` |
| `pub fn label_mut(&mut self, id) -> Option<&mut String>` | The label of any entity kind. |
| `pub fn references_to(&self, id: &str) -> Vec<String>` | Sorted, deduplicated IDs of everything that refers to `id`: projections whose `pre.node` or `post.node == id`; instruments whose target node `== id` (SpikeRaster `target.node`, StateProbe `target`); groups **other than `id`** whose `members` contain `id`, or any `ports[*].inner.node == id`, or any `params[*].bindings[*].node == id`; and the literal string `"protocol"` if any protocol step's `action.node == id`. |
| `pub fn group_containing(&self, node: &str) -> Vec<String>` | Sorted IDs of the groups whose `members` contain `node`. |
| `pub fn is_inside(&self, group: &str, node: &str) -> bool` | True if `node` is in `groups[group].members`, or is inside (recursively) a member that is itself a group. Use a visited set, so a cycle returns false rather than looping forever. |
| `pub fn to_json(&self) -> String` | `canon::to_canonical_json(self)` |
| `pub fn content_hash(&self) -> String` | `sha256_hex(self.to_json().as_bytes())`. The result is `"sha256:" + hex`. |
| `pub fn check_ids(&self) -> Result<(), DocError>` | Every key of the four maps must satisfy `is_valid_id`, else `InvalidId{id}`. Each ID may appear in only one map, else `DuplicateId{id}`. Iterate the maps in the order populations, projections, groups, instruments, and return the first error. |

---

## 4. Canonical serialization (`canon.rs`) and the sample document

```rust
pub fn sort_keys(v: serde_json::Value) -> serde_json::Value
pub fn to_canonical_json<T: serde::Serialize>(v: &T) -> String
```
- `sort_keys`: Object: collect `(k, v)` into a `Vec`, sort by `k` (byte order of `String`), recurse into each value, then rebuild a new `Map` by inserting in sorted order. Array: recurse into each element and keep the order. Anything else: return unchanged.
- `to_canonical_json`: `serde_json::to_value(v)`, then `sort_keys`, then `serde_json::to_string_pretty`, then push `'\n'`. On a serialization error (impossible for these types), `panic!("canonical serialization failed: {e}")`. This is allowed because it is an invariant violation.
- Unit tests in canon.rs:
  1. A `#[derive(Serialize)] struct S { b: u32, a: u32, c: Inner }` with `Inner { z: u8, y: u8 }` serializes with `"a"` before `"b"`, and `"y"` before `"z"`.
  2. The output ends with exactly one `\n`.
  3. `f64` `50.0` prints as `50.0`, and `0.1 + 0.2` round-trips exactly through `from_str::<f64>`.

### Exact canonical JSON of the sample document (this is the golden fixture)

Save it byte for byte as `crates/bionet-doc/tests/fixtures/sample_v1.json`: LF line endings, 2-space indent, and one trailing newline after the final `}`.

```json
{
  "groups": {},
  "instruments": {
    "raster_exc": {
      "kind": {
        "target": {
          "node": "exc",
          "port": "spikes"
        },
        "type": "spike_raster"
      },
      "label": "Raster: excitatory"
    },
    "vprobe_exc": {
      "kind": {
        "neurons": [
          0,
          1,
          2
        ],
        "state": "v",
        "target": "exc",
        "type": "state_probe"
      },
      "label": "Voltage probe: excitatory"
    }
  },
  "meta": {
    "description": "",
    "title": "LIF population driven by Poisson input"
  },
  "populations": {
    "exc": {
      "component": "test.lif",
      "label": "Excitatory",
      "params": {
        "tau_m": 15.0
      },
      "size": 100
    },
    "poisson_in": {
      "component": "test.poisson",
      "label": "Poisson input",
      "params": {
        "rate": 0.02
      },
      "size": 50
    }
  },
  "projections": {
    "in_to_exc": {
      "conn": {
        "p": 0.1,
        "type": "fixed_prob"
      },
      "delay_ms": 1.5,
      "label": "Input to excitatory",
      "params": {
        "tau_syn": 5.0
      },
      "post": {
        "node": "exc",
        "port": "i_syn"
      },
      "pre": {
        "node": "poisson_in",
        "port": "spikes"
      },
      "synapse": "test.exp_syn",
      "weight": 50.0
    }
  },
  "protocol": {
    "duration_ms": 1000.0,
    "steps": []
  },
  "schema_version": 1,
  "sim": {
    "dt_ms": 0.1,
    "seed": 42
  }
}
```

The SHA-256 of these exact bytes (including the trailing `\n`), computed independently with Python's `hashlib`:

```
sha256:71f58220689094a7c93b7150f9bcf2c2bc319b13d248e1fc80e9ad8ede865a75
```

If the golden JSON test passes but this hash test fails, your SHA-256 is wrong. Fix the SHA-256 and **never** update the constant. If the JSON differs, fix the code, not the fixture, unless the difference is CRLF from the Windows mount (section 17).

Example of a group, for reference only (not part of the golden file; groups.rs builds it):
```json
"groups": {
  "core": {
    "label": "Core circuit",
    "members": ["exc"],
    "params": {
      "tau": { "bindings": [{"node": "exc", "param": "tau_m"}], "dim": [1, 0, 0], "unit_label": "ms", "value": 30.0 }
    },
    "ports": {
      "drive": { "dir": "In",  "inner": {"node": "exc", "port": "i_syn"},  "ty": "Current" },
      "out":   { "dir": "Out", "inner": {"node": "exc", "port": "spikes"}, "ty": "Spikes" }
    }
  }
}
```

---

## 5. IDs (`id.rs`)

```rust
pub const MAX_ID_LEN: usize = 64;
pub fn is_valid_id(s: &str) -> bool
pub fn slugify(label: &str, fallback: &str) -> String
pub fn make_id(doc: &Document, label: &str, fallback: &str) -> String
```
- `is_valid_id`: length from 1 to `MAX_ID_LEN`. The first char is `a..=z`. Every other char is `a..=z`, `0..=9` or `_`.
- `slugify`:
  1. Map each char: an ASCII alphanumeric becomes its lowercase form; every other char (including all non-ASCII) becomes `_`.
  2. Collapse runs of `_` into one `_`.
  3. Trim `_` from both ends.
  4. Truncate to 48 chars and trim trailing `_` again.
  5. If the result is empty, return `fallback`.
  6. If the first char is a digit, return `format!("{fallback}_{s}")`.
  The `fallback` must itself be a valid ID. Callers use `"pop"`, `"proj"`, `"inst"`, `"grp"`.
- `make_id`: `base = slugify(label, fallback)`. If `!doc.contains_id(&base)`, return `base`. Otherwise, for `n` in `2..`, take the first `format!("{base}_{n}")` that is not contained.
- Unit tests (as a table):
  | input | fallback | expected |
  |---|---|---|
  | `"Excitatory"` | pop | `excitatory` |
  | `"Poisson input"` | pop | `poisson_input` |
  | `"  L2/3 Pyramidal!! "` | pop | `l2_3_pyramidal` |
  | `"123abc"` | pop | `pop_123abc` |
  | `""` | pop | `pop` |
  | `"!!!"` | proj | `proj` |
  | `"Ünïcode"` | pop | `n_code` |
  | 100 × `"a"` | pop | 48 × `"a"` |
  Also test: `is_valid_id` rejects `""`, `"Exc"`, `"1a"`, `"a-b"` and a 65-char ID, and accepts `"a"` and `"in_to_exc"`. `make_id` on a document that already contains `exc` returns `exc_2` for the label "exc", and returns `exc_3` when `exc_2` is also present.

---

## 6. SHA-256 (`sha256.rs`)

```rust
pub fn sha256(data: &[u8]) -> [u8; 32]
pub fn sha256_hex(data: &[u8]) -> String   // "sha256:" + 64 lowercase hex chars
```
Implement FIPS 180-4 directly:
- Pad: append `0x80`, then zero bytes until `len % 64 == 56`, then the message bit length as a `u64` big-endian.
- For each 64-byte block: `w[0..16]` are big-endian `u32` words. For `t` in 16..64: `w[t] = σ1(w[t-2]) + w[t-7] + σ0(w[t-15]) + w[t-16]` (wrapping), where `σ0(x) = rotr7 ^ rotr18 ^ shr3` and `σ1(x) = rotr17 ^ rotr19 ^ shr10`.
- 64 rounds: `T1 = h + Σ1(e) + Ch(e,f,g) + K[t] + w[t]` and `T2 = Σ0(a) + Maj(a,b,c)`, where `Σ0 = rotr2 ^ rotr13 ^ rotr22`, `Σ1 = rotr6 ^ rotr11 ^ rotr25`, `Ch = (e&f) ^ (!e&g)` and `Maj = (a&b) ^ (a&c) ^ (b&c)`. Then shift: `h=g, g=f, f=e, e=d+T1, d=c, c=b, b=a, a=T1+T2`. Add the result into H. All arithmetic is `wrapping_add`.
- Output: H words as big-endian bytes.

Initial H:
```
0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19
```
K:
```
0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2
```
Unit tests (hex without the prefix; compare against `sha256_hex(...)[7..]`):
- `""` gives `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`
- `"abc"` gives `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad`
- `"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"` gives `248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1`
- 1,000,000 × `b'a'` gives `cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0`
- A 64-byte input and a 55-byte input (padding edge cases) give the same result in two calls (determinism), and their outputs differ from each other.

---

## 7. Errors (`error.rs`)

```rust
use bionet_core::{ir::Kind, ports::{PortDir, PortType}, units::Dim};

#[derive(Clone, Debug, PartialEq)]
pub enum DocError {
    InvalidId { id: String },
    DuplicateId { id: String },
    NotFound { id: String },
    DanglingReference { from: String, to: String },
    StillReferenced { id: String, by: Vec<String> },
    UnknownComponent { node: String, component: String },
    WrongComponentKind { node: String, component: String, expected: Vec<Kind>, found: Kind },
    ZeroSize { node: String },
    UnknownPort { node: String, port: String },
    PortDirection { node: String, port: String, expected: PortDir },
    PortTypeMismatch { from: String, to: String, from_ty: PortType, to_ty: PortType },
    SynapseShape { component: String, reason: String },
    UnknownParam { node: String, param: String },
    UnknownState { node: String, state: String },
    UnitMismatch { group: String, param: String, target: String, expected: Dim, found: Dim },
    ParamOutOfRange { node: String, param: String, value: f64, min: Option<f64>, max: Option<f64> },
    NonFinite { what: String },
    InvalidValue { what: String, reason: String },
    NeuronOutOfRange { instrument: String, neuron: u32, size: u32 },
    ConnectivityInvalid { projection: String, reason: String },
    NodeInMultipleGroups { node: String, groups: Vec<String> },
    GroupCycle { group: String },
    GroupPortCycle { group: String, port: String },
    EndpointNotInGroup { group: String, node: String },
    ConflictingGroupBinding { node: String, param: String, groups: Vec<String> },
    DtTooLarge { component: String, dt_ms: f64, max_dt_ms: f64 },
    BatchFailed { index: usize, source: Box<DocError> },
}

#[derive(Clone, Debug, PartialEq)]
pub enum LoadError {
    Json(String),
    TooNew { found: u32, supported: u32 },
    MissingMigration { from: u32 },
    Migration { from: u32, reason: String },
    Invalid(DocError),
}
```
- Implement `std::fmt::Display` for both enums: one English line per variant that names every field, for example `PortTypeMismatch` gives `port type mismatch: {from} ({from_ty:?}) -> {to} ({to_ty:?})`. Implement `std::error::Error` for both. Tests match variants and never match Display text.
- String conventions, used everywhere:
  - `what` is a dotted path: `"sim.dt_ms"`, `"populations.<id>.params.<name>"`, `"projections.<id>.weight"`, `"projections.<id>.delay_ms"`, `"projections.<id>.conn.p"`, `"groups.<id>.params.<name>.value"`, `"protocol.duration_ms"`, `"protocol.steps[<i>].at_ms"`, `"instruments.<id>.neurons"`, `"batch"`.
  - Endpoint strings in `PortTypeMismatch.from`/`to`: `"<node>.<port>"` for population and group ports, `"syn:<component>.<port>"` for synapse ports (on the pre side `<port>` is `SynapseIo.pre_name`, which is `on_pre` when the synapse has no `In Spikes` port), `"instrument:<id>"` for an instrument input.
  - `DanglingReference.from` is the ID of the referring entity (or `"protocol"`). `to` is the missing ID.
- Error taxonomy:
  - **Identity**: InvalidId, DuplicateId, NotFound, DanglingReference, StillReferenced
  - **Catalog**: UnknownComponent, WrongComponentKind, SynapseShape, UnknownParam, UnknownState, UnknownPort
  - **Typing and units**: PortDirection, PortTypeMismatch, UnitMismatch
  - **Values**: ZeroSize, NonFinite, InvalidValue, ParamOutOfRange, NeuronOutOfRange, ConnectivityInvalid, DtTooLarge
  - **Structure**: NodeInMultipleGroups, GroupCycle, GroupPortCycle, EndpointNotInGroup, ConflictingGroupBinding
  - **Transaction**: BatchFailed
  - **Loading**: LoadError::*

---

## 8. Catalog (`catalog.rs`) and shared validation (`validate.rs`)

```rust
#[derive(Clone, Debug, Default)]
pub struct Catalog { components: BTreeMap<String, ComponentIr> }
impl Catalog {
    pub fn new() -> Self;
    pub fn insert(&mut self, c: ComponentIr);              // replaces an entry with the same id
    pub fn get(&self, id: &str) -> Option<&ComponentIr>;
    pub fn ids(&self) -> impl Iterator<Item = &str>;
}
```

`validate.rs`. Every function is `pub` and returns `Result<_, DocError>`, unless it says `Vec`:

```rust
pub const MAX_GROUP_DEPTH: usize = 16;
pub struct ResolvedPort { pub pop: String, pub port: PortDecl }
/// D11: the pre side always accepts PortType::Spikes; `pre_name` only labels it in errors.
#[derive(Clone, Debug, PartialEq)]
pub struct SynapseIo { pub pre_name: String, pub post: PortDecl }

pub fn find_param<'a>(c: &'a ComponentIr, name: &str) -> Option<&'a ParamDecl>;
pub fn find_state<'a>(c: &'a ComponentIr, name: &str) -> Option<&'a StateDecl>;
pub fn find_port<'a>(c: &'a ComponentIr, name: &str) -> Option<&'a PortDecl>;
pub fn synapse_ports(c: &ComponentIr) -> Result<SynapseIo, DocError>;
pub fn delay_steps(delay_ms: f64, dt_ms: f64) -> f64;   // round_ties_away(delay_ms / dt_ms), BNSS rounding
pub fn pop_component<'a>(doc: &Document, cat: &'a Catalog, pop_id: &str) -> Result<&'a ComponentIr, DocError>;
pub fn resolve_endpoint(doc: &Document, cat: &Catalog, owner: &str, ep: &Endpoint) -> Result<ResolvedPort, DocError>;
pub fn check_finite(what: String, x: f64) -> Result<(), DocError>;
pub fn check_param_overrides(node: &str, comp: &ComponentIr, params: &BTreeMap<String, f64>, path_prefix: &str) -> Result<(), DocError>;
pub fn check_connectivity_local(proj_id: &str, c: &Connectivity) -> Result<(), DocError>;
pub fn check_population(cat: &Catalog, id: &str, p: &Population) -> Result<(), DocError>;
pub fn check_projection(doc: &Document, cat: &Catalog, id: &str, p: &Projection) -> Result<(String, String), DocError>; // (pre_pop, post_pop)
pub fn check_instrument(doc: &Document, cat: &Catalog, id: &str, i: &Instrument) -> Result<(), DocError>;
pub fn check_group(doc: &Document, cat: &Catalog, id: &str) -> Vec<DocError>;  // doc already contains the candidate group
pub fn check_set_param_target(doc: &Document, cat: &Catalog, node: &str, name: &str) -> Result<(), DocError>;
pub fn check_protocol(doc: &Document, cat: &Catalog, p: &Protocol) -> Result<(), DocError>;
```

Exact semantics:

- **synapse_ports(c)** (D11), in this order:
  1. `outs` = the ports with `dir == Out && ty != Spikes`. If `outs.len() != 1`, return `SynapseShape{component: c.id, reason: "synapse must have exactly one Out port that is not of type Spikes"}`.
  2. `spike_ins` = the ports with `dir == In && ty == Spikes` (declaration order). `has_on_pre = c.events.iter().any(|r| matches!(r.trigger, Trigger::OnPre))` (`use bionet_core::ir::Trigger`). If `!has_on_pre && spike_ins.is_empty()`, return `SynapseShape{.., reason: "synapse cannot receive presynaptic spikes: it needs an OnPre event rule or an In port of type Spikes"}`.
  3. Return `SynapseIo{pre_name, post: outs[0].clone()}`, where `pre_name` is the name of `spike_ins[0]` if there is one, else `"on_pre"`. Never require an `In Spikes` port; extra `In` ports of any type are allowed.
- **delay_steps(delay_ms, dt_ms)**: `(delay_ms / dt_ms).round()`. `f64::round` rounds half-way cases away from zero, which is exactly refengine's `round_ties_away` (section 3.4). Divide exactly like that (no `delay_ms * (1.0 / dt_ms)`): `0.15 / 0.1 = 1.4999999999999998` gives 1, `0.05 / 0.1 = 0.5` gives 1, `0.04 / 0.1` gives 0.
- **pop_component**: the pop must exist, else `NotFound{id}`. `cat.get(&pop.component)`, else `UnknownComponent{node: pop_id, component}`.
- **resolve_endpoint(doc, cat, owner, ep)**: an internal recursive helper with a `depth` argument that starts at 0.
  1. If `depth > MAX_GROUP_DEPTH`, return `GroupPortCycle{group: ep.node, port: ep.port}`.
  2. If `ep.node` is a population: `comp = pop_component(...)`, `port = find_port(comp, &ep.port)`, else `UnknownPort{node: ep.node, port: ep.port}`. Return `ResolvedPort{pop: ep.node, port: port.clone()}`.
  3. Else if `ep.node` is a group: `gp = group.ports.get(&ep.port)`, else `UnknownPort`. `r = resolve(&gp.inner, depth+1)?`. If `r.port.dir != gp.dir`, return `PortDirection{node: ep.node, port: ep.port, expected: gp.dir}`. If `r.port.ty != gp.ty`, return `PortTypeMismatch{from: "<ep.node>.<ep.port>", to: "<r.pop>.<r.port.name>", from_ty: gp.ty, to_ty: r.port.ty}`. Return `r`.
  4. Else return `DanglingReference{from: owner, to: ep.node}`.
- **check_finite**: if `x.is_finite()`, Ok; else `NonFinite{what}`.
- **check_param_overrides**: for each `(name, v)` in key order: `find_param(comp, name)`, else `UnknownParam{node, param: name}`. Then `check_finite(format!("{path_prefix}.params.{name}"), v)`.
- **check_connectivity_local**: for `FixedProb{p}`: `p` must be finite (else `NonFinite{what: "projections.<id>.conn.p"}`) and in `[0,1]`, else `ConnectivityInvalid{projection, reason: "p must be in [0, 1]"}`. For `FixedInDegree{k}`: `k >= 1`, else `ConnectivityInvalid{.., reason: "k must be >= 1"}`. Other variants: Ok.
- **check_population(cat, id, p)**:
  1. `comp = cat.get(&p.component)`, else `UnknownComponent{node: id, component}`.
  2. `comp.kind` is `Neuron` or `Input`, else `WrongComponentKind{node: id, component, expected: vec![Kind::Neuron, Kind::Input], found}`.
  3. `p.size >= 1`, else `ZeroSize{node: id}`.
  4. `check_param_overrides(id, comp, &p.params, "populations.<id>")`.
- **check_projection(doc, cat, id, p)**, in this order:
  1. `pre = resolve_endpoint(doc, cat, id, &p.pre)?`. If `pre.port.dir != Out`, return `PortDirection{node: p.pre.node, port: p.pre.port, expected: Out}`.
  2. `post = resolve_endpoint(doc, cat, id, &p.post)?`. If `post.port.dir != In`, return `PortDirection{.., expected: In}`.
  3. `syn = cat.get(&p.synapse)`, else `UnknownComponent{node: id, component: p.synapse}`. If `syn.kind != Synapse`, return `WrongComponentKind{node: id, component, expected: vec![Kind::Synapse], found}`.
  4. `io = synapse_ports(syn)?`.
  5. If `pre.port.ty != Spikes`, return `PortTypeMismatch{from: "<p.pre.node>.<p.pre.port>", to: "syn:<syn.id>.<io.pre_name>", from_ty: pre.port.ty, to_ty: Spikes}`.
  6. If `io.post.ty != post.port.ty`, return `PortTypeMismatch{from: "syn:<syn.id>.<io.post.name>", to: "<p.post.node>.<p.post.port>", from_ty: io.post.ty, to_ty: post.port.ty}`.
  7. `check_finite("projections.<id>.weight", p.weight)`. `check_finite("projections.<id>.delay_ms", p.delay_ms)`. If `delay_ms < 0`, return `InvalidValue{what: "projections.<id>.delay_ms", reason: "must be >= 0"}`. (Only these dt-independent checks run here, so commands use them too. The dt-dependent delay rule and the builtin weight sign rule run only in compile, step 7, because `dt_ms` can change after the projection was added (`SetSim`), and an undo must never be blocked by a dt edit.)
  8. `check_connectivity_local(id, &p.conn)`. `check_param_overrides(id, syn, &p.params, "projections.<id>")`.
  9. Return `(pre.pop, post.pop)`.
- **check_instrument(doc, cat, id, i)**:
  - `SpikeRaster{target}`: `r = resolve_endpoint(doc, cat, id, target)?`. If `r.port.dir != Out`, return `PortDirection{node: target.node, port: target.port, expected: Out}`. If `r.port.ty != Spikes`, return `PortTypeMismatch{from: "<target.node>.<target.port>", to: "instrument:<id>", from_ty: r.port.ty, to_ty: Spikes}`.
  - `StateProbe{target, state, neurons}`: the target must be a population, else `DanglingReference{from: id, to: target}`. `comp = pop_component(...)?`. `find_state(comp, state)`, else `UnknownState{node: target, state}`. If `neurons` is empty, return `InvalidValue{what: "instruments.<id>.neurons", reason: "must not be empty"}`. For each `n` with `n >= pop.size`, return `NeuronOutOfRange{instrument: id, neuron: n, size}` (the first such `n` in set order).
- **check_group(doc, cat, id) -> Vec<DocError>**: `g = &doc.groups[id]`. Collect all errors, in this order:
  1. Each member `m` (set order): `m == id` gives `GroupCycle{group: id}`. If `!doc.contains_id(m)`, `DanglingReference{from: id, to: m}`. If `doc.group_containing(m).len() > 1`, `NodeInMultipleGroups{node: m, groups}`.
  2. Cycle: walk upward from `id` using "parent = the first group whose members contain X" with a visited set. If `id` is reached again, or the depth exceeds `MAX_GROUP_DEPTH`, return `GroupCycle{group: id}`. Report it once.
  3. Each port `(name, gp)`: `!is_valid_id(name)` gives `InvalidId{id: name}`. If `!doc.is_inside(id, &gp.inner.node)`, `EndpointNotInGroup{group: id, node: gp.inner.node}`. Otherwise call `resolve_endpoint(doc, cat, id, &Endpoint{node: id, port: name})` (this checks dir and type through the group port) and push any error.
  4. Each param `(name, gp)`: `!is_valid_id(name)` gives `InvalidId`. If `check_finite("groups.<id>.params.<name>.value", gp.value)` fails, push the error. For each binding `b`: if `!doc.is_inside(id, &b.node)`, `EndpointNotInGroup{group: id, node: b.node}`. Otherwise get the component of `b.node`: a population uses its component, a projection uses its synapse, anything else gives `DanglingReference{from: id, to: b.node}`. A missing component gives `UnknownComponent`. `decl = find_param(comp, &b.param)`, else `UnknownParam{node: b.node, param: b.param}`. If `decl.dim != gp.dim`, `UnitMismatch{group: id, param: name, target: "<b.node>.<b.param>", expected: gp.dim, found: decl.dim}`.
- **check_set_param_target(doc, cat, node, name)**: a population uses `pop_component` and needs `find_param`, else `UnknownParam`. A projection uses the synapse component from the catalog (`UnknownComponent` if missing) and needs `find_param`. A group needs `groups[node].params.contains_key(name)`, else `UnknownParam`. Anything else is `NotFound{id: node}`.
- **check_protocol(doc, cat, p)**: `check_finite("protocol.duration_ms")`, and `duration_ms > 0`, else `InvalidValue{reason: "must be > 0"}`. For each step `i`: `at_ms` must be finite and `0 <= at_ms <= duration_ms`, else `InvalidValue{what: "protocol.steps[i].at_ms", reason: "must be within [0, duration_ms]"}`. It must be non-decreasing against the previous step, else `InvalidValue{.., reason: "steps must be sorted by at_ms"}`. The action `SetParam{node, name, value}` needs `check_set_param_target`, and `check_finite("protocol.steps[i].value", value)`. Return the first error.

---

## 9. Commands (`command.rs`)

```rust
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Command {
    SetMeta { title: String, description: String },
    SetSim { sim: SimSettings },
    AddPopulation { id: String, population: Population },
    RemovePopulation { id: String },
    SetPopulationSize { id: String, size: u32 },
    SetLabel { id: String, label: String },
    SetParam { node: String, name: String, value: Option<f64> },   // None = clear override
    AddProjection { id: String, projection: Projection },
    RemoveProjection { id: String },
    SetWeight { id: String, weight: f64 },
    SetDelay { id: String, delay_ms: f64 },
    SetConnectivity { id: String, conn: Connectivity },
    AddInstrument { id: String, instrument: Instrument },
    RemoveInstrument { id: String },
    AddGroup { id: String, group: Group },
    RemoveGroup { id: String },
    ReplaceGroup { id: String, group: Group },
    SetProtocol { protocol: Protocol },
    Batch { label: String, commands: Vec<Command> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MergeKey { Param { node: String, name: String }, Weight { id: String }, Delay { id: String } }

impl Command {
    pub fn apply(&self, doc: &mut Document, cat: &Catalog) -> Result<Command, DocError>;
    pub fn merge_key(&self) -> Option<MergeKey>;    // SetParam / SetWeight / SetDelay only
    pub fn describe(&self) -> String;               // short UI history label, see below
}
pub fn remove_cascade(doc: &Document, id: &str) -> Result<Command, DocError>;
```

Wire examples (the scripting and LLM format; keys can appear in any order on input):
```json
{"op": "set_param", "node": "exc", "name": "tau_m", "value": 18.0}
{"op": "add_population", "id": "inh", "population": {"label": "Inhibitory", "component": "bionet.lif", "size": 25, "params": {}}}
{"op": "batch", "label": "add inhibition", "commands": [ ... ]}
```

### apply: preconditions, mutation and inverse

General rules:
- **Validate everything first, then mutate.** If validation fails, return Err with `doc` untouched.
- Every incoming `f64` passes through `canon_f64` before it is stored (param values, weight, delay, dt, conn `p`, group param values, protocol times and values). For `AddPopulation`, `AddProjection`, `AddGroup`, `ReplaceGroup` and `SetProtocol`, normalise a cloned payload first, then validate and store that clone.
- New IDs: `is_valid_id(id)`, else `InvalidId`. `!doc.contains_id(id)`, else `DuplicateId`.

| Command | Preconditions (first failure returned) | Mutation | Inverse returned |
|---|---|---|---|
| `SetMeta{title, description}` | none | replace `meta` | `SetMeta{old title, old description}` |
| `SetSim{sim}` | `dt_ms` finite (`NonFinite{"sim.dt_ms"}`) and `> 0` (`InvalidValue{"sim.dt_ms","must be > 0"}`) | replace `sim` | `SetSim{old}` |
| `AddPopulation{id, population}` | new-ID rules; `check_population` | insert | `RemovePopulation{id}` |
| `RemovePopulation{id}` | must be a population (`NotFound`); `references_to(id)` must be empty, else `StillReferenced{id, by}` | remove | `AddPopulation{id, population: removed}` |
| `SetPopulationSize{id, size}` | must be a population; `size >= 1` (`ZeroSize`); every StateProbe targeting `id` has all neurons `< size`, else `NeuronOutOfRange` | set | `SetPopulationSize{id, old}` |
| `SetLabel{id, label}` | `doc.label_mut(id)` exists, else `NotFound` | set | `SetLabel{id, old}` |
| `SetParam{node, name, value}` | `check_set_param_target`; if `Some(v)`, `check_finite("<kind>.<node>.params.<name>", v)`, where `<kind>` is `populations`/`projections`/`groups`; for a group, `value` must be `Some`, else `InvalidValue{what: "groups.<node>.params.<name>.value", reason: "group params cannot be cleared"}` | population or projection: `Some(v)` inserts the override, `None` removes it; group: `params[name].value = v` | `SetParam{node, name, value: old}`, where `old` is `Option<f64>`: the previous override, or `None` if absent (for a group, always `Some(old_value)`) |
| `AddProjection{id, projection}` | new-ID rules; `check_projection` | insert | `RemoveProjection{id}` |
| `RemoveProjection{id}` | must be a projection; `references_to` empty | remove | `AddProjection{id, projection: removed}` |
| `SetWeight{id, weight}` | must be a projection; finite | set | `SetWeight{id, old}` |
| `SetDelay{id, delay_ms}` | must be a projection; finite, `>= 0` | set | `SetDelay{id, old}` |
| `SetConnectivity{id, conn}` | must be a projection; `check_connectivity_local` | set | `SetConnectivity{id, old}` |
| `AddInstrument{id, instrument}` | new-ID rules; `check_instrument` | insert | `RemoveInstrument{id}` |
| `RemoveInstrument{id}` | must be an instrument; `references_to` empty | remove | `AddInstrument{id, instrument: removed}` |
| `AddGroup{id, group}` | new-ID rules; then `let mut next = doc.clone(); next.groups.insert(id, group)`; `check_group(&next, cat, id)` must be empty, else return its first error | `*doc = next` | `RemoveGroup{id}` |
| `RemoveGroup{id}` | must be a group; `references_to(id)` empty (this covers projections and rasters that use its ports, parent membership and protocol) | remove (members stay in the document, ungrouped) | `AddGroup{id, group: removed}` |
| `ReplaceGroup{id, group}` | must be a group; clone `next` with the replacement; `check_group(&next, cat, id)` empty. Do **not** check external references to its ports: compile reports dangling ones, and `remove_cascade` depends on this. | `*doc = next` | `ReplaceGroup{id, group: old}` |
| `SetProtocol{protocol}` | `check_protocol` | replace | `SetProtocol{old}` |
| `Batch{label, commands}` | `commands` non-empty, else `InvalidValue{what: "batch", reason: "empty batch"}` | apply each in order, pushing its inverse onto `invs`. On an error at index `i`: apply `invs` in reverse order (`.expect("batch rollback failed: invariant violated")`), then return `BatchFailed{index: i, source: Box::new(e)}` | `Batch{label, commands: invs reversed}` |

`merge_key`: `SetParam{node,name,..}` gives `Param{node,name}`; `SetWeight{id,..}` gives `Weight{id}`; `SetDelay{id,..}` gives `Delay{id}`; everything else gives `None`.

`describe` (exact formats): `"Set {node}.{name}"`, `"Set weight of {id}"`, `"Set delay of {id}"`, `"Add {id}"` (for every Add*), `"Remove {id}"` (for every Remove*), `"Rename {id}"`, `"Resize {id}"`, `"Edit group {id}"` (ReplaceGroup), `"Set connectivity of {id}"`, `"Edit metadata"`, `"Edit simulation settings"`, `"Edit protocol"`, and the label itself for a Batch.

### `remove_cascade(doc, id) -> Result<Command, DocError>`

Builds one `Batch` that deletes `id` and everything that would dangle. It is pure and does not mutate.
1. `kind = doc.kind_of(id)`, else `NotFound`.
2. `gone: BTreeSet<String> = {id}`. `stripped: BTreeSet<Endpoint>` holds the group ports that will disappear. Repeat until neither set grows:
   - Add every projection whose `pre.node` or `post.node` is in `gone`, or whose `pre`/`post` is in `stripped`.
   - Add every instrument whose target node is in `gone` (StateProbe `target`, SpikeRaster `target.node`), or whose SpikeRaster `target` is in `stripped`.
   - For every group `gid` not in `gone`, for each port `(pname, gp)` with `gp.inner.node` in `gone` or `gp.inner` in `stripped`, insert `Endpoint{node: gid, port: pname}` into `stripped`.
3. Let `leaves` = the IDs in `gone` whose kind is Projection or Instrument (this includes `id` itself when the root is a projection or instrument). Build `commands` in **exactly** this order. The two-phase group edit is required so that **undoing** the batch (inverses applied in reverse) re-validates successfully at every step:
   a. **Group phase 1**: for each group `gid` not in `gone` (key order), clone it into `phase1[gid]`. In the clone, `members.retain(|m| !leaves.contains(m))`, and in every param `bindings.retain(|b| !leaves.contains(&b.node))`. Ports are untouched. If the clone differs from the document's group, push `ReplaceGroup{id: gid, group: clone}`.
   b. If any protocol step's action node is in `gone`, push `SetProtocol` with those steps removed.
   c. Push `RemoveInstrument` for each instrument ID in `gone` (sorted).
   d. Push `RemoveProjection` for each projection ID in `gone` (sorted).
   e. **Group phase 2**: for each group `gid` not in `gone` (key order), clone `phase1[gid]` (not the document's group). Drop the ports whose `Endpoint{gid, pname}` is in `stripped`, apply `members.retain(|m| m != id)`, and in every param `bindings.retain(|b| b.node != id)`. If the clone differs from `phase1[gid]`, push `ReplaceGroup{id: gid, group: clone}`.
   f. If `kind == Population`, push `RemovePopulation{id}`. If `kind == Group`, push `RemoveGroup{id}`. (A projection or instrument root was already removed in c or d.)
   Why this order: phase 1 never touches ports, so every remaining port still has its inner node as a member. Phase 2 removes the root's membership together with every port that points at it, so `check_group` stays satisfied. In undo order, the root comes back first, then the ports, then the projections and instruments that use those ports, then the memberships and bindings.
4. Return `Batch{label: format!("Remove {id}"), commands}`.
5. Unit-level expectation: for the sample and `exc`, the result is `[RemoveInstrument raster_exc, RemoveInstrument vprobe_exc, RemoveProjection in_to_exc, RemovePopulation exc]` (no groups and no protocol steps, so no group or protocol commands appear).

---

## 10. Editor, log, undo/redo, merging (`editor.rs`)

```rust
pub const MAX_UNDO: usize = 10_000;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome { Applied, Merged, NoOp }
#[derive(Clone, Debug)]
struct LogEntry { forward: Command, inverse: Command }
#[derive(Clone, Debug)]
pub struct Editor { doc: Document, undo: Vec<LogEntry>, redo: Vec<LogEntry>, sealed: bool }

impl Editor {
    pub fn new(doc: Document) -> Self;                 // sealed = true
    pub fn doc(&self) -> &Document;
    pub fn into_document(self) -> Document;
    pub fn hash(&self) -> String;                      // doc.content_hash()
    pub fn execute(&mut self, cmd: Command, cat: &Catalog) -> Result<Outcome, DocError>;
    pub fn undo(&mut self, cat: &Catalog) -> Result<bool, DocError>;   // Ok(false) = nothing to undo
    pub fn redo(&mut self, cat: &Catalog) -> Result<bool, DocError>;
    pub fn seal(&mut self);                            // sealed = true
    pub fn can_undo(&self) -> bool; pub fn can_redo(&self) -> bool;
    pub fn undo_len(&self) -> usize; pub fn redo_len(&self) -> usize;
    pub fn history(&self) -> Vec<&Command>;            // forward commands, oldest first (replay script)
    pub fn undo_label(&self) -> Option<String>; pub fn redo_label(&self) -> Option<String>; // describe()
}
```
Algorithms:
- **execute**:
  1. `inverse = cmd.apply(&mut self.doc, cat)?` (on Err, nothing changed).
  2. If `inverse == cmd`, return `Ok(NoOp)`: stacks untouched, `sealed` unchanged.
  3. `self.redo.clear()`.
  4. If `!self.sealed`, and `cmd.merge_key().is_some()`, and `self.undo.last()` exists with `last.forward.merge_key() == cmd.merge_key()`: set `last.forward = cmd`, keep `last.inverse`, and the outcome is `Merged`. Otherwise push `LogEntry{forward: cmd, inverse}`; the outcome is `Applied`. If `undo.len() > MAX_UNDO`, `undo.remove(0)`.
  5. `self.sealed = false`. Return the outcome.
- **undo**: `let Some(e) = self.undo.pop() else { return Ok(false) }`. `match e.inverse.apply(&mut self.doc, cat)`: on `Err(x)`, push `e` back and return `Err(x)`. On `Ok(_)`, push `e` to `redo`, set `sealed = true` and return `Ok(true)`.
- **redo**: pop from `redo`. `new_inv = e.forward.apply(...)`; on Err, push it back to `redo` and return Err. Otherwise push `LogEntry{forward: e.forward, inverse: new_inv}` to `undo`, set `sealed = true` and return `Ok(true)`.

---

## 11. Migration (`migrate.rs`)

```rust
pub struct Migration { pub from: u32, pub name: &'static str, pub apply: fn(serde_json::Value) -> Result<serde_json::Value, String> }
pub const MIGRATIONS: &[Migration] = &[Migration { from: 0, name: "v0_population_list_to_map", apply: migrate_v0_to_v1 }];
impl Document { pub fn from_json(s: &str) -> Result<Document, LoadError>; }
```
- The example legacy format (v0) has no `schema_version` key, `populations` is an **array** of objects that each carry `"id"`, and the size field is called `"n"`. Everything else is the same as v1.
- `migrate_v0_to_v1(v)`:
  1. The root must be an object, else `Err("document is not a JSON object")`.
  2. Remove `"populations"`, else `Err("missing populations")`. It must be an array, else `Err("v0 populations must be an array")`.
  3. For each entry: it must be an object (`"population entry is not an object"`). Remove `"id"`, which must be a string (`"population without string id"`). The ID must not already be in the new map (`format!("duplicate population id {id}")`). Remove `"n"` (`format!("population {id} missing n")`) and insert it as `"size"`. Insert the entry into a new `Map` under `id`.
  4. Put `"populations"` back as that object, and set `"schema_version"` to `1`. Return it.
- `from_json(s)`:
  1. `v: Value = serde_json::from_str(s)`, mapping errors to `LoadError::Json(e.to_string())`.
  2. `ver = v.get("schema_version")`: if absent, 0. If present, it must satisfy `as_u64()` and fit in a `u32`, else `Json("schema_version must be a non-negative integer")`.
  3. If `ver > CURRENT_SCHEMA_VERSION`, return `TooNew{found: ver, supported: CURRENT}`.
  4. While `ver < CURRENT`: `m = MIGRATIONS.iter().find(|m| m.from == ver)`, else `MissingMigration{from: ver}`. `v = (m.apply)(v)`, mapping errors to `Migration{from: ver, reason}`. `ver += 1`. Then set `v["schema_version"] = ver`; the loader enforces this even if a migration forgot it.
  5. `doc: Document = serde_json::from_value(v)`, mapping errors to `Json`.
  6. `doc.check_ids()`, mapping errors to `Invalid`. Return `doc`.
- `tests/fixtures/v0_legacy.json` (exact content; LF):
```json
{
  "groups": {},
  "instruments": {},
  "meta": {
    "description": "",
    "title": "Legacy"
  },
  "populations": [
    {
      "component": "test.lif",
      "id": "exc",
      "label": "Exc",
      "n": 10,
      "params": {
        "tau_m": 12.0
      }
    }
  ],
  "projections": {},
  "protocol": {
    "duration_ms": 500.0,
    "steps": []
  },
  "sim": {
    "dt_ms": 0.1,
    "seed": 7
  }
}
```
  The expected result: `Document { schema_version: 1, meta {title "Legacy", description ""}, sim {0.1, 7}, populations {"exc": Population{label "Exc", component "test.lif", size 10, params {"tau_m": 12.0}}}, everything else empty, protocol {500.0, []} }`.

---

## 12. Compile to `NetworkSpec` (`compile.rs`)

```rust
#[derive(Clone, Debug)]
pub struct RasterPlan { pub instrument: String, pub pop: String, pub port: String }
#[derive(Clone, Debug)]
pub struct ProbePlan { pub instrument: String, pub pop: String, pub state: String, pub neurons: Vec<u32> }
impl ProbePlan { pub fn to_proto(&self) -> bionet_proto::Command /* Command::Probe{pop, state, neurons} */; }
#[derive(Clone, Debug)]
pub struct CompiledNetwork {
    pub spec: bionet_proto::NetworkSpec,
    pub components: Vec<String>,     // sorted, unique: every component the engine must LoadComponent
    pub rasters: Vec<RasterPlan>,    // instrument key order
    pub probes: Vec<ProbePlan>,      // instrument key order, neurons ascending
    pub duration_ms: f64,
    pub source_hash: String,         // doc.content_hash()
}
/// Builtin conductance synapses: ProjSpec.weight is a conductance and must be >= 0 (refengine 3.5, InvalidWeight).
pub const NONNEG_WEIGHT_SYNAPSES: [&str; 2] = ["bionet.exp_cond", "bionet.exp_cond_stdp"];
pub fn compile(doc: &Document, cat: &Catalog) -> Result<CompiledNetwork, Vec<DocError>>;
impl Document { pub fn compile(&self, cat: &Catalog) -> Result<CompiledNetwork, Vec<DocError>> { compile(self, cat) } }
```
Algorithm. Collect **all** errors; never stop at the first one.
1. `errs = vec![]`. If `doc.check_ids()` fails, push the error.
2. Sim: if `dt_ms` is not finite, push `NonFinite{"sim.dt_ms"}`. If `dt_ms <= 0`, push `InvalidValue{"sim.dt_ms","must be > 0"}`. `dt_ok` = neither was pushed.
3. Groups: for each `gid` (key order), `errs.extend(check_group(doc, cat, gid))`.
4. Group overrides: `ov: BTreeMap<(String, String), (f64, String /*group*/)>`. For each group `gid`, each param `(pname, gp)`, each binding `b`: if `(b.node, b.param)` already exists from a different group, push `ConflictingGroupBinding{node, param, groups: sorted [existing, gid]}`. Otherwise insert `(gp.value, gid)`. (check_group has already reported dim, unknown-param and dangling errors; do not re-check them here.)
5. `used: BTreeSet<String>` holds the component IDs.
6. Populations (key order): `match check_population(cat, id, p)`: on Err, push it and `continue`. Otherwise `comp`. `params = resolve(comp, id, &p.params, &ov)`. Insert `comp.id` into `used`. Push `PopSpec{id, size, component: comp.id, params}`.
   - `resolve(comp, node, own, ov) -> Vec<(String, f64)>`: for each `decl` in `comp.params` (declaration order), the value is `ov[(node, decl.name)].0`, else `own[decl.name]`, else `decl.default`. If `decl.min` is `Some(lo)` and `v < lo`, or `decl.max` is `Some(hi)` and `v > hi`, push `ParamOutOfRange{node, param, value: v, min, max}`. Push `(decl.name.clone(), v)`.
7. Projections (key order): `match check_projection(doc, cat, id, p)`: on Err, push it and `continue`. Otherwise `(pre, post)`. Look up the sizes `pre_n` and `post_n`. Connectivity sizes: `OneToOne` with `pre_n != post_n` gives `ConnectivityInvalid{projection: id, reason: "one_to_one requires equal sizes (pre <pre_n>, post <post_n>)"}`. `FixedInDegree{k}` with `k > pre_n` gives `ConnectivityInvalid{.., reason: "k (<k>) exceeds pre size (<pre_n>)"}`. Then, with `syn = cat.get(&p.synapse)` (present, since check_projection passed): if `NONNEG_WEIGHT_SYNAPSES.contains(&syn.id.as_str())` and `p.weight < 0.0`, push `InvalidValue{what: "projections.<id>.weight", reason: "must be >= 0 for builtin synapse <syn.id>"}`. If `dt_ok` and `delay_steps(p.delay_ms, dt_ms) < 1.0`, push `InvalidValue{what: "projections.<id>.delay_ms", reason: "round_ties_away(delay_ms / dt_ms) must be >= 1 (got <steps> steps at dt <dt_ms> ms)"}` (this matches the engines' `DelayTooShort`; `delay_ms` was already checked finite and `>= 0`). If any connectivity, weight or delay error was pushed for this projection, `continue`. Convert `conn` to `bionet_proto::Connectivity` (`AllToAll`, `FixedProb(p)`, `OneToOne`, `FixedInDegree(k)`). `params = resolve(syn, id, &p.params, &ov)`. Insert `syn.id` into `used`. Push `ProjSpec{id, pre, post, synapse: syn.id, conn, weight, delay_ms, params}`.
8. Instruments (key order): `check_instrument`: on Err, push it and `continue`. A SpikeRaster gives `RasterPlan{instrument: id, pop: resolved.pop, port: resolved.port.name}`, using `resolve_endpoint` again for the resolved pop. A StateProbe gives `ProbePlan{instrument: id, pop: target, state, neurons: neurons.iter().copied().collect()}`.
9. Protocol: `check_protocol`: on Err, push it.
10. dt against components: for each `c` in `used` (sorted), if `dt_ms > comp.max_dt_ms`, push `DtTooLarge{component: c, dt_ms, max_dt_ms}`. Skip this when `!dt_ok`.
11. Remove duplicate errors, keeping the first occurrence of each (O(n²) `contains` is fine).
12. If `errs` is non-empty, return `Err(errs)`. Otherwise return `Ok(CompiledNetwork{spec: NetworkSpec{dt_ms, seed, pops, projs}, components: used into a Vec, rasters, probes, duration_ms: protocol.duration_ms, source_hash: doc.content_hash()})`.

Expected compile of the sample (asserted in tests through `serde_json::to_value(&compiled.spec)`, because the proto types have no `PartialEq`):
- `dt_ms 0.1`, `seed 42`.
- `pops`, in this order:
  - `exc`: size 100, `test.lif`, params `[(tau_m,15.0),(v_rest,-65.0),(v_reset,-65.0),(v_th,-50.0),(c_m,250.0),(t_ref,2.0)]`.
  - `poisson_in`: size 50, `test.poisson`, params `[(rate,0.02)]`.
- `projs`: `in_to_exc`, pre `poisson_in`, post `exc`, synapse `test.exp_syn`, `FixedProb(0.1)`, weight 50.0, delay 1.5, params `[(tau_syn,5.0)]`.
- `components == ["test.exp_syn","test.lif","test.poisson"]`.
- `rasters == [{raster_exc, exc, spikes}]`.
- `probes == [{vprobe_exc, exc, v, [0,1,2]}]`.
- `probes[0].to_proto()` matches `bionet_proto::Command::Probe{pop:"exc", state:"v", neurons:[0,1,2]}` (check with `matches!` plus field compares).

---

## 13. View (`view.rs`)

```rust
pub const VIEW_SCHEMA_VERSION: u32 = 1;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)] #[serde(deny_unknown_fields)]
pub struct NodeView { pub pos: [f64; 2], pub collapsed: bool }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)] #[serde(deny_unknown_fields)]
pub struct ViewState { pub schema_version: u32, pub zoom: f64, pub pan: [f64; 2], pub nodes: BTreeMap<String, NodeView> }
impl Default for ViewState { /* VIEW_SCHEMA_VERSION, zoom 1.0, pan [0,0], nodes empty */ }
impl ViewState {
    pub fn to_json(&self) -> String;                                  // to_canonical_json
    pub fn from_json(s: &str) -> Result<ViewState, LoadError>;        // Json errors; TooNew if schema_version > VIEW_SCHEMA_VERSION
    pub fn prune(&mut self, doc: &Document);                          // drop nodes whose id !doc.contains_id
    pub fn set_pos(&mut self, id: &str, pos: [f64; 2]);               // inserts NodeView{pos, collapsed:false} if absent
    pub fn set_collapsed(&mut self, id: &str, collapsed: bool);       // inserts with pos [0,0] if absent
}
```
On-disk convention, documented in the module doc: `<name>.bionet.json` holds the document and `<name>.bionet-view.json` holds the view. bionet-doc does no file I/O itself; it only provides the strings.

---

## 14. Tests

Shared fixtures in `tests/suite/common.rs` (`pub` items; `main.rs` has `mod common;` plus every test module):
- `fn comp(id, kind, params: &[(&str, Dim, &str, f64, Option<f64>, Option<f64>)], states: &[(&str, Dim, &str)], ports: &[(&str, PortDir, PortType)], max_dt_ms: f64) -> ComponentIr`: `name = id`, `version "0.1.0"`, `rung 1`, `ParamDecl{live: true, doc: ""}`, `StateDecl{init: Expr::Num(0.0), doc: ""}`, `odes: vec![]`, `solver: Solver::ExpEuler`, `events: vec![]`, `differentiable: Differentiable::None`, `didactic: Didactic::default()`.
- `pub fn catalog() -> Catalog` with exactly these components. Fixture IDs use the `test.` prefix. Never give a fixture one of the reserved builtin IDs (`bionet.lif`, `bionet.poisson`, `bionet.exp_cond`, `bionet.exp_cond_stdp`) unless it mirrors that builtin's library shape (docs/plans/library.md). The only two that do are `bionet.exp_cond` and `bionet.exp_cond_stdp`, which exist for the builtin weight rule. The column "events" lists the triggers of `EventRule{trigger, effects: vec![]}` entries, set on the struct after `comp(..)` returns (`c.events = vec![..]`); "-" means none.
  | id | kind | params (name, dim, unit, default, min, max) in this order | states | ports | events | max_dt |
  |---|---|---|---|---|---|---|
  | `test.lif` | Neuron | tau_m TIME ms 20 [1,200]; v_rest VOLTAGE mV -65 -; v_reset VOLTAGE mV -65 -; v_th VOLTAGE mV -50 -; c_m CAPACITANCE pF 250 [1,10000]; t_ref TIME ms 2 [0,50] | v VOLTAGE mV | in i_syn Current; out spikes Spikes | - | 0.5 |
  | `test.poisson` | Input | rate RATE 1/ms 0.01 [0,1] | none | out spikes Spikes | - | 1.0 |
  | `test.rate_unit` | Neuron | tau TIME ms 10 [0.1,1000] | r RATE 1/ms | in i_syn Current; out r Rate | - | 1.0 |
  | `test.exp_syn` | Synapse | tau_syn TIME ms 5 [0.1,100] | i CURRENT pA | in pre Spikes; out i_out Current | - | 0.5 |
  | `test.cond_syn` | Synapse | tau_syn TIME ms 5 [0.1,100]; e_rev VOLTAGE mV 0 - | g CONDUCTANCE nS | in pre Spikes; in v_post Voltage; out g_out Conductance | - | 0.5 |
  | `test.bad_syn` | Synapse | none | none | out a Current; out b Current | OnPre | 0.5 |
  | `test.codegen_syn` | Synapse | tau_syn TIME ms 5 [0.1,100] | g CURRENT pA | out g Current | OnPre | 0.5 |
  | `test.no_pre_syn` | Synapse | none | g CURRENT pA | out g Current | - | 0.5 |
  | `bionet.exp_cond` | Synapse | tau_syn TIME ms 5 [0.1,100]; e_rev VOLTAGE mV 0 [-100,50] | g CONDUCTANCE nS; w CONDUCTANCE nS | in pre Spikes; in v_post Voltage; out i_syn Current | OnPre | 0.5 |
  | `bionet.exp_cond_stdp` | Synapse | tau_syn TIME ms 5 [0.1,100]; e_rev VOLTAGE mV 0 [-100,50]; tau_plus TIME ms 20 [1,200]; tau_minus TIME ms 20 [1,200]; a_plus CONDUCTANCE nS 0.01 [0,1]; a_minus CONDUCTANCE nS 0.012 [0,1]; w_min CONDUCTANCE nS 0 [0,100]; w_max CONDUCTANCE nS 5 [0,100] | g CONDUCTANCE nS; w CONDUCTANCE nS; x_pre NONE 1; y_post NONE 1 | in pre Spikes; in v_post Voltage; out i_syn Current | OnPre; OnPost | 0.5 |
- `pub fn sample_document() -> Document`: builds the exact sample from section 4 directly with struct literals (title, sim `{0.1, 42}`, the two populations, the projection, the two instruments, empty groups, protocol `{1000.0, []}`).
- `pub struct SplitMix64(pub u64)` with `next_u64` (`state += 0x9E3779B97F4A7C15`; `z = state`; `z = (z ^ z>>30) * 0xBF58476D1CE4E5B9`; `z = (z ^ z>>27) * 0x94D049BB133111EB`; `z ^ z>>31`; all wrapping), `below(n) = next_u64() % n`, `unit() = (next_u64() >> 11) as f64 / (1u64 << 53) as f64`, `chance(pct: u64) = below(100) < pct`, and `pick<T: Clone>(&mut self, v: &[T]) -> Option<T>`.

Test list. Every bullet is one `#[test]`, with the name shown:

**golden.rs**
- `sample_serializes_to_golden`: `sample_document().to_json() == include_str!("../fixtures/sample_v1.json").replace("\r\n", "\n")`.
- `sample_hash_constant`: `sample_document().content_hash() == "sha256:71f58220689094a7c93b7150f9bcf2c2bc319b13d248e1fc80e9ad8ede865a75"`.
- `golden_parses_to_sample`: `Document::from_json(fixture) == Ok(sample_document())`.

**roundtrip.rs**
- `doc_roundtrip_struct_and_bytes`: `from_json(to_json(d)) == d`, and re-serializing gives identical bytes. Run it on the sample and on the group document from groups.rs (expose `group_document()` in common.rs: the sample plus the `core` group from section 4, built by struct literal).
- `float_roundtrip_exact`: set the sample's weight to `0.1 + 0.2` and `1e-300`; round-trip equality holds.
- `integer_input_normalises`: hand-edit the fixture string, replacing `"weight": 50.0` with `"weight": 50`; `from_json` then `to_json` equals the fixture (canonical form).
- `unknown_field_rejected`: insert `"view": {},` after the opening `{` of the fixture; the result is `Err(LoadError::Json(_))`.
- `every_command_serde_roundtrip`: build one instance of **each** of the 19 `Command` variants (Batch containing two others). For each: `serde_json::from_str::<Command>(&canon::to_canonical_json(&c)) == c`. Also assert that the JSON of `SetParam` contains `"op": "set_param"`.
- `command_from_llm_json`: parse `{"op":"set_param","node":"exc","name":"tau_m","value":18.0}`, execute it on an Editor over the sample, and check that the override equals 18.0.

**hash.rs**
- `hash_independent_of_insertion_order`: Editor A executes AddPopulation `poisson_in`, AddPopulation `exc`, AddProjection, AddInstrument `raster_exc`, AddInstrument `vprobe_exc`. Editor B executes AddPopulation `exc`, AddPopulation `poisson_in`, AddInstrument `vprobe_exc`, AddProjection, AddInstrument `raster_exc`. Both start from `Document::new("LIF population driven by Poisson input")` after SetSim `{0.1, 42}`. Assert `to_json` is equal, the hash is equal, **and** both equal `sample_document().content_hash()`.
- `hash_changes_on_edit_and_restores`: SetParam `tau_m` 16.0 changes the hash; SetParam back to 15.0 restores the original hash exactly.
- `neg_zero_normalised`: SetWeight `-0.0` then SetWeight `0.0`; `to_json` is identical after each, and it contains `"weight": 0.0`.
- `view_does_not_affect_hash`: hash the sample, build a `ViewState` with positions for every ID, zoom 2.0 and a collapsed flag; the document hash is unchanged, and `sample.to_json()` does not contain `"pos"` or `"zoom"`.

**links.rs** (link type rejection; each test uses an Editor over the sample, and asserts that the hash is unchanged after the Err):
- `conductance_into_current_rejected`: AddProjection `bad` with poisson_in.spikes going to exc.i_syn via `test.cond_syn` gives `PortTypeMismatch{from_ty: Conductance, to_ty: Current, ..}`.
- `rate_into_spike_synapse_rejected`: first add a population `ru` (`test.rate_unit`, size 5). Then a projection from `ru.r` to `exc.i_syn` via `exp_syn` gives `PortTypeMismatch{from_ty: Rate, to_ty: Spikes, ..}`.
- `wrong_direction_rejected`: pre `exc.i_syn` gives `PortDirection{expected: PortDir::Out, ..}`. Post `exc.spikes` gives `PortDirection{expected: PortDir::In, ..}`.
- `unknown_port_rejected`: pre port `nope` gives `UnknownPort`.
- `unknown_synapse_rejected`: `test.missing` gives `UnknownComponent`.
- `neuron_as_synapse_rejected`: synapse `test.lif` gives `WrongComponentKind{found: Kind::Neuron, ..}`.
- `bad_synapse_shape_rejected`: `test.bad_syn` (two non-Spikes `Out` ports, even though it has an `OnPre` rule) gives `SynapseShape{component: "test.bad_syn", ..}`.
- `codegen_style_synapse_accepted`: `synapse_ports(cat.get("test.codegen_syn").unwrap())` is Ok with `pre_name == "on_pre"` and `post.name == "g"` (it has no `In Spikes` port, only `Out g` and an `OnPre` rule). AddProjection `cg` from `poisson_in.spikes` to `exc.i_syn` via `test.codegen_syn` (AllToAll, weight 1.0, delay 1.0, empty params) gives `Ok(Outcome::Applied)`, and the document then compiles. A projection from `ru.r` (after adding `ru` as in `rate_into_spike_synapse_rejected`) via `test.codegen_syn` gives `PortTypeMismatch{to: "syn:test.codegen_syn.on_pre", from_ty: Rate, to_ty: Spikes, ..}`.
- `synapse_without_pre_input_rejected`: `test.no_pre_syn` (no `OnPre` rule and no `In Spikes` port) gives `SynapseShape{component: "test.no_pre_syn", ..}`, both from `synapse_ports` directly and from AddProjection.
- `library_shaped_synapse_accepted`: `synapse_ports(cat.get("bionet.exp_cond"))` gives `pre_name == "pre"` and `post.name == "i_syn"` (the extra `In v_post: Voltage` port is allowed). The same for `bionet.exp_cond_stdp`.
- `raster_on_non_spike_port_rejected`: AddInstrument SpikeRaster on `exc.i_syn` gives `PortDirection`. On `ru.r` it gives `PortTypeMismatch{from_ty: Rate, to_ty: Spikes, ..}`.
- `valid_link_accepted`: a second exp_syn projection from `exc.spikes` to `exc.i_syn` (recurrent) gives `Ok(Outcome::Applied)`.

**commands.rs**
- `zero_size_rejected`: AddPopulation size 0 gives `ZeroSize`. SetPopulationSize 0 gives `ZeroSize`.
- `shrinking_below_probe_rejected`: SetPopulationSize `exc` 2 gives `NeuronOutOfRange{neuron: 2, size: 2, ..}`.
- `non_finite_rejected`: SetParam NaN gives `NonFinite`. SetWeight Inf gives `NonFinite`.
- `unknown_param_rejected`: SetParam `exc` `bogus` gives `UnknownParam`.
- `duplicate_and_invalid_ids`: AddPopulation `exc` gives `DuplicateId`. AddPopulation `Exc` gives `InvalidId`. AddInstrument with ID `in_to_exc` (an existing projection) gives `DuplicateId`.
- `remove_referenced_rejected`: RemovePopulation `exc` gives `StillReferenced{by: ["in_to_exc","raster_exc","vprobe_exc"], ..}` (exactly this order).
- `remove_cascade_then_undo`: `remove_cascade(doc, "exc")` returns a Batch whose commands are exactly `[RemoveInstrument raster_exc, RemoveInstrument vprobe_exc, RemoveProjection in_to_exc, RemovePopulation exc]`. Executing it leaves only `poisson_in`, and `undo_len() == 1`. Undo restores the sample hash.
- `batch_atomic`: Batch `[SetParam tau_m 16, SetWeight 10, AddPopulation size 0]` gives `BatchFailed{index: 2, ..}`, the document is unchanged (equality and hash) and `undo_len() == 0`. Without the bad command, the batch is `Applied` with `undo_len() == 1`, and one undo restores the original.
- `empty_batch_rejected`: gives `InvalidValue{what: "batch", ..}`.
- `noop_not_logged`: SetLabel `exc` "Excitatory" (unchanged) gives `Outcome::NoOp` with `undo_len() == 0`.
- `protocol_validation`: a SetProtocol with an unsorted step, a step beyond the duration, or `duration_ms` 0 gives `InvalidValue`. A valid step `{at_ms: 100.0, set_param exc tau_m 18.0}` gives `Applied`.

**undo.rs**
- `set_param_merges_until_sealed`: SetParam tau_m 16, 17, 18 gives `undo_len() == 1` (outcomes Applied, Merged, Merged). Undo returns tau_m to 15.0. Redo returns it to 18. After `seal()`, a SetParam 19 gives `undo_len() == 2`. A SetParam on `v_th` directly after a tau_m SetParam does not merge. The same holds for SetWeight.
- `undo_redo_basic`: AddPopulation, then undo: the population is gone and `can_redo()`. Redo: it is back. A new command clears the redo stack.
- `random_1000_commands_return_to_initial_hash` (the property loop; specified below).

Property loop, exactly:
```
rng = SplitMix64(0xB10_E7D0C); cat = catalog(); ed = Editor::new(sample_document());
initial = ed.hash(); initial_doc = ed.doc().clone();
successes = 0; merges = 0; undos_in_loop = 0; last_param: Option<(String,String)> = None;
for step in 0..1000:
    if rng.chance(10) { ed.seal(); }
    r = rng.below(100)
    if r < 5  { if ed.undo(&cat).unwrap() { /* ok */ } ; continue }      // undo must never Err
    if r < 8  { ed.redo(&cat).unwrap(); continue }                         // redo must never Err
    cmd = gen_command(&mut rng, ed.doc(), &mut last_param)
    before_doc = ed.doc().clone(); before_hash = ed.hash();
    match ed.execute(cmd, &cat) {
        Ok(Outcome::Merged) => { successes += 1; merges += 1 }
        Ok(_) => successes += 1,
        Err(_) => { assert_eq!(ed.hash(), before_hash); assert_eq!(ed.doc(), &before_doc); }
    }
    if step % 50 == 49 && ed.can_undo() {            // local undo/redo identity
        h = ed.hash(); ed.undo(&cat).unwrap(); ed.redo(&cat).unwrap(); assert_eq!(ed.hash(), h);
    }
final_hash = ed.hash();
n = 0; while ed.undo(&cat).unwrap() { n += 1 }
assert_eq!(ed.hash(), initial); assert_eq!(ed.doc(), &initial_doc);
for _ in 0..n { assert!(ed.redo(&cat).unwrap()) }
assert_eq!(ed.hash(), final_hash);
assert!(successes >= 200, "{successes}"); assert!(merges >= 1);
```
`gen_command(rng, doc, last_param)`. `pops`, `projs`, `insts` and `groups` are the sorted ID lists of `doc`. If `pops` is empty, return an AddPopulation (rule 32..42). `r = rng.below(100)`:
- 0..15 `SetParam`: if `last_param` is Some and `chance(40)`, reuse it. Otherwise pick a population `p`. Its names are the catalog params of its component (`["tau_m","v_th"]` for lif, `["rate"]` for poisson, `["tau"]` for rate_unit, otherwise `["bogus"]`), plus `"bogus"` with 5% probability. The value is `None` with 10% probability, else `Some(unit()*200 - 100)`. Store `(node, name)` in `last_param`.
- 15..22 `SetWeight` (random projection or `"nope"` if there is none), weight `unit()*100`.
- 22..27 `SetDelay`, `unit()*5 - 0.5` (sometimes negative, which is invalid).
- 27..32 `SetConnectivity`, picked uniformly: AllToAll, FixedProb{unit()*1.2}, OneToOne, FixedInDegree{below(4)}.
- 32..42 `AddPopulation`: `id = make_id(doc, "p", "pop")`, component picked from `[lif, poisson, rate_unit, "test.missing"]`, size `below(4)`, empty params, label `"P"`.
- 42..48 `RemovePopulation` of a random population.
- 48..52 `remove_cascade(doc, random pop or projection)`; if it errors, fall back to `SetMeta`.
- 52..60 `AddProjection`: `id = make_id(doc, "j", "proj")`, pre `{random pop, "spikes"}`, post `{random pop, "i_syn"}`, synapse picked from `[exp_syn, cond_syn]`, conn FixedProb{0.5}, weight 1.0, delay 1.0, empty params.
- 60..64 `RemoveProjection` of a random projection (or `"nope"`).
- 64..68 `SetPopulationSize`, random population, `below(200)`.
- 68..72 `SetLabel`: a random ID from all entities, label `format!("L{}", below(1000))`.
- 72..76 `AddInstrument`: `id = make_id(doc, "i", "inst")`. Either a SpikeRaster on `{pop, "spikes"}`, or a StateProbe `{pop, "v", {0, below(5)}}`.
- 76..79 `RemoveInstrument` of a random instrument (or `"nope"`).
- 79..83 `SetSim`: dt `0.0` with 10% probability, else `0.01 + unit()*0.4`; seed `below(1000)`.
- 83..86 `SetMeta`: title `format!("T{}", below(1000))`, description `""`.
- 86..90 `AddGroup`: `id = make_id(doc, "g", "grp")`, members `{random pop}`, empty ports and params, label `"G"`.
- 90..92 `RemoveGroup` of a random group (or `"nope"`).
- 92..96 `Batch{label: "b", commands}`: 2 to 4 recursive `gen_command` calls. If a recursive call would produce a Batch (it rolls 92..96 again), substitute a `SetMeta`.
- 96..100 `SetProtocol`: duration `unit()*2000` (sometimes tiny, which is fine), and either no steps or one step `{at_ms: 0.0, SetParam{random pop, "tau_m", 20.0}}`.

**migration.rs**
- `v0_migrates_to_current`: `Document::from_json(include_str!("../fixtures/v0_legacy.json"))` equals the expected document from section 11. Its `to_json()` contains `"schema_version": 1` and `"size": 10`.
- `registry_contiguous`: for each `v` in `0..CURRENT_SCHEMA_VERSION`, exactly one migration has `from == v`, and no migration has `from >= CURRENT`.
- `too_new_rejected`: the fixture with `"schema_version": 1` replaced by `999` gives `TooNew{found: 999, supported: 1}`.
- `bad_v0_reports_migration_error`: `{"populations": {}}` with no schema_version gives `LoadError::Migration{from: 0, ..}`.
- `invalid_id_on_load`: the golden fixture with the population key `"exc"` renamed to `"Exc"` everywhere (string replace of `"exc"` with `"Exc"`) gives `LoadError::Invalid(DocError::InvalidId{..})`.

**compile.rs**
- `sample_compiles_exactly`: every expectation listed at the end of section 12.
- `collects_all_errors`: start from the sample and mutate fields **directly** (bypassing commands): population `exc` size 0; add a population `ghost` with component `test.missing` (direct insert); `poisson_in.params["bogus"] = 1.0`. `compile` returns Err containing `ZeroSize{node:"exc"}`, `UnknownComponent{node:"ghost",..}` and `UnknownParam{node:"poisson_in", param:"bogus"}`, and `errs.len() >= 3`.
- `param_out_of_range`: `exc.params.tau_m = 500.0` (direct) gives `ParamOutOfRange{param:"tau_m", value: 500.0, min: Some(1.0), max: Some(200.0), ..}`.
- `dt_too_large`: `sim.dt_ms = 1.0` gives `DtTooLarge` for `test.lif` **and** for `test.exp_syn`, but not for `test.poisson` (max 1.0, and 1.0 is not greater than 1.0).
- `one_to_one_size_mismatch`: set conn to OneToOne (sizes 50 and 100) gives `ConnectivityInvalid`. With `FixedInDegree{k: 60}` it also gives `ConnectivityInvalid`.
- `probe_neuron_out_of_range_on_compile`: direct `exc.size = 2` gives `NeuronOutOfRange{neuron: 2, size: 2, ..}`.
- `dangling_projection_on_compile`: direct removal of `poisson_in` from the populations map gives `DanglingReference{from: "in_to_exc", to: "poisson_in"}`.
- `compile_deterministic`: compiling twice gives identical `serde_json::to_string(&spec)`.
- `delay_steps_rounding`: `delay_steps(0.04, 0.1) == 0.0`, `delay_steps(0.05, 0.1) == 1.0` (exact tie 0.5, away from zero), `delay_steps(0.15, 0.1) == 1.0` (`1.4999999999999998`), `delay_steps(0.25, 0.1) == 3.0` (tie 2.5), `delay_steps(1.5, 0.1) == 15.0`.
- `delay_too_short_on_compile`: direct `in_to_exc.delay_ms = 0.04` (dt 0.1) gives Err containing `InvalidValue{what: "projections.in_to_exc.delay_ms", ..}`. `0.0` gives the same error. With `0.05` and with `0.15` the sample compiles, and the ProjSpec keeps `delay_ms` exactly as stored (`0.05`, `0.15`; the document never rounds). With `0.04` and `sim.dt_ms = 0.0`, the errors contain `InvalidValue{what: "sim.dt_ms", ..}` but no delay error (the rule is skipped when `!dt_ok`). The command `SetDelay in_to_exc 0.04` is still `Applied` (commands check only `>= 0`).
- `builtin_conductance_weight_nonnegative`: insert directly a projection `cond`: pre `poisson_in.spikes`, post `exc.i_syn`, synapse `bionet.exp_cond`, AllToAll, weight `-1.0`, delay 1.0, empty params. Compile gives Err containing `InvalidValue{what: "projections.cond.weight", ..}`. The same with synapse `bionet.exp_cond_stdp`. With weight `0.0` the document compiles, and `components` contains `"bionet.exp_cond"`. With synapse `test.exp_syn` and weight `-1.0` it compiles (the sign rule applies only to `NONNEG_WEIGHT_SYNAPSES`). `SetWeight in_to_exc -1.0` on the sample is `Applied` and compiles.

**groups.rs** (use `group_document()` from common.rs)
- `group_document_compiles_with_override`: add the projection `drive_core`: pre `poisson_in.spikes`, post `{node:"core", port:"drive"}`, exp_syn, AllToAll, weight 5.0, delay 1.0. In the compile result, `exc`'s params contain `("tau_m", 30.0)` (the group value beats the population's own 15.0), and the ProjSpec `drive_core` has `post == "exc"`.
- `group_unit_mismatch_rejected`: AddGroup with param `tau` dim TIME bound to `exc.v_th` (VOLTAGE) gives `UnitMismatch{expected: Dim::TIME, found: Dim::VOLTAGE, ..}`.
- `group_port_type_mismatch_rejected`: a port declared `{In, Voltage, inner exc.i_syn}` gives `PortTypeMismatch`.
- `group_port_outside_members_rejected`: a port whose inner node is `poisson_in` (not a member) gives `EndpointNotInGroup`.
- `node_in_two_groups_rejected`: with `core` containing `exc`, AddGroup `other` with members `{exc}` gives `NodeInMultipleGroups`.
- `group_cycle_rejected`: AddGroup `a` with members `{}`, AddGroup `b` with members `{a}`, then ReplaceGroup `a` with members `{b}` gives `GroupCycle`.
- `remove_group_with_referenced_port_rejected_then_cascade`: `RemoveGroup core` while `drive_core` uses its port gives `StillReferenced`. `remove_cascade(doc, "core")` removes `drive_core` and `core`, and undo restores the hash.
- `cascade_member_population_undoes_cleanly`: on `group_document()` plus `drive_core`, execute `remove_cascade(doc, "exc")`. Expected batch order: phase-1 changes nothing for `core` (no leaves are members), `[RemoveInstrument raster_exc, RemoveInstrument vprobe_exc, RemoveProjection drive_core, RemoveProjection in_to_exc, ReplaceGroup core (members {}, ports {}, param tau with bindings {}), RemovePopulation exc]`. After execution `exc` is gone and `core` still exists. `undo()` returns `Ok(true)` and restores the hash exactly. `redo()` gives the post-cascade hash again.
- `set_group_param_merges`: SetParam `core` `tau` 31 then 32 gives `undo_len` +1. SetParam `core` `tau` None gives `InvalidValue`.

**view.rs**
- `view_roundtrip_and_prune`: a ViewState with nodes `exc` and `gone` round-trips through `to_json`/`from_json`. `prune(&sample)` removes `gone`. `from_json` of `{"schema_version": 99, "zoom": 1.0, "pan": [0.0, 0.0], "nodes": {}}` gives `TooNew`.

Unit tests inside `src/`: sha256 (section 6), canon (section 4), id (section 5).

---

## 15. Ordered steps

The milestone checks follow the "batch, then verify" rule: write all files of a milestone, then verify once and fix every error from that single run.

**Milestone A: foundation (no tests/suite yet)**
1. Create `Cargo.toml` (section 2), and `lib.rs` with every module declared. Create every module file with at least its `//!` doc line so the crate compiles.
2. `sha256.rs` with unit tests.
3. `canon.rs` with unit tests.
4. `error.rs` (both enums, Display, Error).
5. `model.rs` (all types and the `impl Document` table except `from_json`/`compile`).
6. `id.rs` with unit tests.
7. `catalog.rs`.
   **Verify A:** `dn1-build check`, then on dn1 `cargo nextest run -p bionet-doc --lib` (section 16). Expected: the sha256, canon and id unit tests pass.

**Milestone B: serialization and golden fixtures**
8. Write `tests/fixtures/sample_v1.json` and `tests/fixtures/v0_legacy.json` exactly as given.
9. Write `migrate.rs` (`from_json`, the registry and v0 to v1).
10. Write `tests/suite/main.rs` and `common.rs`, plus `golden.rs`, `migration.rs`, and from `roundtrip.rs` every test except the two command tests (add those in C).
    **Verify B:** check, then `cargo nextest run -p bionet-doc`. All golden, migration and roundtrip tests pass. If the hash constant fails while the JSON matches, fix sha256.rs.

**Milestone C: validation, commands, editor**
11. `validate.rs`.
12. `command.rs` (apply, merge_key, describe, remove_cascade).
13. `editor.rs`.
14. Tests: `links.rs`, `commands.rs`, `undo.rs` (including the property loop), `hash.rs`, the remaining two `roundtrip.rs` tests, and the first group tests that need only commands: `group_unit_mismatch_rejected`, `group_port_type_mismatch_rejected`, `group_port_outside_members_rejected`, `node_in_two_groups_rejected`, `group_cycle_rejected`, `set_group_param_merges`.
    **Verify C:** check, then nextest for the whole package.

**Milestone D: compile and view**
15. `compile.rs`.
16. `view.rs`.
17. Tests: `compile.rs`, the remaining `groups.rs` tests, `view.rs`.
18. Write `docs/NEEDS.md` in the lane copy (section 18).
    **Verify D, the final run:** run, concurrently, `dn1-build check` plus clippy, and the full package test suite (section 16).

---

## 16. Verify commands

From `<LANE>` on this host:

```bash
cd <LANE> && dn1-build check
```
This syncs to `dn1:~/code/<DIR>` and runs `cargo check --workspace --all-targets`. **Always run it after editing**, because it is also the only way to sync the sources for the ssh steps below.

Tests (after `dn1-build check` succeeded):
```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
export PATH=$HOME/tools/nextest:$PATH
cd ~/code/<DIR>
CARGO_TARGET_DIR=~/code/targets/<DIR>-test cargo nextest run -p bionet-doc
EOF
```
(In Milestone A, add `--lib`. If nextest is missing, use `cargo test -p bionet-doc` with the same target directory.)

Final run (Milestone D), with clippy and tests in parallel on separate target directories:
```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
export PATH=$HOME/tools/nextest:$PATH
cd ~/code/<DIR>
CARGO_TARGET_DIR=~/code/targets/<DIR>-clippy cargo clippy -p bionet-doc --all-targets --message-format=short -- -D warnings > /tmp/<DIR>-clippy.log 2>&1 &
CARGO_TARGET_DIR=~/code/targets/<DIR>-test cargo nextest run -p bionet-doc > /tmp/<DIR>-test.log 2>&1 &
wait
tail -n 30 /tmp/<DIR>-clippy.log; tail -n 40 /tmp/<DIR>-test.log
EOF
```
Report failures as summaries, never as full logs. Fix them, then run `dn1-build check` and only the affected step again.

---

## 17. Pitfalls

1. **CRLF**: `/mnt/c` is a Windows mount. Write fixtures with LF only (the Write tool does this). The golden test normalises `\r\n` on the fixture side as a safety net, but `include_str!` of a CRLF file in the hash test would still be fine, because the hash is computed from `to_json()`, not from the file.
2. **Never update `sample_hash_constant`** to make it pass. The constant was computed independently.
3. **Do not add `deny_unknown_fields` to enums** (`Connectivity`, `InstrumentKind`, `ProtocolAction`, `Command`). Internally tagged enums break with it.
4. **f32 must not appear** anywhere in serialized types (D17).
5. **The proto types have no `PartialEq`**. Compare them through `serde_json::to_value`. Do not add derives to bionet-proto, which is frozen.
6. **Validate before mutating.** Every early `return Err` must happen before the first write to `doc`. Group commands use a clone. Batch rollback uses inverses.
7. **`references_to` must skip the group itself** when it scans groups, or `RemoveGroup` would always be refused.
8. **`check_group` assumes the candidate is already in the document** (callers clone and insert first).
9. **ReplaceGroup deliberately skips the external-port reference check**, and `remove_cascade` must use the exact two-phase order of section 9. Any other order makes **undo** of the cascade fail: AddProjection would be re-validated before its group port is restored. The `cascade_member_population_undoes_cleanly` test guards this.
16. **Undo and redo must never fail in the property loop** (it `unwrap`s them). If one does, the cause is an inverse that re-validates against a state where it is invalid. Fix the command ordering or the inverse. Never weaken the test.
10. **Canonical float output**: serde_json uses the shortest round-trip form (`50.0`, `0.1`, `1e-300`). An integer typed into an `f64` field (`50`) re-serializes as `50.0`; this is expected normalisation.
11. **BTreeMap order is byte order.** IDs are lowercase only, so it matches human alphabetical order. Param-name keys come from components and may contain uppercase; that is fine, since it is still deterministic.
12. **Undo depends on the catalog**: undoing a RemovePopulation re-validates against the catalog. If the component was unloaded in between, undo returns Err and the log stays intact. This is accepted for v0.
13. **The property test must use only the fixture catalog** and the deterministic RNG. No `std::time` and no thread_rng.
14. **`u64` seeds above 2^53** are exact in serde_json but not in JavaScript consumers. That does not matter here; it is only noted.
15. Run `dn1-build check` before every ssh test run, or dn1 tests stale sources.

## Uncertainties (record them in NEEDS.md; do not resolve them yourself)

- U1: The synapse shape convention (D11: exactly one non-Spikes `Out` port; pre spikes accepted via an `OnPre` rule or an `In Spikes` port) is coordinator-approved; the dsl, library and codegen lanes are informed through NEEDS.md.
- U2: Delays: commands enforce only `>= 0`; compile enforces `round_ties_away(delay_ms / dt_ms) >= 1` (BNSS `DelayTooShort`). The upper bound (`d > 2^20`, `InvalidDelay`) and the STDP rule `w_min <= weight <= w_max` are left to the engines.
- U3: Protocol steps are not emitted to the host. The format of the host's schedule is not defined yet.
- U4: Group value precedence over a member's own override (D14) is a UX choice and may be revisited by the app lane.
- U5: The units of `weight` are not specified by bionet-proto (pA for current synapses, nS for conductance synapses?). The document stores the number as given.
- U6: Rasters assume `Event::Frame.spikes` carries every population's spikes. If the engine needs an explicit request, the host lane will map `RasterPlan` to it.
- U7: Live and recompile parameters: the document does not distinguish them. The app and host decide whether a `SetParam` becomes `proto::Command::SetParam` (for `live == true`) or a rebuild.

## 18. `docs/NEEDS.md` (write in the lane copy, in Milestone D)

```markdown
# NEEDS from lane `doc`
- dsl/library/codegen: synapse shape convention used by bionet-doc (D11): exactly one `Out` port whose type is not `Spikes` (post side); pre spikes are accepted if the component has an `OnPre` rule or an `In` port of type `Spikes`. An `In Spikes` port is not required, so codegen-style synapses with only `Out g` pass; extra `In` ports (e.g. `v_post`, a post-spike port) are allowed.
- refengine/julia-engine: bionet-doc compile rejects projections with `round_ties_away(delay_ms / dt_ms) < 1` (same rounding as BNSS) and negative weights for `bionet.exp_cond` / `bionet.exp_cond_stdp`, both as `InvalidValue`. It does not check `d > 2^20` or STDP `w_min <= weight <= w_max`.
- host: rasters are compiled as `RasterPlan {instrument, pop, port}`; assumes Event::Frame.spikes includes all pops. Probes are compiled to `bionet_proto::Command::Probe` via `ProbePlan::to_proto`.
- host/lesson: protocol steps (`set_param` at `at_ms`) are validated but not yet emitted; need a schedule format.
- contract: unit of `ProjSpec.weight` is unspecified.
```

## 19. Definition of done

- All files in section 2 exist. `crates/bionet-doc` depends only on bionet-core, bionet-proto, serde and serde_json. Nothing outside `crates/bionet-doc/` and `docs/NEEDS.md` is modified.
- `dn1-build check` is clean, with no warnings in bionet-doc.
- `cargo clippy -p bionet-doc --all-targets -- -D warnings` is clean.
- `cargo nextest run -p bionet-doc` passes every test listed in section 14 (unit and suite), including the golden JSON, the hash constant, the 1000-step property loop, the migration tests and the link-rejection tests.
- Every public item has a `///` doc line, and every module has a `//!` line.
- Your final report to the coordinator lists: files created, the test count passed, the clippy status, and the NEEDS.md items.
