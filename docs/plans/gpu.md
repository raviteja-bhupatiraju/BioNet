# Plan: lane `gpu` (CUDA backend for `engine-julia/`)

Audience: a Sonnet executor with no other context. Follow this file literally, top to bottom. Every design decision is made here. If something turns out to be impossible, do the smallest fix that keeps every test in §9 meaningful, and record it under "Deviations" in the `## gpu` section of `docs/NEEDS.md` in your copy. Never redesign. Never weaken a bit-exactness assertion into a tolerance.

Read first, but never edit: `docs/plans/julia-engine.md` (the engine plan; §1.2 is BNSS-1, the shared step semantics) and `docs/plans/refengine.md` §3 (BNSS-1 original). Then read every file under `engine-julia/src/` once. The engine is about 3 000 lines; you need `types.jl`, `build.jl`, `step.jl`, `params.jl`, `checkpoint.jl`, `hash.jl`, `probes.jl`, `server.jl` and `proto.jl` in detail.

Contents
- §0 What you are building, ownership, working copy, dn1 directory, facts verified by the planner
- §1 Decisions (binding)
- §2 File layout
- §3 Changes to `src/` (exact)
- §4 The extension: device data structures
- §5 Kernels and launch configuration (full code)
- §6 Host side of a GPU step, mapped to BNSS S0-S6
- §7 Sync, upload, snapshots, probes, release
- §8 Determinism argument
- §9 Tests (`test/test_gpu.jl`)
- §10 Benchmarks (`bench/bench_gpu.jl`) and how the auto threshold is chosen
- §11 Tools (`tools/dn1-gpu.sh`, `tools/gpu_check.jl`)
- §12 Ordered steps, each with its verification
- §13 Verify commands (dn1)
- §14 Windows verification for the coordinator (RTX 4090, PowerShell)
- §15 Definition of done
- §16 Pitfalls
- §17 Uncertainties and the `docs/NEEDS.md` text

---

## §0 What you are building

A CUDA backend for the Julia engine, implemented as a **package extension** `BioNetEngineCUDAExt`. It runs networks made only of the builtin components `bionet.lif`, `bionet.poisson` and `bionet.exp_cond` on an NVIDIA GPU, with results that are **bit-identical** to the CPU engine. Identical means the same `state_hash`, the same `spikes_hash` and the same Frames. The wire protocol does not change. When CUDA.jl is not installed or not functional, the engine behaves exactly as it does today: same code path, no new output, still stdlib-only.

### 0.1 Ownership and working copy
- Working copy: `/mnt/c/code/BioNet-gpu`. If it does not exist, create it with `rsync -a --exclude target --exclude target-win /mnt/c/code/BioNet/ /mnt/c/code/BioNet-gpu/`. All paths below are relative to this copy.
- You may create or modify only files under `engine-julia/**`, plus `docs/NEEDS.md` (append a `## gpu` section, see §17.3).
- Another lane (content) is adding `engine-julia/test/test_content.jl` in parallel. Never touch that file. In `test/runtests.jl`, change only the `ALL_STEMS` line, by appending `"gpu"` as its last element.
- Never edit `crates/**`, `docs/plans/**`, `docs/CONTRACT.md`, or the root `Cargo.toml`. No Rust is built in this lane.
- All Julia runs on dn1 (never on this WSL host). Your dn1 directory is `~/code/BioNet-gpu/engine-julia`, reached through the new script `engine-julia/tools/dn1-gpu.sh` (§11.1). **Never run `engine-julia/tools/dn1.sh`**: it syncs into the julia lane's dn1 directory `~/code/BioNet-julia`.
- dn1 is shared (56 slow cores, one Tesla P100). Tests use `-t 4`. Benchmarks run their CPU parts under `nice -n 19`. Before a benchmark, run `tools/dn1-gpu.sh smi`. If another process holds more than 1 GiB of GPU memory or more than 10 % GPU utilisation, wait 10 minutes and check again. After 3 failed checks, run anyway and note it in the report.
- Installing CUDA.jl into the dn1 user depot and on Windows is approved by the user.

### 0.2 Facts verified by the planner on dn1 (2026-11-13)
All of these were measured in throwaway environments under `~/tmp`, which have since been removed. The packages and artifacts stay in the shared depot `~/.julia`, so your install will be fast.
- `Pkg.add("CUDA")` reached the package server and took 54 s. It resolves **CUDA.jl 6.5.1**: CUDACore 6.5.1, GPUCompiler 2.22.2, GPUArrays 12.2.0, KernelAbstractions 0.10.7, CUDA_Runtime_jll 0.25.0, 133 packages in total. The CUDA artifacts take about 3.5 GB (the largest is the 2.2 GB runtime library bundle), and the packages about 0.2 GB. The first `using CUDA`, including precompilation, took 3 min 33 s. A warm `using CUDA` inside an engine process takes 5.5 s.
- `CUDA.functional() == true` on the **Tesla P100-PCIE-16GB**. CUDA.jl uses runtime 12.9 (artifact) on driver 550.163.01 (CUDA 12.4), compiles to `sm_60` / PTX 8.8, and reports capability 6.0. **The P100 is usable with CUDA.jl 6.5.1.** The gpu environment pins `CUDA = "~6.5.1"` (see §16 pitfall 12 if the dn1 driver is ever upgraded to a CUDA 13 driver).
- **CUDA.jl contracts multiply-add into FMA by default.** GPUCompiler `src/ptx.jl` calls the NVPTX back-end with `fma_contraction = true`. A plain-Julia LIF kernel produced 5 `fma.rn.f64` in its PTX, and 48 513 of 1 000 000 `v` values differed from the CPU in the last bit. The same kernel written with the inline-PTX `.rn` helpers of §5.1 produced 0 `fma` and **0 mismatches** over 1e6 neurons (`v`, `i_syn`, `refr` and spike bits all identical). The `llvm.nvvm.*.rn.d` intrinsics were also exact. Inline asm is chosen because LLVM cannot see into it (D7).
- Poisson spike bitmaps from the device SplitMix64 (built with warp ballot) were exact for 1e6 neurons (10 034 spikes).
- The integer-atomic count-table deposit (D5) was **bit-exact** against the CPU sequential ring sum. Test: 20 000 spiking pre neurons, 1e5 posts, K = 100 random CSR, `w0 = 0.1*0.3 + 1e-3`. The naive `c * w0` is **not** exact, which is why the table is needed.
- P100 timings: LIF kernel over 1e6 neurons 92.8 µs; empty launch 3.05 µs; 15 small launches plus one small synchronising copy 61.8 µs per step; device-to-host copy of a 125 KB bitmap 34-43 µs from pageable memory and 19 µs from pinned memory; 16 B pinned copy 9.6 µs.
- Host allocation after warm-up: `@cuda` launch 80 B (5-argument kernel) and 288 B (21-argument LIF kernel), `copyto!` device-to-host 16 B (pageable) or 96 B (pinned), small host-to-device `copyto!` 0 B, `fill!` on a CuArray view 0 B. Zero allocation per step is therefore not reachable through CUDA.jl's public launch API (D10).
- The extension mechanism works. An engine `Project.toml` with `[weakdeps] CUDA` and `[extensions] BioNetEngineCUDAExt = "CUDA"`, plus a separate environment directory `gpu/` that holds CUDA, behaves like this:
  - offline `Pkg.instantiate()` of the engine keeps its Manifest stdlib-only (the Manifest only gains a `weakdeps`/`extensions` table under `[[deps.BioNetEngine]]`);
  - `push!(LOAD_PATH, "<engine>/gpu")` followed by `using CUDA` loads `BioNetEngineCUDAExt`;
  - without that directory, `Base.find_package("CUDA") === nothing` and no extension loads.
- A `CUDACore`-only environment (106 packages) is also functional, but it lacks `@device_code_ptx`, which lives in CUDATools. The trigger is the full `CUDA` package, as the user asked; the PTX checks of §9 need it.
- CPU reference values the planner computed on dn1 for the new test networks of §9.2 (P = 1):

| net | steps | neurons | synapses | state_hash at 0 | state_hash at end | spikes_hash | spike counts per pop |
|---|---|---|---|---|---|---|---|
| G2ns | 2000 | 35 | 165 | `0xf1585985d4ff9225` | `0xee072defc574c34c` | `0xe39466864f6e6af0` | `[182, 29, 50]` |
| MIX | 2000 | 600 | 43 467 | `0x70b525fff6b2a108` | `0xf6896cce5e514868` | `0xd54b714407470707` | `[2049, 4188, 5300]` |
| DENSE | 500 | 40 000 | 2 400 000 | `0x06e32587eb3f8bc5` | `0x6a160b045fab4fcf` | `0xbceceba4eee57921` | `[49739, 123279]` |

---

## §1 Decisions (binding)

**D1 Packaging: weak dependency, extension, stacked `gpu` environment.**
- `engine-julia/Project.toml` gains `[weakdeps] CUDA`, `[extensions] BioNetEngineCUDAExt = "CUDA"` and `[compat] CUDA = "6.5"`. CUDA is **never** added to `[deps]`.
- CUDA is installed into a separate environment `engine-julia/gpu/`. It contains a committed `Project.toml` with only `CUDA` and a machine-local `Manifest.toml` that is not committed and not synced (rsync excludes every `Manifest.toml`).
- At process start, the engine pushes `engine-julia/gpu` onto `LOAD_PATH` and loads CUDA, but only if that directory has a `Manifest.toml` and `BIONET_BACKEND` is not `cpu` (§3.9). It loads CUDA with `Base.require(Main, :CUDA)`, and this activates the extension.

Why this approach:
- The CPU install stays offline and stdlib-only. `Pkg.instantiate()` of the engine never touches the registry for CUDA (verified), and the engine Manifest lists only `BioNetEngine` and `Sockets`.
- Installing GPU support is one opt-in command per machine.
- Removing GPU support means deleting `gpu/Manifest.toml`.
- The alternative of adding CUDA to the engine project would put about 130 packages and 3.5 GB of artifacts into every CPU install.
- The engine's `Manifest.toml` must be regenerated once, because `project_hash` changes. Step 2 copies the dn1-resolved file back into the working copy.

**D2 CUDA.jl version.** Engine compat is `CUDA = "6.5"`. The gpu environment compat is `CUDA = "~6.5.1"`, the version verified on the P100. CUDA.jl picks the CUDA runtime from the installed driver: 12.9 on dn1, a CUDA 13 runtime on the 4090's 610.62 driver.

**D3 Backend selection.** Selection happens at Build, in `build_sim`, through the keyword `backend::Symbol = :env` (`:env`, `:cpu`, `:gpu`, `:auto`).
- `:env` reads `BIONET_BACKEND` = `cpu | gpu | auto`. Unset or empty means `auto`. Matching is case-insensitive. An invalid value logs a warning and is treated as `auto`.
- `cpu` always selects the CPU.
- `gpu` and `auto` select the GPU only if all of these hold:
  - (a) GPU support is loaded and `CUDA.functional()`;
  - (b) every population is `bionet.lif` or `bionet.poisson`, and every projection is `bionet.exp_cond`, so no generated component and no `bionet.exp_cond_stdp` is present;
  - (c) every population has at most 2^30 neurons;
  - (d) the device-memory estimate (§3.8) is at most 0.9 × free device memory;
  - (e) GPU setup succeeds.
- `auto` additionally requires `sim.neurons >= gpu_min_neurons()`. That value comes from `BIONET_GPU_MIN_NEURONS` if set, else from the constant `GPU_MIN_NEURONS_DEFAULT`. The constant starts at `50_000` (planner estimate: about 60-90 µs per-step floor on the GPU against 60 µs for CPU-8T at 18 000 neurons) and is replaced in step 9 by the value `bench/bench_gpu.jl` computes (§10.4).
- When a condition fails, the engine **falls back to the CPU**. It never refuses the Build: the protocol has no backend error, and the CPU result is bit-identical anyway.
- Each Build logs one stderr line, `backend: gpu <dev> (<mode>, <N> neurons, <S> synapses)` or `backend: cpu (<reason>)`. The line is printed only when GPU support is loaded or the mode is `gpu`, so a CPU-only install prints nothing new.
- Generated components always run on the CPU, because generated modules use CPU `Matrix` buffers. A network that mixes generated and builtin parts therefore runs entirely on the CPU, and the log line names the reason `network contains generated components`.

**D4 engine_version and load timing.**
- `engine_version()` appends `+gpu-<short device name>` when GPU support is loaded and functional and `BIONET_BACKEND` is not `cpu`. Examples: `0.1.0+julia1.13.3+threads8+gpu-RTX4090` and `...+gpu-P100-PCIE-16GB`.
- The suffix says "eligible networks will run on this GPU". The backend actually used is logged per Build. Because both backends are bit-identical, the suffix is informational.
- GPU support loads in `main()` **after** `LISTENING` is printed and before `accept`. Spawn-to-LISTENING latency is unchanged. The host's `connect` succeeds through the listen backlog, and the 5.5 s load fits the host's 30 s handshake timeout. The extension must already be precompiled (§16 pitfall 11).

