## dsl

1. **Contract (coordinator): continuous output ports have no value binding.** `PortDecl` has no
   expression, so a synapse cannot say `out i : Current = g * (e_rev - v_post)` and a neuron cannot
   expose `out v : Voltage`. dsl accepts such ports with warning W0703. Coordinator ruling: an `out` port with the same name as a state
   (e.g. `state g` + `port out g : Conductance`) means the port exposes that state; accepted with no warning
   and no symbol of its own (the name resolves to the state). Proposal: add
   `pub outputs: Vec<(String, Expr)>` to `ComponentIr` (or `value: Option<Expr>` on `PortDecl`).
2. **Contract / library: no randomness in the whitelist.** A Poisson input component cannot be
   expressed (`ir.rs` allows only deterministic functions). Coordinator ruling: `rand_uniform` is NOT
   added to the whitelist in v0; Poisson is an engine built-in.
3. **Contract: projection weight vs synapse params.** `ProjSpec.weight` has no defined link to a
   synapse component parameter (the CONTRACT example uses `g += w`). Proposal: convention "a synapse
   param named `w` receives ProjSpec.weight", documented in CONTRACT.
4. **app lane:** `ParamDecl.unit_label` is display-only and values are internal. Convert for display
   with `bionet_dsl::units::from_internal(value, &unit_label)` and back with `to_internal`.
5. **codegen lane:** call `bionet_dsl::validate_ir(&ir)` (or re-check `Expr::Call` names against
   `bionet_dsl::ALLOWED_FUNCTIONS`) before emitting Julia, for IR that did not come straight from
   `compile` (JSON files, documents).
6. **julia-engine / refengine:** refractory semantics (which states are clamped, whether ODEs are
   integrated during refractoriness) are not defined by the contract; dsl only checks the duration is
   a time.
7. **Contract (optional):** IR keeps no source units for literals, so rendered equations show internal
   numbers. If wanted, add `Expr::Qty { value, unit_label }` or keep `.bn` text as the doc source.
8. **Contract:** `solver` and `max_dt` are mandatory in IR even for event-only components; dsl
   therefore requires them in every `.bn` file.

Deviations from the plan (dsl lane):
- Plan tests used `state s`, `port in s`; `s` is a reserved unit name (pitfall 5), so tests use `sv` / `sp`.
- lexer test `comments_and_lines`: plan said column 6, recounted by hand it is 7 (`" z */ c"`).
- Non-syntax diagnostics raised by lexer/parser (E0203, E0507 from the lexer) are merged into the final error list so they are never lost.
- Clippy is run with `--no-deps` (bionet-core does not pass clippy and is not owned by this lane).
