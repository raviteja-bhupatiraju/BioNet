# NEEDS from lane `doc`

Coordinator rulings applied (resolved from the plan's open questions):
- Synapse components have exactly one `In` port of type `Spikes` (pre side) and exactly one `Out` port (post side); extra `In` ports of other types (e.g. post voltage) are allowed. dsl/library: please confirm.
- `delay_ms >= 0` is the only delay rule enforced by bionet-doc.
- `ProjSpec.weight` / `Projection.weight` is in the unit of the synapse's weight parameter (nS for conductance synapses). Documented on the field.
- Group parameter values override a member's own override, which overrides the component default.
- Engine sends every population's spikes in each `Event::Frame`; rasters compile to `RasterPlan {instrument, pop, port}`. Probes compile to `bionet_proto::Command::Probe` via `ProbePlan::to_proto`.
- STDP is attached by using the combined synapse component id `bionet.exp_cond_stdp` in a projection's `synapse` field; bionet-doc treats it as an ordinary Synapse component.
- Live vs recompile is decided by `ParamDecl.live`. bionet-doc does not distinguish: the app/host consult the catalog (`validate::find_param`) to choose `proto::Command::SetParam` (live) or a rebuild.

Still open:
- host/lesson: protocol steps (`set_param` at `at_ms`) are validated but not emitted by `compile`; need a schedule format.

Deviations from the plan: none in design. Clippy is run with `--no-deps` because bionet-core fails clippy.