**D5 Delivery: integer-atomic count table, not pull-based CSC.** The task suggested pull-based delivery (CSC plus a spiked bitmap). The planner chose a push scheme with the same exactness:
- Every synapse of a `bionet.exp_cond` projection has the same weight `w0`. Weights are filled with `ProjSpec.weight` at build, never change (no STDP), and are restored unchanged.
- BNSS S4 adds `w0` once per spiking pre neuron into a ring slot that was zeroed in S1 of the previous step. The slot value is therefore the sequential sum `T[c] = (((0.0 + w0) + w0) + ...)` with `c` terms, and that depends only on the count `c`, not on the order.
- The device counts deposits per post neuron with **integer** `atomic_add!` (exact and order-independent), then sets `ring[slot, j] = T[c+1]` from a host-precomputed table `T`.
- Cost is O(events) per step instead of the O(S) scan of pull-based CSC. Weights do not need to live on the device at all: memory per synapse is 4 B (`targets`) instead of 12-16 B. This is what lets 10^9 synapses fit on the 16 GB P100.
- `make_backend` asserts uniform weights (`all(x -> x === w0, q.w)`). Pull-based CSC is the documented path for future heterogeneous weights (§17.1).

**D6 Kernel fusion.** S1 (deliver), S2 (LIF update) and S3 (decay) are fused into one kernel per LIF population. This is exact because every builtin projection targets a LIF population, and `g_q[j]` and `ring_q[·, j]` are touched only by the thread that owns post neuron `j` and only in those three phases. The arithmetic and its order are unchanged. Poisson populations have their own kernel. S4 runs two kernels per projection: deposit, then finalize.

**D7 No FMA.** Every `Float64` `+ - *` inside a kernel goes through `dadd`/`dsub`/`dmul`, which are inline PTX `add.rn.f64`/`sub.rn.f64`/`mul.rn.f64` (§5.1). LLVM cannot fuse inline asm, and ptxas never contracts instructions that carry an explicit `.rn`. Tests check the PTX. `bn_exp` stays on the host: kernels receive only derived constants (`p_m`, `rm`, `p_syn`, `p_spike`, `n_ref`). The device RNG calls the engine's own `sm64_at` and `u53` (integer ops and one exact power-of-two multiply).

**D8 `bionet.exp_cond_stdp` runs on the CPU.** A network that contains it falls back entirely to the CPU. Reasons:
- STDP makes weights heterogeneous, which breaks D5's count identity.
- An exact GPU STDP needs pull-based O(S)-per-step delivery in BNSS order, plus three extra kernels (S5 b, c, d).
- The STDP networks in BioNet are small learning demos (T1 has 2 neurons, G2 has 35), where the CPU wins anyway.

Golden G2 contains STDP, so the GPU tests use `G2ns`, which is G2 with `in_exc` switched to `bionet.exp_cond`.

**D9 Host-device traffic.**
- One device-to-host copy per step: buffer `out` (UInt32) holds the spike bitmap of every population, followed by one non-finite flag word per population. The copy goes into a pinned host buffer. The host decodes the bitmaps into each population's ascending `SpikeList`, so Frames, records, `run_record!` and `spikes_hash` work unchanged.
- The bitmap has a fixed size (N/8 bytes), so no count has to be read first. Synaptic event counts are computed on the host from `row_ptr` and the decoded spikes.
- Probes are gathered on the device and copied in one more transfer, only when `sample_probes!` runs and only if probes exist.
- The full state is copied device-to-host only when the host needs it: `state_hash`, `take_snapshot` (automatic snapshots every ≥ 1000 steps), `snapshot_bytes`, `add_probe!`.
- `restore!` copies host-to-device.
- Live parameters stay on the host. Kernels read them as launch arguments, and the per-incoming-projection `e_rev`/`p_syn` vectors are re-uploaded only when they change.

**D10 Allocation.** CUDA.jl's public launch path allocates per `@cuda` an amount that grows with the argument count: the planner measured 80 B for a 5-argument kernel and 288 B for the 21-argument prototype LIF kernel. Each `copyto!` adds 16-96 B (§0.2). Getting to 0 would require replicating CUDA.jl internals (`KernelState`, argument packing), which is fragile across versions. Decision: the GPU step is allowed at most `384 × (launches per step) + 512` bytes, where launches per step = pops + 2 × projs. A test asserts this bound (`gpu_alloc_bound`). All host work in the step (decode, events, flags, parameter refresh) allocates nothing. The CPU path stays at 0 B: `sim_step!` checks `isa CpuBackend` and calls `cpu_step!` directly. This is the one recorded deviation from the "zero per-step host allocation" goal; put it in NEEDS.

**D11 Integer types on the device.**
- Thread and neuron indices are `Int32`. Condition (c) guarantees no overflow.
- `row_ptr`, ring offsets and the step counter `n` are `Int64`. Targets are `Int32` (1-based post indices). Counts are `UInt32`.
- The ring of each incoming projection lives in one concatenated per-population device vector, laid out exactly like the host `N_post × D` column-major matrix (`ring[slot*N + j]`, slot 0-based).

**D12 Style.** Follow the user's preference: functional and compact. Write small pure functions (argument-tuple builders, `decode_spikes!` as the only mutating helper per concern), use immutable structs for device state (only `GpuBackend` is mutable, because it holds `host_stale`, the probe buffers and the probe index), and compose. Kernels are imperative by necessity. No macros of your own.

---

## §2 File layout

New files:
```
engine-julia/src/backend.jl                                  backend hooks, env parsing, selection, GPU registry (no CUDA)
engine-julia/gpu/Project.toml                                the stacked GPU environment (CUDA only)
engine-julia/ext/BioNetEngineCUDAExt/BioNetEngineCUDAExt.jl  extension module (includes the files below, __init__)
engine-julia/ext/BioNetEngineCUDAExt/devmath.jl              dmul/dadd/dsub (inline PTX .rn)
engine-julia/ext/BioNetEngineCUDAExt/kernels.jl              all kernels
engine-julia/ext/BioNetEngineCUDAExt/device.jl               device structs, make_backend, compile_kernels!
engine-julia/ext/BioNetEngineCUDAExt/step.jl                 backend_step!, launches, decode, events
engine-julia/ext/BioNetEngineCUDAExt/sync.jl                 sync_host!, upload_state!, probes, release
engine-julia/ext/BioNetEngineCUDAExt/diag.jl                 check_ops, lif_ptx, poisson_ptx
engine-julia/test/test_gpu.jl                                GPU tests (helper part always runs; GPU part skipped without CUDA)
engine-julia/bench/bench_gpu.jl                              GPU vs CPU benchmarks + threshold suggestion
engine-julia/tools/dn1-gpu.sh                                sync + run on ~/code/BioNet-gpu (chmod +x)
engine-julia/tools/gpu_check.jl                              self-check script (dn1 and Windows)
```
Modified files: `engine-julia/Project.toml`, `engine-julia/Manifest.toml` (regenerated, step 2), `src/BioNetEngine.jl`, `src/types.jl`, `src/build.jl`, `src/step.jl`, `src/hash.jl`, `src/checkpoint.jl`, `src/probes.jl`, `src/proto.jl`, `src/server.jl`, `test/runtests.jl` (one line), `test/test_server.jl` (one line, §3.10), `docs/NEEDS.md`. Nothing else changes.

---

## §3 Changes to `src/` (exact)

### 3.1 `Project.toml` (full new content)
```toml
name = "BioNetEngine"
uuid = "3f6e2a1c-8d4b-4c7e-9a52-6b1d0f9e7c31"
version = "0.1.0"

[deps]
Sockets = "6462fe0b-24de-5631-8697-dd941f90decc"

[weakdeps]
CUDA = "052768ef-5323-5732-b1bb-66c8b64840ba"

[extensions]
BioNetEngineCUDAExt = "CUDA"

[compat]
CUDA = "6.5"
julia = "1.13"

[extras]
Test = "8dfed614-e22c-5e08-85e1-65c5234f0b40"

[targets]
test = ["Test"]
```

### 3.2 `gpu/Project.toml` (full content)
```toml
# GPU environment for BioNetEngineCUDAExt (docs/plans/gpu.md D1). Not a dependency of the engine:
# the engine pushes this directory onto LOAD_PATH at startup when it contains a Manifest.toml.
# Install: julia --project=engine-julia/gpu -e 'using Pkg; Pkg.instantiate(); Pkg.precompile()'
[deps]
CUDA = "052768ef-5323-5732-b1bb-66c8b64840ba"

[compat]
CUDA = "~6.5.1"
julia = "1.13"
```

### 3.3 `types.jl`
Insert right after the first comment line:
```julia
# Compute backend (docs/plans/gpu.md §3). CpuBackend is the original engine; GPU backends live in ext/.
abstract type AbstractBackend end
struct CpuBackend <: AbstractBackend end
```
Then add one field as the **last** field of `Base.@kwdef mutable struct Sim`:
```julia
    backend::AbstractBackend = CpuBackend()
```

### 3.4 `BioNetEngine.jl`
Add `include("backend.jl")` directly after `include("probes.jl")`.

### 3.5 `build.jl`
- Signature: `function build_sim(spec::NetworkSpecJ, reg::Registry; P::Int = Threads.threadpoolsize(:default), threaded::Union{Nothing,Bool} = nothing, backend::Symbol = :env)::Sim`.
- Directly before `snap0 = take_snapshot(sim)`, insert `sim.backend = choose_backend(sim, backend)`.

### 3.6 `step.jl`
Replace the line `function sim_step!(sim::Sim)` with:
```julia
# Backend dispatch (docs/plans/gpu.md D10): the CPU path is a direct call and stays allocation-free.
sim_step!(sim::Sim) = sim.backend isa CpuBackend ? cpu_step!(sim) : backend_step!(sim.backend, sim)

function cpu_step!(sim::Sim)
```
The body is unchanged.

### 3.7 `hash.jl`, `checkpoint.jl`, `probes.jl`, `proto.jl`
- `hash.jl` `state_hash(sim)`: first statement `sync_host!(sim)`.
- `checkpoint.jl`:
  - `take_snapshot`: first statement `sync_host!(sim)`.
  - `snapshot_bytes`: first statement `sync_host!(sim)`.
  - `restore!`: insert `upload_state!(sim)` directly before its final `return nothing`.
- `probes.jl`:
  - In `add_probe!`, insert `sync_host!(sim)` directly before `spec = ProbeSpec(...)`.
  - In the delete branch, write `ei === nothing || deleteat!(sim.probes, ei); probes_changed!(sim.backend, sim); return nothing`, as three statements inside the `if isempty(neurons)` block.
  - At the end of the upsert path, directly before the final `return nothing`, insert `probes_changed!(sim.backend, sim)`.
  - Rename the existing `function sample_probes!(sim::Sim)` to `function cpu_sample_probes!(sim::Sim)` and add:
    ```julia
    sample_probes!(sim::Sim) = sim.backend isa CpuBackend ? cpu_sample_probes!(sim) : sample_probes!(sim.backend, sim)
    ```
- `proto.jl`: `engine_version() = string(ENGINE_VERSION, "+julia", VERSION, "+threads", Threads.threadpoolsize(:default), gpu_version_suffix())`.

### 3.8 `backend.jl` (full content)
```julia
# Backend selection and the GPU support registry (docs/plans/gpu.md §1 D1-D4, §3.8).
# CpuBackend is the original engine. GpuBackend lives in ext/BioNetEngineCUDAExt and registers itself
# in GPU_SUPPORT when CUDA.jl is loaded. Nothing in this file depends on CUDA.

const GPU_MIN_NEURONS_DEFAULT = 50_000   # replaced in plan step 9 by bench_gpu.jl's suggested_gpu_min_neurons

struct GpuSupport
    functional::Bool
    device::String          # short device name, e.g. "RTX4090"
    free_bytes::Function    # () -> Int, free device memory in bytes
    make::Function          # (sim::Sim) -> AbstractBackend; throws on failure
end
const GPU_SUPPORT = Ref{Union{Nothing,GpuSupport}}(nothing)

# ---------------------------------------------------------------- hooks (the extension adds GpuBackend methods)

backend_name(::CpuBackend) = "cpu"
backend_name(sim::Sim) = backend_name(sim.backend)
backend_step!(b::AbstractBackend, sim::Sim) = throw(EngineError("internal", "backend $(typeof(b)) cannot step"))
sample_probes!(b::AbstractBackend, sim::Sim) = throw(EngineError("internal", "backend $(typeof(b)) cannot sample"))
sync_host!(sim::Sim) = sync_host!(sim.backend, sim)
sync_host!(::CpuBackend, ::Sim) = nothing
upload_state!(sim::Sim) = upload_state!(sim.backend, sim)
upload_state!(::CpuBackend, ::Sim) = nothing
probes_changed!(::CpuBackend, ::Sim) = nothing
release_backend!(::CpuBackend) = nothing

# ---------------------------------------------------------------- environment

function env_backend_mode()::Symbol
    raw = get(ENV, "BIONET_BACKEND", "")
    s = lowercase(strip(raw))
    (s == "" || s == "auto") && return :auto
    s == "cpu" && return :cpu
    s == "gpu" && return :gpu
    println(stderr, "backend: ignoring invalid BIONET_BACKEND=\"", raw, "\" (using auto)")
    return :auto
end

function gpu_min_neurons()::Int
    raw = get(ENV, "BIONET_GPU_MIN_NEURONS", "")
    isempty(raw) && return GPU_MIN_NEURONS_DEFAULT
    v = tryparse(Int, raw)
    if v === nothing || v < 0
        println(stderr, "backend: ignoring invalid BIONET_GPU_MIN_NEURONS=\"", raw, "\"")
        return GPU_MIN_NEURONS_DEFAULT
    end
    return v
end

gpu_env_dir()::String = get(ENV, "BIONET_GPU_ENV", joinpath(dirname(@__DIR__), "gpu"))
gpu_functional()::Bool = (s = GPU_SUPPORT[]; s !== nothing && s.functional)

function short_device_name(name::AbstractString)::String
    s = String(name)
    for p in ("NVIDIA ", "GeForce ", "Tesla ", "Quadro ")
        s = replace(s, p => "")
    end
    return filter(c -> isascii(c) && (isletter(c) || isdigit(c) || c == '-'), s)
end

gpu_version_suffix()::String =
    (gpu_functional() && env_backend_mode() !== :cpu) ? "+gpu-" * (GPU_SUPPORT[]::GpuSupport).device : ""

# Loads CUDA.jl from the stacked gpu environment (D1). Returns true when a functional GPU is available.
function load_gpu_support!(; force::Bool = false)::Bool
    GPU_SUPPORT[] === nothing || return gpu_functional()
    mode = env_backend_mode()
    (mode === :cpu && !force) && return false
    dir = gpu_env_dir()
    if !(isfile(joinpath(dir, "Project.toml")) && isfile(joinpath(dir, "Manifest.toml")))
        mode === :gpu && println(stderr, "gpu: no instantiated environment at ", dir)
        return false
    end
    dir in LOAD_PATH || push!(LOAD_PATH, dir)
    t0 = time()
    try
        Base.require(Main, :CUDA)
    catch e
        println(stderr, "gpu: loading CUDA.jl failed: ", sprint(showerror, e))
        return false
    end
    s = GPU_SUPPORT[]
    if s === nothing
        println(stderr, "gpu: CUDA.jl loaded but BioNetEngineCUDAExt did not register")
        return false
    end
    println(stderr, "gpu: ", s.functional ? "device " * s.device : "CUDA not functional",
        " (loaded in ", round(time() - t0; digits = 1), " s)")
    return s.functional
end

# ---------------------------------------------------------------- eligibility (pure)

function gpu_structural_reason(sim::Sim)::Union{Nothing,String}
    for p in sim.pops
        p isa GenPop && return "network contains generated components"
        p.n > 2^30 && return "population $(p.id) is too large for 32-bit thread indices"
    end
    for q in sim.projs
        q isa GenProj && return "network contains generated components"
        (q::BuiltinProj).stdp && return "network contains bionet.exp_cond_stdp (cpu only)"
    end
    return nothing
end

# Device bytes of make_backend's allocations (T bounded by n_pre + 1 entries), plus a 64 MiB margin.
function gpu_bytes_estimate(sim::Sim)::Int
    b = 0
    for p in sim.pops
        b += 4 * cld(p.n, 32) + 4
        p isa LifPop && (b += p.n * 24 + p.n * 8 * length(p.inc))
    end
    for q in sim.projs
        q isa BuiltinProj || continue
        b += q.n_post * q.D * 8 + 2 * (q.n_pre + 1) * 8 + length(q.targets) * 4
    end
    return b + 64 * 2^20
end

_cpu(verbose::Bool, why::String) = (verbose && println(stderr, "backend: cpu (", why, ")"); CpuBackend())

function choose_backend(sim::Sim, req::Symbol)::AbstractBackend
    req in (:env, :cpu, :gpu, :auto) || throw(ArgumentError("backend must be :env, :cpu, :gpu or :auto"))
    mode = req === :env ? env_backend_mode() : req
    verbose = GPU_SUPPORT[] !== nothing || mode === :gpu
    mode === :cpu && return _cpu(verbose, "cpu requested")
    s = GPU_SUPPORT[]
    s === nothing && return _cpu(verbose, "$mode: CUDA support not loaded")
    s.functional || return _cpu(verbose, "$mode: CUDA not functional")
    r = gpu_structural_reason(sim)
    r === nothing || return _cpu(verbose, "$mode: $r")
    thr = gpu_min_neurons()
    (mode === :auto && sim.neurons < thr) && return _cpu(verbose, "auto: $(sim.neurons) neurons < $thr")
    need = gpu_bytes_estimate(sim)
    free = s.free_bytes()
    need > 0.9 * free && return _cpu(verbose, "$mode: needs $(need >> 20) MiB, device has $(free >> 20) MiB free")
    b = try
        s.make(sim)
    catch e
        return _cpu(verbose, "$mode: gpu setup failed: " * sprint(showerror, e))
    end
    println(stderr, "backend: gpu ", s.device, " (", mode, ", ", sim.neurons, " neurons, ", sim.synapses, " synapses)")
    return b
end
```
Note on `Base.require(Main, :CUDA)`: the planner verified that `push!(LOAD_PATH, gpu)` followed by `using CUDA` (the same lookup) loads the extension. Do not replace this with `@eval`, `eval(` or `Meta.parse`; the hygiene grep forbids them.

### 3.9 `server.jl`
- `handle!(eng, ::BuildCmd)`:
  ```julia
  function handle!(eng::Engine, cmd::BuildCmd)
      pause!(eng)
      old = eng.sim
      sim = build_sim(cmd.spec, eng.reg)
      eng.sim = sim
      old === nothing || release_backend!(old.backend)
      write_built(eng.out, sim.neurons, sim.synapses, sim.bytes)
      return nothing
  end
  ```
- `main(args)`: directly after the `if !ignore_eof ... end` block and before `sock = accept(server)`, insert `load_gpu_support!()`. Stdout is already redirected to stderr at that point, so anything CUDA prints goes to stderr.

### 3.10 Tests touched outside `test_gpu.jl`
- `test/runtests.jl`: append `"gpu"` as the last element of `ALL_STEMS`.
- `test/test_server.jl`: replace `@test endswith(r["Ready"]["engine_version"], "+threads2")` with `@test occursin("+threads2", r["Ready"]["engine_version"])`. On a machine with the gpu environment installed, the spawned engine appends `+gpu-...`.

---

## §4 The extension: device data structures (`device.jl`)

`ext/BioNetEngineCUDAExt/BioNetEngineCUDAExt.jl` (full content):
```julia
module BioNetEngineCUDAExt

using BioNetEngine
using BioNetEngine: Sim, LifPop, PoissonPop, BuiltinProj, SpikeList, AbstractBackend, NonFiniteError, GpuSupport,
    GPU_SUPPORT, apply_pending_log!, sm64_at, u53, _f32, short_device_name
import BioNetEngine: backend_name, backend_step!, sample_probes!, sync_host!, upload_state!, probes_changed!,
    release_backend!
using CUDA
using CUDA: i32

include("devmath.jl")
include("kernels.jl")
include("device.jl")
include("step.jl")
include("sync.jl")
include("diag.jl")

function __init__()
    ok = try
        CUDA.functional()
    catch
        false
    end
    dev = ok ? short_device_name(CUDA.name(CUDA.device())) : ""
    GPU_SUPPORT[] = GpuSupport(ok, dev, () -> (CUDA.reclaim(); Int(CUDA.free_memory())), make_backend)
    return nothing
end

end # module
```

`device.jl`:
```julia
# Device state (docs/plans/gpu.md §4). One G* entry per sim population, in spec order.

const DVec{T} = CuArray{T,1,CUDA.DeviceMemory}   # concrete field types: CuVector{T} alone is a UnionAll
const DMat{T} = CuArray{T,2,CUDA.DeviceMemory}
const THREADS = 256
nblocks(n::Integer) = max(1, cld(Int(n), THREADS))
dev(x::Array) = CuArray(x)
dev1(x::Vector{T}) where {T} = isempty(x) ? CuArray(T[zero(T)]) : CuArray(x)   # never pass a 0-length buffer
exclusive_offsets(v::Vector{Int64}) = cumsum(vcat(Int64(0), v))[1:end-1]

struct GLif
    pop::Int                     # index in sim.pops
    n::Int32
    v::DVec{Float64}
    refr::DVec{UInt32}
    isyn::DVec{Float64}
    G::DMat{Float64}             # n × max(nin,1); column r = g of the r-th incoming projection (spec order)
    ring::DVec{Float64}          # incoming rings concatenated; ring r element (slot, j) at ring_off[r] + slot*n + j
    inc::Vector{Int}             # sim.projs indices of incoming projections, spec order (= LifPop.inc order)
    ring_off::Vector{Int64}      # 0-based element offsets (host copy)
    ring_off_d::DVec{Int64}
    D_d::DVec{Int64}             # D = d + 1 per incoming projection
    erev_h::Vector{Float64}      # last uploaded e_rev / p_syn per incoming projection
    psyn_h::Vector{Float64}
    erev_d::DVec{Float64}
    psyn_d::DVec{Float64}
    cnt::DVec{UInt32}            # deposit counts, all zero between steps
    woff::Int32                  # 0-based word offset of this pop's bitmap in out
    nwords::Int32
    flag::Int32                  # 1-based index of this pop's non-finite flag in out
    spikes::SpikeList            # the host LifPop.spikes (decoded into every step)
end

struct GPoisson
    pop::Int
    n::Int32
    woff::Int32
    nwords::Int32
    flag::Int32                  # unused (Poisson state is never non-finite); kept so both types share fields
    spikes::SpikeList
end

struct GProj
    proj::Int                    # index in sim.projs
    pre::Int                     # index in sim.pops (pre)
    post::Int                    # index in sim.pops (post) = index in b.pops of the post GLif
    r::Int                       # position among the post's incoming projections
    pre_woff::Int32
    pre_nwords::Int32
    row_ptr::DVec{Int64}         # host row_ptr (1-based)
    targets::DVec{Int32}         # host targets (1-based post indices); length >= 1
    T::DVec{Float64}             # T[c+1] = sum of c copies of w0, added left to right from 0.0
    d::Int64
    D::Int64
    pre_spikes::SpikeList        # host spikes of the pre pop (for event counts)
    row_ptr_h::Vector{Int64}     # host row_ptr (for event counts)
end

mutable struct GpuBackend <: AbstractBackend
    device::String
    pops::Vector{Union{GLif,GPoisson}}
    projs::Vector{GProj}
    out::DVec{UInt32}            # [bitmaps of all pops ; one flag word per pop]
    out_h::Vector{UInt32}        # pinned host mirror of out
    pidx::Vector{DVec{Int32}}    # per sim.probes entry: 1-based neuron indices
    pbuf::DVec{Float64}
    pbuf_h::Vector{Float64}
    host_stale::Bool             # true after a device step until sync_host!
end

backend_name(::GpuBackend) = "gpu"

function make_gpop(sim::Sim, k::Int, woff::Int32, nw::Int32, flag::Int32)
    p = sim.pops[k]
    p isa PoissonPop && return GPoisson(k, Int32(p.n), woff, nw, flag, p.spikes)
    p = p::LifPop
    inc = Int[qi for qi in eachindex(sim.projs) if sim.projs[qi].post == k]
    qs = BuiltinProj[sim.projs[qi]::BuiltinProj for qi in inc]
    off = exclusive_offsets(Int64[length(q.ring) for q in qs])
    Gh = isempty(qs) ? zeros(p.n, 1) : reduce(hcat, [q.g for q in qs])
    Rh = isempty(qs) ? [0.0] : reduce(vcat, [vec(q.ring) for q in qs])
    erev = Float64[q.e_rev[] for q in qs]
    psyn = Float64[q.p_syn for q in qs]
    return GLif(k, Int32(p.n), dev(p.v), dev(p.refr), dev(p.i_syn), dev(Gh), dev(Rh), inc, off, dev1(off),
        dev1(Int64[q.D for q in qs]), erev, psyn, dev1(copy(erev)), dev1(copy(psyn)), CUDA.zeros(UInt32, p.n),
        woff, nw, flag, p.spikes)
end

function count_table(q::BuiltinProj)::Vector{Float64}
    w0 = isempty(q.w) ? 0.0 : q.w[1]
    all(x -> x === w0, q.w) || error("projection $(q.id) has non-uniform weights")
    indeg = zeros(Int, q.n_post)
    for t in q.targets
        indeg[t] += 1
    end
    kmax = isempty(indeg) ? 0 : maximum(indeg)
    T = Vector{Float64}(undef, kmax + 1)
    T[1] = 0.0
    for c in 2:(kmax + 1)
        T[c] = T[c - 1] + w0          # same additions, same order as the CPU ring sum
    end
    return T
end

function make_gproj(sim::Sim, qi::Int, pops::Vector{Union{GLif,GPoisson}})::GProj
    q = sim.projs[qi]::BuiltinProj
    g = pops[q.post]::GLif
    pre = pops[q.pre]
    return GProj(qi, q.pre, q.post, findfirst(==(qi), g.inc)::Int, pre.woff, pre.nwords, dev(q.row_ptr),
        dev1(q.targets), dev(count_table(q)), Int64(q.d), Int64(q.D), pre.spikes, q.row_ptr)
end

function pinned(n::Int)::Vector{UInt32}
    h = zeros(UInt32, n)
    try
        CUDA.pin(h)
    catch e
        println(stderr, "gpu: pinning the host spike buffer failed (", sprint(showerror, e), "); using pageable memory")
    end
    return h
end

function make_backend(sim::Sim)::GpuBackend
    npop = length(sim.pops)
    nw = Int32[cld(p.n, 32) for p in sim.pops]
    woff = Int32.(exclusive_offsets(Int64.(nw)))
    nwtot = Int(sum(nw; init = Int32(0)))
    pops = Union{GLif,GPoisson}[make_gpop(sim, k, woff[k], nw[k], Int32(nwtot + k)) for k in 1:npop]
    projs = GProj[make_gproj(sim, qi, pops) for qi in eachindex(sim.projs)]
    b = GpuBackend(short_device_name(CUDA.name(CUDA.device())), pops, projs, CUDA.zeros(UInt32, nwtot + npop),
        pinned(nwtot + npop), DVec{Int32}[], CUDA.zeros(Float64, 1), zeros(1), false)
    probes_changed!(b, sim)
    compile_kernels!(b, sim)
    return b
end
```
`make_gproj` is only reached for networks that passed `gpu_structural_reason`, so every projection is a `BuiltinProj` without STDP.

---

## §5 Kernels and launch configuration

### 5.1 `devmath.jl` (full content)
```julia
# Binary64 arithmetic with explicit round-to-nearest PTX instructions (docs/plans/gpu.md D7).
# CUDA.jl compiles with FMA contraction enabled (GPUCompiler ptx.jl: fma_contraction = true), so a plain
# `a * b + c` in a kernel becomes fma.rn.f64 and differs from the CPU in the last bit (planner measured
# 48 513 / 1e6 LIF updates). Inline asm is opaque to LLVM, and ptxas never contracts .rn instructions.
# Every Float64 + - * in kernels.jl uses these. They run only on the device.
@inline dmul(a::Float64, b::Float64) = Base.llvmcall(
    """%3 = call double asm "mul.rn.f64 \$0, \$1, \$2;", "=d,d,d"(double %0, double %1)
    ret double %3""", Float64, Tuple{Float64,Float64}, a, b)
@inline dadd(a::Float64, b::Float64) = Base.llvmcall(
    """%3 = call double asm "add.rn.f64 \$0, \$1, \$2;", "=d,d,d"(double %0, double %1)
    ret double %3""", Float64, Tuple{Float64,Float64}, a, b)
@inline dsub(a::Float64, b::Float64) = Base.llvmcall(
    """%3 = call double asm "sub.rn.f64 \$0, \$1, \$2;", "=d,d,d"(double %0, double %1)
    ret double %3""", Float64, Tuple{Float64,Float64}, a, b)
```

### 5.2 `kernels.jl` (full content)
```julia
# CUDA kernels for the builtin components (docs/plans/gpu.md §5). Neuron index j is 1-based; bitmap word w is
# 0-based (bit b of word w = neuron 32w + b + 1). All Float64 + - * use dadd/dsub/dmul.

@inline thread_index() = (blockIdx().x - 1i32) * blockDim().x + threadIdx().x

# Every lane of the warp must reach this (no early return before it in the calling kernel).
@inline function write_ballot!(out, woff::Int32, nwords::Int32, j::Int32, spiked::Bool)
    m = vote_ballot_sync(0xffffffff, spiked)
    w = (j - 1i32) >> 5
    if laneid() == 1i32 && w < nwords
        @inbounds out[woff + w + 1i32] = m
    end
    return nothing
end

# BNSS S1 + S2 + S3 for one bionet.lif population (D6). Thread j owns neuron j and entry j of every incoming
# g and ring, so no other thread reads or writes them during this kernel.
function lif_kernel!(v, refr, isyn, G, ring, ring_off, Dv, erev, psyn, nin::Int32, n::Int64, N::Int32,
                     v_rest::Float64, v_reset::Float64, v_th::Float64, i_e::Float64, rm::Float64, p_m::Float64,
                     n_ref::UInt32, out, woff::Int32, nwords::Int32, flag::Int32)
    j = thread_index()
    spiked = false
    if j <= N
        @inbounds begin
            vj = v[j]
            s = 0.0
            for r in 1i32:nin
                k = ring_off[r] + (n % Dv[r]) * Int64(N) + Int64(j)   # ring_q[slot*N + j], slot = n mod D_q
                gj = dadd(G[j, r], ring[k])                           # S1 deliver
                ring[k] = 0.0
                s = dadd(s, dmul(gj, dsub(erev[r], vj)))              # S2 i_syn += g * (e_rev - v)
                G[j, r] = dmul(gj, psyn[r])                           # S3 decay
            end
            isyn[j] = s
            rj = refr[j]
            if rj > 0x00000000
                refr[j] = rj - 0x00000001
                v[j] = v_reset
            else
                v_inf = dadd(v_rest, dmul(dadd(s, i_e), rm))          # v_rest + (i_syn + i_e) * rm
                vn = dadd(v_inf, dmul(dsub(vj, v_inf), p_m))          # v_inf + (v - v_inf) * p_m
                if vn >= v_th
                    vn = v_reset
                    refr[j] = n_ref
                    spiked = true
                end
                v[j] = vn
                isfinite(vn) || (out[flag] = 0x00000001)              # same position as the CPU check
            end
        end
    end
    write_ballot!(out, woff, nwords, j, spiked)
    return nothing
end

# BNSS S2 for one bionet.poisson population.
function poisson_kernel!(out, woff::Int32, nwords::Int32, key::UInt64, n::UInt64, N::Int32, p_spike::Float64)
    j = thread_index()
    spiked = false
    if j <= N
        x = sm64_at(key, n * (N % UInt64) + ((j - 1i32) % UInt64))
        spiked = u53(x) < p_spike
    end
    write_ballot!(out, woff, nwords, j, spiked)
    return nothing
end

# BNSS S4, part 1: one warp per bitmap word of the pre pop; lanes stride each spiking neuron's CSR row and
# count deposits per post neuron with integer atomics (exact, order-independent; D5).
function deposit_kernel!(cnt, out, woff::Int32, nwords::Int32, row_ptr, targets)
    w = (thread_index() - 1i32) >> 5
    w < nwords || return nothing                     # w is the same for the whole warp
    lane = laneid()
    m = @inbounds out[woff + w + 1i32]
    while m != 0x00000000
        i = (w << 5) + (trailing_zeros(m) % Int32) + 1i32
        m &= m - 0x00000001
        a = @inbounds row_ptr[i]
        e = @inbounds row_ptr[i + 1i32]
        s = a + Int64(lane - 1i32)
        while s < e
            t = @inbounds targets[s]
            CUDA.atomic_add!(pointer(cnt, t), 0x00000001)
            s += 32
        end
    end
    return nothing
end

# BNSS S4, part 2: ring_q[slot*N + j] = T[c+1] for the c deposits of this step (the slot is +0.0 before, §8).
function finalize_kernel!(ring, off::Int64, slot::Int64, N::Int32, cnt, T)
    j = thread_index()
    if j <= N
        @inbounds begin
            c = cnt[j]
            if c != 0x00000000
                ring[off + slot * Int64(N) + Int64(j)] = T[Int64(c) + 1]
                cnt[j] = 0x00000000
            end
        end
    end
    return nothing
end

# Probe gathers: dst[off + m] = src[idx[m]].
function gather_f64!(dst, off::Int32, src, idx, M::Int32)
    m = thread_index()
    m <= M && (@inbounds dst[off + m] = src[idx[m]])
    return nothing
end
function gather_u32!(dst, off::Int32, src, idx, M::Int32)
    m = thread_index()
    m <= M && (@inbounds dst[off + m] = Float64(src[idx[m]]))
    return nothing
end

# Self-check of the arithmetic helpers (diag.jl).
function ops_kernel!(mul, add, sub, a, b, n::Int32)
    i = thread_index()
    if i <= n
        @inbounds begin
            mul[i] = dmul(a[i], b[i])
            add[i] = dadd(a[i], b[i])
            sub[i] = dsub(a[i], b[i])
        end
    end
    return nothing
end
```

### 5.3 Launch configuration

| kernel | threads | blocks | launches per step |
|---|---|---|---|
| `lif_kernel!` | 256 | `cld(N, 256)` | 1 per LIF pop |
| `poisson_kernel!` | 256 | `cld(N, 256)` | 1 per Poisson pop |
| `deposit_kernel!` | 256 (8 warps) | `cld(nwords_pre, 8)` (one warp per bitmap word) | 1 per projection |
| `finalize_kernel!` | 256 | `cld(N_post, 256)` | 1 per projection |
| `gather_f64!` / `gather_u32!` | 256 | `cld(M, 256)` | 1 per probe, only in `sample_probes!` |

All launches go to the task-local default stream, in this order: pop kernels in spec order, then for each projection in spec order its deposit followed by its finalize. Then comes the single `copyto!(out_h, out)`, which synchronises the stream. Stream order supplies every dependency (§8). `blocks × 256 >= 32 × nwords` always holds, so every bitmap word is written in every step.

---

## §6 Host side of a GPU step (`step.jl`)

### 6.1 Mapping to BNSS-1 (§3.8 of refengine.md)

| BNSS | CPU (`cpu_step!`) | GPU (`backend_step!`) |
|---|---|---|
| S0 | `apply_pending_log!` | same call on the host; `refresh_inputs!` re-uploads `e_rev`/`p_syn` of a LIF pop's incoming projections if any changed |
| S1 | `deliver_chunk!` per projection | inside `lif_kernel!` of the post pop (`gj = g + ring[slot]`, `ring[slot] = 0.0`) |
| S2 | `update_chunk!` per pop | `lif_kernel!` / `poisson_kernel!`, spike bits by ballot into `out` |
| (non-finite) | `check_nonfinite!` after region 1 | flag word per LIF pop in `out`, checked after the copy (last flagged pop in spec order wins, like CPU P = 1) |
| S3 | `decay_chunk!` | inside `lif_kernel!` (`G[j,r] = gj * p_syn`) |
| S4 | `deposit_chunk!` (ring += w in pre-ascending order) | `deposit_kernel!` (integer counts) + `finalize_kernel!` (`ring = T[c+1]`) |
| S5 | `stdp_step!` | none (STDP networks are CPU-only, D8) |
| S6 | spikes in `pop.spikes`; probes sampled by the server | bitmaps copied once and decoded into `pop.spikes` (ascending); probes gathered in `sample_probes!` |
| n | `sim.n += 1`, horizon, counters | same, on the host |

### 6.2 `step.jl` (full content)
```julia
# GPU step (docs/plans/gpu.md §6). The only synchronisation point is copyto!(b.out_h, b.out).

lif_args(b::GpuBackend, g::GLif, p::LifPop, n::Int64) = (g.v, g.refr, g.isyn, g.G, g.ring, g.ring_off_d, g.D_d,
    g.erev_d, g.psyn_d, Int32(length(g.inc)), n, g.n, p.par[3], p.par[4], p.par[5], p.par[7], p.rm, p.p_m,
    p.n_ref, b.out, g.woff, g.nwords, g.flag)
poisson_args(b::GpuBackend, g::GPoisson, p::PoissonPop, n::Int64) =
    (b.out, g.woff, g.nwords, p.key, n % UInt64, g.n, p.p_spike)
deposit_args(b::GpuBackend, gq::GProj) =
    ((b.pops[gq.post]::GLif).cnt, b.out, gq.pre_woff, gq.pre_nwords, gq.row_ptr, gq.targets)
function finalize_args(b::GpuBackend, gq::GProj, n::Int64)
    g = b.pops[gq.post]::GLif
    return (g.ring, g.ring_off[gq.r], (n + gq.d) % gq.D, g.n, g.cnt, gq.T)
end

function refresh_inputs!(g::GLif, sim::Sim)
    changed = false
    @inbounds for r in eachindex(g.inc)
        q = sim.projs[g.inc[r]]::BuiltinProj
        e = q.e_rev[]
        ps = q.p_syn
        if e !== g.erev_h[r] || ps !== g.psyn_h[r]
            g.erev_h[r] = e
            g.psyn_h[r] = ps
            changed = true
        end
    end
    if changed
        copyto!(g.erev_d, 1, g.erev_h, 1, length(g.erev_h))
        copyto!(g.psyn_d, 1, g.psyn_h, 1, length(g.psyn_h))
    end
    return nothing
end

function launch_pop!(b::GpuBackend, g::GLif, sim::Sim, n::Int64)
    refresh_inputs!(g, sim)
    @cuda threads=THREADS blocks=nblocks(g.n) lif_kernel!(lif_args(b, g, sim.pops[g.pop]::LifPop, n)...)
    return nothing
end
function launch_pop!(b::GpuBackend, g::GPoisson, sim::Sim, n::Int64)
    @cuda threads=THREADS blocks=nblocks(g.n) poisson_kernel!(poisson_args(b, g, sim.pops[g.pop]::PoissonPop, n)...)
    return nothing
end
function launch_proj!(b::GpuBackend, gq::GProj, n::Int64)
    @cuda threads=THREADS blocks=max(1, cld(Int(gq.pre_nwords), 8)) deposit_kernel!(deposit_args(b, gq)...)
    @cuda threads=THREADS blocks=nblocks((b.pops[gq.post]::GLif).n) finalize_kernel!(finalize_args(b, gq, n)...)
    return nothing
end

# Compile every kernel at Build (the host's Build timeout is 60 s; heartbeat during Run is only 10 s).
function compile_kernels!(b::GpuBackend, sim::Sim)
    for g in b.pops
        if g isa GLif
            @cuda launch=false lif_kernel!(lif_args(b, g, sim.pops[g.pop]::LifPop, Int64(0))...)
        else
            @cuda launch=false poisson_kernel!(poisson_args(b, g, sim.pops[g.pop]::PoissonPop, Int64(0))...)
        end
    end
    for gq in b.projs
        @cuda launch=false deposit_kernel!(deposit_args(b, gq)...)
        @cuda launch=false finalize_kernel!(finalize_args(b, gq, Int64(0))...)
    end
    return nothing
end

function decode_spikes!(sl::SpikeList, out::Vector{UInt32}, woff::Int32, nwords::Int32)
    c = 0
    idx = sl.idx
    @inbounds for w in 1:Int(nwords)
        m = out[Int(woff) + w]
        while m != 0x00000000
            c += 1
            idx[c] = Int32(32 * (w - 1) + trailing_zeros(m) + 1)
            m &= m - 0x00000001
        end
    end
    sl.n = c
    return nothing
end

function row_events(rp::Vector{Int64}, sl::SpikeList)::Int64
    ev = Int64(0)
    @inbounds for m in 1:sl.n
        i = Int(sl.idx[m])
        ev += rp[i + 1] - rp[i]
    end
    return ev
end

function backend_step!(b::GpuBackend, sim::Sim)
    n = sim.n
    apply_pending_log!(sim)                         # S0
    for g in b.pops                                 # S1 + S2 + S3
        launch_pop!(b, g, sim, n)
    end
    for gq in b.projs                               # S4
        launch_proj!(b, gq, n)
    end
    copyto!(b.out_h, b.out)                         # sync point
    b.host_stale = true
    bad = 0
    for g in b.pops                                 # S6 spikes
        decode_spikes!(g.spikes, b.out_h, g.woff, g.nwords)
        (g isa GLif && b.out_h[g.flag] != 0x00000000) && (bad = g.pop)
    end
    sim.n = n + 1
    sim.horizon = max(sim.horizon, sim.n)
    bad == 0 || throw(NonFiniteError(sim.pops[bad].id, n))
    ev = Int64(0)
    for gq in b.projs
        ev += row_events(gq.row_ptr_h, gq.pre_spikes)
    end
    sim.ctr_neuron_steps += sim.neurons
    sim.ctr_syn_events += ev
    return nothing
end
```
The order around the non-finite check matches `check_nonfinite!` on the CPU: `sim.n = n + 1` and the horizon are set, then `NonFiniteError(owner, n)` is thrown. On the CPU the throw happens before S4; on the GPU, S4 has already run on the device. That difference never becomes visible, because every caller (`step_failed!`, the Seek error path) rolls back through `restore!`, which re-uploads the full state and clears the flags (§7).

---

## §7 Sync, upload, snapshots, probes, release (`sync.jl`, `diag.jl`)

```julia
# Host <-> device state transfers (docs/plans/gpu.md D9). The device is authoritative after a GPU step
# (host_stale = true) until sync_host!; the host is authoritative after upload_state!.

function pull_lif!(g::GLif, sim::Sim)
    p = sim.pops[g.pop]::LifPop
    copyto!(p.v, g.v)
    copyto!(p.refr, g.refr)
    copyto!(p.i_syn, g.isyn)
    N = Int(g.n)
    for (r, qi) in enumerate(g.inc)
        q = sim.projs[qi]::BuiltinProj
        copyto!(q.g, 1, g.G, (r - 1) * N + 1, N)
        copyto!(q.ring, 1, g.ring, g.ring_off[r] + 1, length(q.ring))
    end
    return nothing
end

function push_lif!(g::GLif, sim::Sim)
    p = sim.pops[g.pop]::LifPop
    copyto!(g.v, p.v)
    copyto!(g.refr, p.refr)
    copyto!(g.isyn, p.i_syn)
    N = Int(g.n)
    for (r, qi) in enumerate(g.inc)
        q = sim.projs[qi]::BuiltinProj
        copyto!(g.G, (r - 1) * N + 1, q.g, 1, N)
        copyto!(g.ring, g.ring_off[r] + 1, q.ring, 1, length(q.ring))
    end
    fill!(g.cnt, 0x00000000)
    return nothing
end

function sync_host!(b::GpuBackend, sim::Sim)
    b.host_stale || return nothing
    for g in b.pops
        g isa GLif && pull_lif!(g, sim)
    end
    b.host_stale = false
    return nothing
end

function upload_state!(b::GpuBackend, sim::Sim)
    for g in b.pops
        g isa GLif && push_lif!(g, sim)
    end
    L = length(b.out)
    fill!(view(b.out, (L - length(b.pops) + 1):L), 0x00000000)
    b.host_stale = false
    return nothing
end

function probes_changed!(b::GpuBackend, sim::Sim)
    foreach(CUDA.unsafe_free!, b.pidx)
    b.pidx = DVec{Int32}[CuArray(Int32.(pr.idx)) for pr in sim.probes]
    tot = max(1, sum(length(pr.idx) for pr in sim.probes; init = 0))
    if length(b.pbuf) < tot
        CUDA.unsafe_free!(b.pbuf)
        b.pbuf = CUDA.zeros(Float64, tot)
        b.pbuf_h = zeros(tot)
    end
    return nothing
end

function sample_probes!(b::GpuBackend, sim::Sim)
    isempty(sim.probes) && return nothing
    off = Int32(0)
    for (k, pr) in enumerate(sim.probes)
        g = b.pops[pr.pop]::GLif              # probes exist only on LIF pops (add_probe! rejects Poisson)
        M = Int32(length(pr.idx))
        idx = b.pidx[k]
        if pr.state == "v"
            @cuda threads=THREADS blocks=nblocks(M) gather_f64!(b.pbuf, off, g.v, idx, M)
        elseif pr.state == "i_syn"
            @cuda threads=THREADS blocks=nblocks(M) gather_f64!(b.pbuf, off, g.isyn, idx, M)
        else
            @cuda threads=THREADS blocks=nblocks(M) gather_u32!(b.pbuf, off, g.refr, idx, M)
        end
        off += M
    end
    copyto!(b.pbuf_h, 1, b.pbuf, 1, Int(off))
    m0 = 0
    for pr in sim.probes
        for m in eachindex(pr.vals)
            pr.vals[m] = _f32(b.pbuf_h[m0 + m])
        end
        m0 += length(pr.vals)
    end
    return nothing
end

function release_backend!(b::GpuBackend)
    for g in b.pops
        g isa GLif || continue
        foreach(CUDA.unsafe_free!, (g.v, g.refr, g.isyn, g.G, g.ring, g.ring_off_d, g.D_d, g.erev_d, g.psyn_d, g.cnt))
    end
    for gq in b.projs
        foreach(CUDA.unsafe_free!, (gq.row_ptr, gq.targets, gq.T))
    end
    foreach(CUDA.unsafe_free!, b.pidx)
    CUDA.unsafe_free!(b.out)
    CUDA.unsafe_free!(b.pbuf)
    return nothing
end
```
Probes are gathered at sample time, not inside the step. That way a Seek that restores a snapshot without replaying any step still reports correct probe values.

Snapshots need no GPU code: `take_snapshot`, `snapshot_bytes` and `state_hash` call `sync_host!` first, and `restore!` calls `upload_state!` last. Build takes its step-0 snapshot right after `make_backend` uploaded the host state, so `host_stale == false` and the sync is a no-op.

`diag.jl` (full content):
```julia
# Self-checks used by test/test_gpu.jl and tools/gpu_check.jl.

function check_ops(a::Vector{Float64}, b::Vector{Float64})
    n = length(a)
    da, db = CuArray(a), CuArray(b)
    m, s, d = CUDA.zeros(Float64, n), CUDA.zeros(Float64, n), CUDA.zeros(Float64, n)
    @cuda threads=THREADS blocks=nblocks(n) ops_kernel!(m, s, d, da, db, Int32(n))
    return Array(m), Array(s), Array(d)
end

function lif_ptx()::String
    v = CUDA.zeros(Float64, 64); r = CUDA.zeros(UInt32, 64); is = CUDA.zeros(Float64, 64)
    G = CUDA.zeros(Float64, 64, 1); ring = CUDA.zeros(Float64, 128)
    off = CuArray(Int64[0]); D = CuArray(Int64[2]); e = CuArray([0.0]); p = CuArray([0.9]); out = CUDA.zeros(UInt32, 3)
    io = IOBuffer()
    CUDA.@device_code_ptx io=io @cuda launch=false lif_kernel!(v, r, is, G, ring, off, D, e, p, Int32(1), Int64(0),
        Int32(64), -65.0, -70.0, -50.0, 0.0, 0.08, 0.99, UInt32(20), out, Int32(0), Int32(2), Int32(3))
    return String(take!(io))
end

function poisson_ptx()::String
    out = CUDA.zeros(UInt32, 3)
    io = IOBuffer()
    CUDA.@device_code_ptx io=io @cuda launch=false poisson_kernel!(out, Int32(0), Int32(2), UInt64(1), UInt64(0),
        Int32(64), 0.01)
    return String(take!(io))
end
```

---

## §8 Determinism argument

Claim: for a network the GPU accepts, after every step the host-visible state (`v`, `refr`, `i_syn`, `g`, `ring`, `w`), the spike lists and the probe values are bit-identical to `cpu_step!` for any P.
1. **Same operations, same order, same rounding.** Each float operation in `lif_kernel!` corresponds to exactly one operation of `update_chunk!`/`deliver_chunk!`/`decay_chunk!` with the same operands, in the same order. All are IEEE binary64 round-to-nearest-even (`.rn`), so the device cannot fuse them. PTX tests assert there is no `fma.` and no unqualified `add|sub|mul.f64` in the LIF kernel. Comparisons are exact. No division, `exp` or `log` runs on the device. Derived constants come from the host's `derive!` (with `bn_exp`).
2. **The fusion is legal (D6).** Every builtin projection's post pop is a LIF pop, and `g_q[j]`/`ring_q[·, j]` are read and written only by S1/S2/S3 for post neuron `j`. Thread `j` performs, for each incoming `q` in spec order, S1 → use in S2 → S3, which is the per-neuron restriction of the CPU's phase-wise order.
3. **Poisson** uses the engine's `sm64_at`/`u53` (pure UInt64 wrap-around arithmetic, an exact `UInt64 → Float64` conversion of a value below 2^53, and a multiplication by 2^-53), with the counter `n*N + (j-1)`.
4. **Deposits.** Ring slot `(n+d) mod D` (D = d + 1) is the slot `(n-1) mod D`, which S1 of step n-1 set to `+0.0`. At n = 0 the ring is all zeros, and a snapshot is taken between steps, so restores preserve this. The CPU adds `w[s] = w0` once per (spiking pre, synapse) into that slot. Distinct projections have distinct rings, so the slot equals `T[c+1]` with `c` = number of deposits. `count_table` computes `T` with the same left-to-right additions starting from `0.0`. `c` is computed with integer atomics, whose result does not depend on order. The host checks weight uniformity.
5. **No other races.** Bitmap words are written by lane 1 of their warp only. Flags are written with the same value by any writer (benign). `cnt[j]` is touched only by atomics in deposit and by thread `j` in finalize, and these are separate launches in stream order. One `cnt` buffer per post pop is reused by its projections in sequence, and finalize leaves it at zero.
6. **Spike lists** are decoded word by word, bit by bit, which yields ascending neuron order (the CPU merge order). Event counters come from host `row_ptr`, so they equal the CPU's per-row sums.
7. **Probes** apply the same `_f32` on the host to the same `Float64`/`UInt32` values.
8. **Across GPUs** (P100 and 4090) the same `.rn` operations give the same bits; no tolerance tests are planned. If a GPU-vs-CPU mismatch ever appears, debug in this order before suspecting the scheme: PTX for `fma` → kernel argument order (`par[3]` v_rest, `[4]` v_reset, `[5]` v_th, `[7]` i_e) → ring offset and slot → `T` table → bit decode.

---

## §9 Tests (`test/test_gpu.jl`)

The file has two parts. Part A always runs. Part B runs only when `load_gpu_support!(force = true)` returns true; otherwise it records one `@test_skip`.

World-age rule: the load must be its own top-level statement, and all later code must be later top-level statements, so that the extension's methods are visible. Every build and step goes through `Base.invokelatest`, as `common.jl` already does (`build`, `stepsim!`, `run_record!`).

### 9.1 Part A (no CUDA needed)
```julia
using BioNetEngine: state_hash, spikes_hash, take_snapshot, restore!, set_param!, seek!, sync_host!, upload_state!,
    backend_name, short_device_name, gpu_bytes_estimate, gpu_structural_reason, sample_probes!, add_probe!, rollback!

@testset "backend helpers" begin
    @test short_device_name("NVIDIA GeForce RTX 4090") == "RTX4090"
    @test short_device_name("Tesla P100-PCIE-16GB") == "P100-PCIE-16GB"
    withenv("BIONET_BACKEND" => "cpu") do; @test BNE.env_backend_mode() === :cpu; end
    withenv("BIONET_BACKEND" => "GPU") do; @test BNE.env_backend_mode() === :gpu; end
    withenv("BIONET_BACKEND" => nothing) do; @test BNE.env_backend_mode() === :auto; end
    withenv("BIONET_BACKEND" => "bogus") do; @test BNE.env_backend_mode() === :auto; end
    withenv("BIONET_GPU_MIN_NEURONS" => "123") do; @test BNE.gpu_min_neurons() == 123; end
    withenv("BIONET_GPU_MIN_NEURONS" => nothing) do; @test BNE.gpu_min_neurons() == BNE.GPU_MIN_NEURONS_DEFAULT; end
    sim = build(N1()...)
    @test gpu_structural_reason(sim) === nothing
    @test occursin("exp_cond_stdp", gpu_structural_reason(build(G2()...)))
    @test gpu_bytes_estimate(sim) == 67_179_160
    @test backend_name(sim) == "cpu"
    @test_throws ArgumentError BNE.choose_backend(sim, :fast)
end
```
`67_179_160` is the formula of §3.8 for N1: 70 296 bytes plus the 64 MiB margin (planner-computed).

### 9.2 Part B setup
Layout of the rest of the file, in this order, everything at top level:
1. `using Random: Xoshiro` (put it at the very top of the file, next to the `using BioNetEngine: ...` line).
2. `const GPU_OK = BNE.load_gpu_support!(force = true)`. This is its own top-level statement.
3. `const GX = GPU_OK ? Base.get_extension(BNE, :BioNetEngineCUDAExt) : nothing`.
4. All helper definitions below, plus `seek_run` of §9.3 item 7, as top-level definitions. Never define a function inside the `if`. The helpers call the engine only through `Base.invokelatest` or through `common.jl` helpers that already do.
5. The test block:
```julia
if !GPU_OK
    @testset "gpu (skipped)" begin
        @test_skip "CUDA not functional or gpu environment not instantiated"
    end
else
    # the §9.3 testsets, in order, each a @testset; nothing else in this branch
end
```
The `if` runs after `GPU_OK` was computed in an earlier top-level statement, so the extension's methods are visible inside it. Do not create any other test file.

Helpers (top level):
```julia
gbuild(dt, seed, pops, projs; backend = :gpu, P = 1) =
    Base.invokelatest(BNE.build_sim, spec_of(dt, seed, pops, projs), default_registry(); P = P, threaded = false,
        backend = backend)
gbuild(t::Tuple; kw...) = gbuild(t...; kw...)
cbuild(t::Tuple) = gbuild(t...; backend = :cpu)
counts_of(rec, np) = (c = zeros(Int, np); for r in rec; c[r[2] + 1] += 1; end; c)
function G2ns()
    dt, seed, pops, projs = G2()
    projs = copy(projs)
    q = projs[1]
    projs[1] = (q[1], q[2], q[3], "bionet.exp_cond", q[5], q[6], q[7], q[8])
    return (dt, seed, pops, projs)
end
MIX() = (0.1, 77,
    [("in", 200, "bionet.poisson", ["rate" => 0.05]), ("a", 300, "bionet.lif", ["i_e" => 150.0]),
        ("b", 100, "bionet.lif", ["tau_m" => 10.0, "c_m" => 100.0, "i_e" => 100.0])],
    [("in_a", "in", "a", "bionet.exp_cond", (:prob, 0.1), 1.0, 0.5, []),
        ("in_a2", "in", "a", "bionet.exp_cond", (:indeg, 7), 0.3, 2.3, ["e_rev" => -10.0]),
        ("a_b", "a", "b", "bionet.exp_cond", :all, 0.2, 1.0, []),
        ("b_a", "b", "a", "bionet.exp_cond", (:indeg, 3), 2.0, 0.1, ["e_rev" => -80.0, "tau_syn" => 3.0]),
        ("a_a", "a", "a", "bionet.exp_cond", (:prob, 0.05), 0.5, 3.7, [])])
DENSE() = (0.1, 3,
    [("in", 20000, "bionet.poisson", ["rate" => 0.05]), ("a", 20000, "bionet.lif", [])],
    [("in_a", "in", "a", "bionet.exp_cond", (:indeg, 100), 0.5, 1.0, []),
        ("a_a", "a", "a", "bionet.exp_cond", (:indeg, 20), 0.5, 1.5, [])])
galloc(sim, n) = @allocated (for _ in 1:n; BNE.sim_step!(sim); end)
gpu_alloc_bound(sim) = 384 * (length(sim.pops) + 2 * length(sim.projs)) + 512
```
What these networks exercise: MIX has four incoming projections on `a` with D = 6, 24, 2 (d = 1, the smallest ring) and 38, two projections from the same pre pop, AllToAll, and distinct `e_rev`/`tau_syn`. DENSE has up to dozens of coincident deposits per post per step, which stresses `T`.

### 9.3 Part B testsets (exact expectations)
1. **"gpu selection"**
   - `backend_name(gbuild(G1())) == "gpu"`
   - `backend_name(gbuild(G2())) == "cpu"` (STDP)
   - `withenv("BIONET_GPU_MIN_NEURONS" => "100")`: `backend_name(gbuild(N1(); backend = :auto)) == "gpu"`
   - `withenv("BIONET_GPU_MIN_NEURONS" => "1000")`: `... == "cpu"` (N1 has 180 neurons)
   - `withenv("BIONET_BACKEND" => "cpu")`: `backend_name(gbuild(N1(); backend = :env)) == "cpu"`
   - `withenv("BIONET_BACKEND" => "gpu", "BIONET_GPU_MIN_NEURONS" => "1000000")`: `backend_name(gbuild(N1(); backend = :env)) == "gpu"` (an explicit `gpu` ignores the threshold)
   - With `BIONET_BACKEND` unset: `endswith(BNE.engine_version(), "+gpu-" * BNE.GPU_SUPPORT[].device)`
   - With it set to `cpu`: `!occursin("+gpu", BNE.engine_version())`
   - If `isdefined(@__MODULE__, :GEN1_AVAILABLE)`: `occursin("generated", gpu_structural_reason(build_gen1()))`
2. **"gpu arithmetic"**: `rng = Xoshiro(11)`; `a = (rand(rng, 100_000) .- 0.5) .* 10.0 .^ rand(rng, -8:8, 100_000)`, and `b` the same way. `m, s, d = GX.check_ops(a, b)`. Then `reinterpret(UInt64, m) == reinterpret(UInt64, a .* b)`, and the same for `a .+ b` and `a .- b`. Add `using Random: Xoshiro` at the top of the file.
3. **"gpu ptx"**: `p = GX.lif_ptx()`; `!occursin("fma.", p)`; `!occursin(r"\b(add|sub|mul)\.f64\b", p)`; `occursin("mul.rn.f64", p)`; `occursin("add.rn.f64", p)`; `!occursin("fma.", GX.poisson_ptx())`.
4. **Ported CPU tests.** Copy these testsets verbatim from `test_builtin.jl` and `test_golden.jl`, and prefix each name with `gpu `: A1, A2, A3, A4, A5, S1, S2, S3, G1/P4, P2/P3 (from `test_builtin.jl`) and N1 (with N3 and N4) (from `test_golden.jl`). Then apply these rules:
   - R1: replace every `build(` with `gbuild(`.
   - R2: insert `sync_host!(sim)` before every direct read of `.v`, `.refr`, `.i_syn`, `.g`, `.ring` or `.w` of a pop or projection (for example, right after each `stepsim!` in A1, A2, A5 and S3, and before the final reads in A3, S1, S2 and N1). Reads of `.spikes`, `.p_spike`, `.p_m`, `.d` and `.D` need no sync.
   - R3: for `add_conductance!`, call `sync_host!(sim)` before it and `upload_state!(sim)` after it.
   - R4: directly after each `gbuild`, add `@test backend_name(sim) == "gpu"`.
   - Every expected value stays exactly as in the CPU files: G1 record and hashes `0xFDBDAE50FEB8B92C` / `0xDCB37742B30C238D`; P2 count 20103 and `0x275FFC9E34FFEFF4`; N1 `0x92E00A1BD9C8055D` / `0x6ECAA09204E23947`, counts E 446, I 110, ext 832, E `v[1] = -53.56970626037274`; N3 1168; N4 974; A2 bits; A3 bits for all five dt; A4 table; A5; S1 bits `2.9405960199202656`; S2 `3.0 * (-80.0 - (-65.0))`; S3 recurrence.
5. **"gpu planner references"**: for `(net, steps, h0, h, kh, cnt)` in the three rows of the §0.2 table:
   - `sim = gbuild(net)`; `@test backend_name(sim) == "gpu"`; `@test state_hash(sim) == h0`
   - `rec = run_record!(sim, steps)`; `@test state_hash(sim) == h`; `@test spikes_hash(rec) == kh`; `@test counts_of(rec, length(sim.pops)) == cnt`
   - Also `csim = cbuild(net)`, run the same number of steps, and `@test state_hash(csim) == h` (the CPU agrees in this process).
6. **"gpu K1 snapshot replay (G2ns)"**:
   - `c = cbuild(G2ns())`: `run_record!(c, 1000)`, then `h1 = state_hash(c)`; `rc = run_record!(c, 1000)`, then `h2 = state_hash(c)`.
   - `g = gbuild(G2ns())`: `run_record!(g, 1000)`; `@test state_hash(g) == h1`; `s = take_snapshot(g)`; `ra = run_record!(g, 1000)`; `@test state_hash(g) == h2 && ra == rc`.
   - `restore!(g, s)`; `@test g.n == 1000 && state_hash(g) == h1`; `rb = run_record!(g, 1000)`; `@test state_hash(g) == h2 && rb == rc`.
   - `@test BNE.snapshot_bytes(g) == BNE.snapshot_bytes(c)` (both at step 2000, same params).
7. **"gpu seek and live params (N1)"**: define the following at top level (with the helpers, §9.2) and run it for both backends:
   ```julia
   function seek_run(mk)
       sim = mk(N1())
       marks = [0, 1, 999, 1000, 1001, 1233, 1234, 1235, 1700, 2000, 2001, 2500, 2501, 2999, 3000]
       rec = Dict{Int,UInt64}(0 => state_hash(sim))
       for _ in 1:3000
           sim.n == 1234 && set_param!(sim, "E", "i_e", 50.0)
           sim.n == 2000 && set_param!(sim, "I_E", "e_rev", -75.0)
           sim.n == 2500 && set_param!(sim, "E_E", "tau_syn", 2.0)
           stepsim!(sim); BNE.maybe_auto_snapshot!(sim)
           sim.n in marks && (rec[Int(sim.n)] = state_hash(sim))
       end
       return sim, rec
   end
   ```
   `gs, gr = seek_run(gbuild)`; `cs, cr = seek_run(cbuild)`; `@test gr == cr`. Then for `T in [3000, 1700, 1235, 1234, 1, 0, 2999, 1000, 2001, 2501, 3000]`: `seek!(gs, Int64(T))`, then `@test state_hash(gs) == cr[T]`. After `seek!(gs, 1234)`: `@test BNE.param(gs, "E", "i_e") == 0.0`, then `stepsim!(gs)`, then `@test state_hash(gs) == cr[1235]`. This covers the upload of changed `e_rev` and `p_syn`.
8. **"gpu non-finite and rollback (N1)"**: for `mk in (gbuild, cbuild)`:
   - `sim = mk(N1())`; run 100 steps; `sync_host!(sim)`; `fill!(sim.projs[sim.proj_by_id["ext_E"]].g, NaN)`; `upload_state!(sim)`.
   - `err = try stepsim!(sim); nothing catch e; e end`.
   - Record `(typeof(err), err.owner, err.step, sim.n)`. Expected for both backends: `(BNE.NonFiniteError, "E", 100, 101)`.
   - Then `rollback!(sim, Int64(100))`, run 100 more steps, and record `state_hash(sim)`. The GPU and CPU hashes are equal, and both equal the hash of a fresh `cbuild(N1())` run for 200 steps.
9. **"gpu server frames"**:
   - Two `BNE.Engine(IOBuffer())`, one per mode. Feed these lines through `BNE.handle_line!`, wrapping every `handle_line!` call in `withenv("BIONET_BACKEND" => mode)` with mode `"cpu"` or `"gpu"`. After each line, collect output via `split(String(take!(eng.io)), '\n'; keepempty = false)`. Lines: `{"Hello":{"protocol":1}}`, `spec_json(N1()...)`, `{"Probe":{"pop":"E","state":"v","neurons":[0,5,79]}}`, `{"Probe":{"pop":"I","state":"i_syn","neurons":[3]}}`, `{"Probe":{"pop":"E","state":"refr","neurons":[1,2]}}`, `{"Step":{"steps":300}}`, `{"Seek":{"step":120}}`, `{"Step":{"steps":10}}`, `{"SetParam":{"pop":"E","name":"i_e","value":120.0}}`, `{"Step":{"steps":200}}`.
   - Drop lines starting with `{"Stats"` or `{"Ready"`. The remaining arrays are equal.
   - The GPU output has exactly 511 lines starting with `{"Frame"` (300 + 1 Seek frame + 10 + 200).
   - `backend_name(eng_gpu.sim) == "gpu"` and `backend_name(eng_cpu.sim) == "cpu"`.
10. **"gpu allocation bound"**: `sim = gbuild(N1())`; run 3 warm-up steps with `stepsim!`; `a = Base.invokelatest(galloc, sim, 1000)`; `@test a <= 1000 * gpu_alloc_bound(sim)` (N1: 6 272 B/step); print `a / 1000` with `@info`.
11. **"cpu unchanged with gpu loaded"**: `sim = build(N1()...)` (default `:env` resolves to `auto`; 180 neurons is below the threshold); `@test backend_name(sim) == "cpu"`; run 5000 steps with `run_record!`; `@test state_hash(sim) == 0x92E00A1BD9C8055D`; `@test Base.invokelatest(galloc, sim, 1000) == 0`.
12. **"gpu release"**: `sim = gbuild(N1())`; `BNE.release_backend!(sim.backend)` returns `nothing` without throwing.

---

## §10 Benchmarks (`bench/bench_gpu.jl`)

### 10.1 Protocol
- Usage: `julia --project=. -t 8 bench/bench_gpu.jl [all] [GB1] [GB2] [GB2hi] [sweep]`. `all` means `GB1 GB2 GB2hi`; `sweep` must be named explicitly.
- Each case builds **once** with `backend = :gpu` and P = 8 (threaded by default for ≥ 4096 neurons), then:
  1. times the first step (`first_step_s`);
  2. runs 100 warm-up steps, then 3 timed repetitions of `T` steps (`time_ns`), and reports the median;
  3. measures `@allocated` over 50 steps;
  4. records `h_g = state_hash(sim)` (sync included);
  5. calls `release_backend!(sim.backend)`, sets `sim.backend = BNE.CpuBackend()` and `restore!(sim, sim.auto[1])` (the step-0 snapshot);
  6. repeats 1-4 on the CPU, giving `h_c`, with exactly the same number of steps;
  7. prints one line, with `hash_equal = (h_g == h_c)`, which gives bit-exactness evidence at scale.
- Sets `ENV["BIONET_MAX_BYTES"] = "200000000000"` unless already set.
- Skip rule: if the estimated host memory `24 × synapses + 200 × neurons` bytes exceeds `0.5 × Sys.total_memory()`, print `case=... skipped=host_ram`. If the build fell back to the CPU, print `skipped=gpu (<reason from stderr>)` and still measure the CPU.

### 10.2 Networks and cases (dt 0.1, seed 1)
- `lifnet(N) = (0.1, 1, [("n", N, "bionet.lif", ["i_e" => 1000.0])], [])`
- `ffnet(N, K, rate; proj = true)`: pops `src` (bionet.poisson N, `rate`) and `dst` (bionet.lif N), projection `p` src→dst bionet.exp_cond FixedInDegree(K), weight 0.1, delay 1.0.

| case | networks | T | derived metric |
|---|---|---|---|
| GB1 | `lifnet(N)`, N = 1e5, 1e6, 1e7 | 1000, 300, 100 | ns/neuron-step = ns_step / N |
| GB2base | `ffnet(N, 0, 0.01; proj=false)`, N = 1e5, 1e6 | 1000, 300 | baseline |
| GB2 | `ffnet(N, K, 0.01)`: (1e5,100), (1e5,1000), (1e6,100), (1e6,1000) | 1000, 500, 300, 100 | ns/syn-event = (ns_step − ns_step(GB2base same N)) / events_per_step |
| GB2hi | `ffnet(1e5, 100, 0.1)` and its base with rate 0.1 | 1000 | same metric; the CPU number must be close to B2 in `bench/results-2026-11-13-t8.txt` (0.3962 ms/step) |
| sweep | `N1(scale = s)`, s = 10, 30, 100, 300, 1000, 3000 (neurons 180·s) | 2000 for s ≤ 300, 500 for s ≥ 1000 | GPU vs CPU-8T crossover |

GB2base runs automatically before GB2 and GB2hi. `ffnet(1e6, 1000, 0.01)` has 10^9 synapses: about 24 GB of host memory, about 4.1 GB of P100 memory, and a single-threaded FixedInDegree build expected to take several minutes. That is fine on dn1.

### 10.3 Output (one line per case, key=value)
```
case=GB2 N=1000000 K=1000 rate=0.01 neurons=2000000 synapses=1000000000 build_s=.. first_step_s=.. gpu_ns_step=.. cpu_ns_step=.. speedup=.. gpu_realtime=.. cpu_realtime=.. events_per_step=.. gpu_alloc_per_step=.. cpu_alloc_per_step=.. hash_equal=true threads=8 device=P100-PCIE-16GB
derived case=GB2 N=1000000 K=1000 gpu_ns_per_syn_event=.. cpu_ns_per_syn_event=..
derived case=GB1 N=1000000 gpu_ns_per_neuron_step=.. cpu_ns_per_neuron_step=..
```
`speedup = cpu_ns_step / gpu_ns_step` and `realtime = 0.1 / (ns_step / 1e6)` (simulated ms per wall ms). Every `hash_equal` must be `true`; if one is false, that is a bug (§8 debug order), not noise.

### 10.4 Threshold rule (printed by the script after `sweep`)
Sort the sweep rows by neurons. Let `k` be the smallest index such that `gpu_ns_step < cpu_ns_step` for row `k` and every later row. Then print `suggested_gpu_min_neurons=<neurons of row k>`. If no such `k` exists, print `suggested_gpu_min_neurons=1000000000` (the GPU never wins, so auto never picks it).

In step 9, set `GPU_MIN_NEURONS_DEFAULT` in `src/backend.jl` to exactly that printed value (from the dn1 run), and record the sweep table in NEEDS. The threshold is compared against CPU with 8 threads, which is conservative: the host starts the engine single-threaded by default, and there the GPU wins even earlier. The coordinator's 4090 sweep (§14) may replace the value, because the 4090 machine is the user's.

### 10.5 Planner expectations (sanity only, not pass/fail)
- GB1 at 1e6: GPU about 0.1 ns/neuron-step (LIF kernel 93 µs) against CPU-8T about 0.5.
- Per-step floor of a small network: about 60-90 µs on the P100 host (launch-bound).
- GB2 1e6×1000: GPU a few ms per step, CPU-8T several times more.

If a GPU number is more than 3× worse than these expectations, profile once with `CUDA.@profile` (in `tools/dn1-gpu.sh julia`) and report the top kernels. Do not change the arithmetic.

---

## §11 Tools

### 11.1 `engine-julia/tools/dn1-gpu.sh` (exact content; `chmod +x`)
```bash
#!/usr/bin/env bash
# Usage: tools/dn1-gpu.sh instantiate | test [stems...] | gputest | fulltest | bench [cases...] | check
#                        | latency | latency-gpu | julia [args...] | smi
# Syncs engine-julia/ to dn1:~/code/BioNet-gpu/engine-julia (never the julia lane's directory).
set -euo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"
REMOTE="code/BioNet-gpu/engine-julia"
THREADS="${THREADS:-4}"
ssh dn1 "mkdir -p ~/$REMOTE"
rsync -a --delete --exclude 'Manifest.toml' --exclude 'bench/results-*' "$HERE/" "dn1:$REMOTE/"
mode="${1:-test}"; shift || true
ARGS="$*"
ssh dn1 'bash -s' <<EOF
set -euo pipefail
cd ~/$REMOTE
J=\$HOME/.juliaup/bin/julia
case "$mode" in
  instantiate)
    JULIA_PKG_OFFLINE=true \$J --project=. --startup-file=no -e 'using Pkg; Pkg.instantiate(); Pkg.precompile()'
    if [ -f gpu/Project.toml ]; then
      \$J --project=gpu --startup-file=no -e 'using Pkg; Pkg.instantiate(); Pkg.precompile()'
      \$J --project=. --startup-file=no -e 'push!(LOAD_PATH, joinpath(pwd(), "gpu")); using BioNetEngine; using CUDA; Base.get_extension(BioNetEngine, :BioNetEngineCUDAExt) === nothing && error("extension not loaded"); println("ext ok functional=", CUDA.functional())'
    fi ;;
  test)        BIONET_GPU_ENV=/nonexistent JULIA_PKG_OFFLINE=true \$J --project=. --startup-file=no -t $THREADS test/runtests.jl $ARGS ;;
  gputest)     JULIA_PKG_OFFLINE=true \$J --project=. --startup-file=no -t $THREADS test/runtests.jl gpu ;;
  fulltest)    JULIA_PKG_OFFLINE=true \$J --project=. --startup-file=no -t $THREADS test/runtests.jl ;;
  bench)       nice -n 19 \$J --project=. --startup-file=no -t 8 bench/bench_gpu.jl $ARGS ;;
  check)       \$J --project=. --startup-file=no tools/gpu_check.jl ;;
  latency)     BIONET_BACKEND=cpu \$J --project=. --startup-file=no tools/latency.jl ;;
  latency-gpu) BIONET_BACKEND=gpu \$J --project=. --startup-file=no tools/latency.jl || true ;;
  julia)       \$J --project=. --startup-file=no -t $THREADS $ARGS ;;
  smi)         nvidia-smi --query-gpu=name,memory.used,memory.total,utilization.gpu --format=csv; nvidia-smi --query-compute-apps=pid,used_memory --format=csv ;;
  *) echo "unknown mode $mode"; exit 2 ;;
esac
EOF
```
- `test` runs the CPU suite with the gpu environment hidden, which proves the CPU engine is unchanged. The `gpu` stem then runs only Part A and the skip.
- `fulltest` runs every stem with GPU support available.
- The bench output is captured locally: `engine-julia/tools/dn1-gpu.sh bench all sweep | tee engine-julia/bench/results-gpu-$(date +%F)-p100.txt`.

### 11.2 `engine-julia/tools/gpu_check.jl` (exact content)
```julia
# GPU self-check (docs/plans/gpu.md §11.2). Usage: julia --project=engine-julia engine-julia/tools/gpu_check.jl
include(joinpath(@__DIR__, "..", "test", "common.jl"))   # defines BNE, spec_of, run_record!, G1, N1
ok = BNE.load_gpu_support!(force = true)
println("gpu support: ", ok, "   engine_version: ", BNE.engine_version())
ok || exit(1)
const CU = Base.require(Main, :CUDA)
Base.invokelatest(CU.versioninfo)
const GX = Base.get_extension(BNE, :BioNetEngineCUDAExt)
fails = 0
check(name, cond) = (println(rpad(name, 36), cond ? "PASS" : "FAIL"); cond || (global fails += 1); nothing)
p = GX.lif_ptx()
check("lif kernel: no fma, only .rn f64 ops", !occursin("fma.", p) && !occursin(r"\b(add|sub|mul)\.f64\b", p))
a = randn(10_000) .* 1e3; b = randn(10_000)
m, s, d = GX.check_ops(a, b)
check("device mul/add/sub bit-exact", reinterpret(UInt64, m) == reinterpret(UInt64, a .* b) &&
    reinterpret(UInt64, s) == reinterpret(UInt64, a .+ b) && reinterpret(UInt64, d) == reinterpret(UInt64, a .- b))
gb(net) = Base.invokelatest(BNE.build_sim, spec_of(net...), default_registry(); P = 1, threaded = false, backend = :gpu)
sim = gb(G1())
check("G1 runs on gpu", BNE.backend_name(sim) == "gpu")
rec = run_record!(sim, 200)
check("G1 state_hash", BNE.state_hash(sim) == 0xDCB37742B30C238D)
check("G1 spikes_hash", BNE.spikes_hash(rec) == 0xFDBDAE50FEB8B92C)
sim = gb(N1())
rec = run_record!(sim, 5000)
check("N1 state_hash", BNE.state_hash(sim) == 0x92E00A1BD9C8055D)
check("N1 spikes_hash", BNE.spikes_hash(rec) == 0x6ECAA09204E23947)
t = @elapsed for _ in 1:2000; stepsim!(sim); end
println("N1 gpu step: ", round(t / 2000 * 1e6; digits = 1), " us")
exit(fails == 0 ? 0 : 1)
```

---

## §12 Ordered steps (make all edits of a step, then verify once)

1. **Working copy and baseline.**
   - Create `/mnt/c/code/BioNet-gpu` if missing (§0.1). Write `tools/dn1-gpu.sh` (§11.1) and `chmod +x` it.
   - Run `engine-julia/tools/dn1-gpu.sh instantiate`, then `engine-julia/tools/dn1-gpu.sh test`.
   - Verify: the full CPU suite passes. Write down the pass count; it is your baseline.
2. **Packaging and hooks (no kernels yet).**
   - §3.1-§3.10 complete.
   - `gpu/Project.toml`.
   - The extension module of §4 with `devmath.jl`, `kernels.jl` and `diag.jl` complete, and `device.jl`, `step.jl` and `sync.jl` complete as well (they are given in full). In this step, `test_gpu.jl` contains only Part A and the Part B skeleton with testsets 1-3 of §9.3.
   - Verify:
     - (a) `tools/dn1-gpu.sh instantiate` prints `ext ok functional=true`.
     - (b) `scp dn1:code/BioNet-gpu/engine-julia/Manifest.toml /mnt/c/code/BioNet-gpu/engine-julia/Manifest.toml`. The file must list exactly two `[[deps.*]]` entries, `BioNetEngine` (with a `weakdeps`/`extensions` sub-table naming CUDA) and `Sockets`. CUDA must appear in no other entry.
     - (c) `tools/dn1-gpu.sh test` gives the step-1 pass count plus the Part A tests, with 0 failures.
     - (d) `tools/dn1-gpu.sh gputest` passes Part A and testsets 1-3.
3. **Golden runs on the GPU.** Add testsets 4 and 5 of §9.3. Verify `tools/dn1-gpu.sh gputest`. On a mismatch, use the debug order in §8.8.
4. **State transfer, Seek, params, errors, server.** Add testsets 6-9 and 12. Verify `gputest`.
5. **Allocation.** Add testsets 10 and 11. Verify `gputest`. If the bound fails, find the allocating call with `@allocated` around single statements in a scratch script (`tools/dn1-gpu.sh julia -e '...'`). Typical causes: abstract field types (use `DVec`/`DMat`), dynamic access to `sim.pops[k]` without a type assertion, closures, `enumerate` over `Union` vectors in the step. Fix them; do not raise the bound.
6. **Tools.** Write `tools/gpu_check.jl`. Verify `tools/dn1-gpu.sh check` ends with all `PASS` and exits 0.
7. **Latency.**
   - `tools/dn1-gpu.sh latency` exits 0 (CPU mode: unchanged targets).
   - Run `tools/dn1-gpu.sh latency-gpu` and record its lines in the report. Expected: LISTENING unchanged, Ready about +5-6 s because CUDA loads before accept, Build(G2) unchanged because G2 is CPU-only.
   - Also measure the first GPU Build with kernel compilation: `tools/dn1-gpu.sh julia -e` running a script that, after `load_gpu_support!(force=true)`, times `build_sim` of `N1(scale = 300)` with `backend = :gpu`. It must be < 60 s; record the number.
8. **Benchmark script.** Write `bench/bench_gpu.jl` (§10). Verify `tools/dn1-gpu.sh bench GB1` runs and every `hash_equal=true`.
9. **Benchmarks and threshold.**
   - `tools/dn1-gpu.sh smi` (§0.1 rule).
   - Then `engine-julia/tools/dn1-gpu.sh bench all sweep | tee engine-julia/bench/results-gpu-$(date +%F)-p100.txt`.
   - Set `GPU_MIN_NEURONS_DEFAULT` to the printed `suggested_gpu_min_neurons`.
   - Verify: `tools/dn1-gpu.sh gputest` still passes (the auto tests use the env override, so they do not depend on the constant), and every `hash_equal=true` in the results file.
10. **NEEDS and final.** Append §17.3 to `docs/NEEDS.md`, filling in the measured numbers. Run the final verification and the hygiene greps (§13).

---

## §13 Verify commands (dn1)

Final verification, run from `/mnt/c/code/BioNet-gpu`:
```bash
engine-julia/tools/dn1-gpu.sh instantiate                  # prints "ext ok functional=true"
THREADS=4 engine-julia/tools/dn1-gpu.sh test               # CPU suite, gpu env hidden: all pass
THREADS=1 engine-julia/tools/dn1-gpu.sh test threads alloc golden
THREADS=4 engine-julia/tools/dn1-gpu.sh fulltest           # every stem incl. gpu Part B: all pass
engine-julia/tools/dn1-gpu.sh check                        # all PASS, exit 0
engine-julia/tools/dn1-gpu.sh latency                      # exit 0
```
Hygiene greps (each must print nothing):
```bash
cd /mnt/c/code/BioNet-gpu/engine-julia
grep -rnE '@simd|@fastmath|muladd|fma\(|\beval\(|Meta\.parse|include_string' src/ ext/ | grep -v 'src/loader.jl:.*include_string'
grep -rnE '\bexp\(|\blog\(|bn_exp' ext/
grep -n 'CUDA' Project.toml | grep -vE '^\s*[0-9]+:(CUDA = "052768ef|BioNetEngineCUDAExt = "CUDA"|CUDA = "6.5")'
grep -c '^\[\[deps\.' Manifest.toml | grep -vx 2
```
Summarise failures; never paste full logs.

---

## §14 Windows verification for the coordinator (RTX 4090, driver 610.62, Julia 1.13.3)

Run after the lane is merged into `C:\code\BioNet` (the same tree as `/mnt/c/code/BioNet`). Use PowerShell from the engine directory. No command needs embedded double quotes.
```powershell
Set-Location C:\code\BioNet\engine-julia
julia --version                                                    # julia version 1.13.3
nvidia-smi --query-gpu=name,driver_version,memory.total --format=csv
julia --project=gpu -e 'using Pkg; Pkg.instantiate(); Pkg.precompile()'
julia --project=. -e 'using Pkg; Pkg.instantiate()'
julia --project=. tools/gpu_check.jl                               # all PASS, exit code 0 ($LASTEXITCODE)
julia --project=. -t 4 test/runtests.jl gpu                         # 0 failures, 0 errors
julia --project=. -t 8 bench/bench_gpu.jl all sweep | Tee-Object -FilePath "bench/results-gpu-$(Get-Date -Format yyyy-MM-dd)-rtx4090.txt"
```
The first `instantiate` downloads about 3.5 GB of artifacts. The first `gpu_check.jl` precompiles `BioNetEngineCUDAExt`, which takes about a minute. Expected `engine_version` suffix: `+gpu-RTX4090`.

Pass criteria:
- `gpu_check.jl` exits 0;
- the `gpu` stem has no failures;
- every bench line has `hash_equal=true`, which shows cross-device bit-exactness, since the hashes equal the P100 and CPU goldens.

Optional end-to-end check through the app:
- `$env:BIONET_BACKEND='gpu'`, then start the app or `bionet-cli` as usual and build a network of ≥ 100 000 neurons. The engine stderr log shows `backend: gpu RTX4090 (gpu, ...)`.
- `Remove-Item Env:BIONET_BACKEND` restores auto.

If the 4090 sweep prints a different `suggested_gpu_min_neurons` than the dn1 value, set `GPU_MIN_NEURONS_DEFAULT` in `engine-julia/src/backend.jl` to the 4090 value and record it in NEEDS.

Do not run the full CPU suite on Windows: its codegen fixtures use bash scripts, which is unrelated to this lane.

---

## §15 Definition of done
- [ ] Every file of §2 exists; the modifications are limited to the listed files; `test_content.jl` is untouched.
- [ ] The engine `Manifest.toml` contains only `BioNetEngine` and `Sockets` entries; `gpu/Manifest.toml` is not in the working copy.
- [ ] `test` (CPU suite, gpu env hidden) passes with `-t 4`; `threads alloc golden` pass with `-t 1`. Every CPU golden value is unchanged, and serial CPU allocation is still 0.
- [ ] `fulltest` passes on dn1, including every §9.3 testset (bit-exact G1, P2, N1, N3, N4, A1-A5, S1-S3, G2ns, MIX, DENSE, K1, seek/params, non-finite, Frames).
- [ ] `check` exits 0; `latency` exits 0; the latency-gpu numbers and the first GPU Build time (< 60 s) are recorded.
- [ ] The benchmark results file exists; every `hash_equal=true`; `GPU_MIN_NEURONS_DEFAULT` equals the printed suggestion.
- [ ] Hygiene greps are empty.
- [ ] `docs/NEEDS.md` has the `## gpu` section with measured numbers.
- [ ] Final report: test counts (CPU and GPU), the benchmark table (GB1, GB2 ns/syn-event, sweep with speedups), latency numbers, the allocation per GPU step, and any deviations.

---

## §16 Pitfalls
1. **FMA by default.** CUDA.jl always compiles with FMA contraction. Any raw `a*b + c` on `Float64` inside a kernel breaks bit-exactness. Use `dmul`/`dadd`/`dsub` for every float operation in kernels; the PTX test catches regressions.
2. **Abstract field types.** `CuVector{Float64}` is a UnionAll (it has a memory-type parameter). Struct fields must use `DVec`/`DMat`, or every launch dispatches dynamically and allocates.
3. **World age.** The extension's methods exist only after `load_gpu_support!` returns. In tests, the load is its own top-level statement and every later call is in later top-level expressions or goes through `Base.invokelatest`. The server already enters handlers through `invokelatest`.
4. **Ballot.** `vote_ballot_sync(0xffffffff, …)` needs all 32 lanes. Never `return` early in `lif_kernel!`/`poisson_kernel!` before `write_ballot!`. Block size is a multiple of 32 (256).
5. **Index bases.** Bitmap words are 0-based (`woff` is a 0-based offset; `out` is indexed `woff + w + 1`); flags are 1-based indices; neurons, targets and `row_ptr` are 1-based; ring slots are 0-based; BNSS counters and RNG use `j - 1`.
6. **Stale host state.** After a GPU step, host `v`/`refr`/`i_syn`/`g`/`ring` are stale until `sync_host!`. A host write to state needs `upload_state!` before the next step. Engine code paths are already covered (§3.7); tests must follow R2/R3.
7. **Zero-length device buffers.** Use `dev1`, which pads to 1 element. A LIF pop with no incoming projections has `nin = 0`, a 1-column `G` and a 1-element `ring`; the kernel never reads them because the `r` loop is empty.
8. **Sticky CUDA errors.** A kernel fault (out-of-bounds) kills the CUDA context. Later calls fail and the engine needs a restart. Such faults are bugs. Run the tests with bounds checks once by temporarily removing `@inbounds` in a scratch copy if you suspect one; never ship without `@inbounds`.
9. **Shared GPU.** dn1 has one P100. Check `smi` before benchmarks; never run two GPU benchmarks at once.
10. **rsync.** It must exclude every `Manifest.toml` (the engine's and `gpu/`'s), or `--delete` wipes the dn1 environments.
11. **Precompile the extension after every change to `ext/`.** The first load recompiles it (tens of seconds). A host-launched engine would then answer Hello late, possibly beyond the host's 30 s handshake timeout. `tools/dn1-gpu.sh instantiate` and the Windows `gpu_check.jl` run do this.
12. **CUDA runtime vs. Pascal.** CUDA.jl chooses the runtime from the driver. If dn1's driver is ever upgraded to a CUDA 13 driver and CUDA.jl then selects a CUDA 13 runtime, sm_60 may be unsupported (compile error "unsupported architecture" or `functional() == false`). The fix is `CUDA.set_runtime_version!(v"12.9")` run once in the gpu environment, which writes `gpu/LocalPreferences.toml`. Do it only if that error appears, and record it.
13. **`latency.jl` with the gpu environment installed.** Ready includes the CUDA load. Use `latency` (CPU mode) for pass/fail and `latency-gpu` for information.
14. **10^9-synapse case.** The build takes minutes and about 24 GB of host RAM per sim; the bench builds it only once. Do not raise `BIONET_MAX_BYTES` outside the bench.
15. **Splatting into `@cuda`** (`kernel!(args...)`) works with CUDA.jl 6.5 (verified by the planner). `launch=false` must be a literal.
16. **Do not "optimise" the count table into `c * w0`.** That is not bit-exact (verified).

---

## §17 Uncertainties and NEEDS

### 17.1 Uncertainties (flag; do not resolve unilaterally)
- **Per-synapse weights.** D5 relies on uniform weights within an `exp_cond` projection. If the protocol ever adds per-synapse weights or a weight SetParam, the GPU path must switch to pull-based delivery for those projections: CSC sorted by pre, each post thread summing `w[s]` of spiking pres in column order. That is also the route to GPU STDP (D8).
- **Allocation.** A GPU step allocates 80-300 B per launch (CUDA.jl internals). Zero would need a raw `cuLaunchKernel` path or CUDA graphs. CUDA graphs would also cut the launch-bound floor (about 60-90 µs on the dn1 host) and are the main optimisation left.
- **Threshold.** It is a neuron-count heuristic measured on N1-shaped networks (about 29 synapses per neuron) against CPU-8T. Dense networks favour the GPU earlier.
- **4090 / Windows.** This was not run by the planner. The expected differences are the CUDA 13 runtime, sm_89, higher launch overhead under WDDM (about 5-10 µs), and the WDDM 2 s kernel watchdog. The largest kernel in the bench is far below 2 s.
- **Frame bitmap copy.** It is O(N/8) bytes per step: 1.25 MB at 10^7 neurons, about 100 µs pinned. A compact device spike list would be cheaper for huge, quiet networks; not planned.
- **Ready latency.** It grows by the CUDA load time (5.5 s on dn1) on machines with the gpu environment installed, whatever the network size. `BIONET_BACKEND=cpu` disables the load.

### 17.2 Deviations
Record any deviation here (D10's bounded allocation is the one planned deviation from the original "zero allocation" goal).

### 17.3 Text to append to `docs/NEEDS.md` (heading `## gpu`; fill in the bracketed numbers)
1. **To host / app:** GPU support is opt-in per machine with `julia --project=engine-julia/gpu -e 'using Pkg; Pkg.instantiate(); Pkg.precompile()'` (about 3.5 GB of CUDA artifacts), followed by one engine start to precompile the extension. The environment variables are:
   - `BIONET_BACKEND=cpu|gpu|auto` (default `auto`);
   - `BIONET_GPU_MIN_NEURONS` (auto threshold, default [value] from the benchmark sweep);
   - `BIONET_GPU_ENV` (path of the gpu environment, default `engine-julia/gpu`).

   With the gpu environment installed, Ready arrives about [5.5] s after connect (CUDA loads after LISTENING), and the first GPU Build compiles kernels in about [x] s, within the 60 s Build timeout. `engine_version` gains `+gpu-<device>` (for example `+gpu-RTX4090`) when a functional GPU is available. The backend used per Build is logged on stderr (`backend: gpu …` / `backend: cpu (reason)`). The protocol is unchanged.
2. **To refengine / app:** GPU results are bit-identical to the CPU engine and `bionet-ref`: same `state_hash`, `spikes_hash` and Frames, verified on the P100 [and RTX 4090] for G1, P2, N1, N3, N4, A1-A5, S1-S3, K1 and the 10^9-synapse benchmark. Only networks made of `bionet.lif`, `bionet.poisson` and `bionet.exp_cond` run on the GPU. `bionet.exp_cond_stdp` and generated components force the CPU for the whole network.
3. **Deviation:** a GPU step allocates at most `384 × (pops + 2 × projs) + 512` bytes of host memory (CUDA.jl launch internals; measured [x] B/step on N1). The CPU path is still allocation-free.
4. **Benchmarks (dn1 P100 vs CPU 8 threads):** [GB1, GB2 and sweep table]. [4090 table, if the coordinator ran §14.]
