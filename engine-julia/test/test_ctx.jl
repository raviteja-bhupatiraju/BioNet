# Engine side of the HAS_CTX_ARGS loader delta (L-whitelist §5-§6): context methods receive (i0, npop, nstep).

# A current synapse whose ctx on_pre! adds the global post index + 1 and whose ctx step! records nstep in state 2.
const CTX_SYN = replace(CURR_SYN, "fedcba9876543210" => "fedcba987654321c", "BN_test_syn_exp_curr" => "BN_test_syn_ctx",
    "\"test.syn.exp_curr\"" => "\"test.syn.ctx\"", "const NSTATE = 1" => "const NSTATE = 2",
    "STATE_NAMES = (\"i_syn\",)" => "STATE_NAMES = (\"i_syn\", \"nstep\")",
    "const HAS_ON_INPUT_SPIKE = false" => "const HAS_ON_INPUT_SPIKE = false\nconst HAS_CTX_ARGS = true",
    "end # module" => raw"""
function init!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, i0::Int, npop::Int)
    @inbounds for i in 1:size(S, 1)
        S[i, 1] = 0.0; S[i, 2] = -1.0; R[i] = Int32(0)
    end
    return nothing
end
function step!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, SPK::Matrix{Int32}, nspk::Vector{Int}, t::Float64, dt::Float64, i0::Int, npop::Int, nstep::Int)
    (0 <= i0 && i0 + size(S, 1) <= npop) || _dimerr()
    @inbounds for i in 1:size(S, 1)
        S[i, 2] = Float64(nstep)
    end
    return nothing
end
function on_pre!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, i::Int, t::Float64, dt::Float64, i0::Int, npop::Int, nstep::Int)
    (0 <= i0 && i0 + size(S, 1) <= npop) || _dimerr()
    @inbounds S[i, 1] += Float64(i0 + i)
    return nothing
end
end # module""")
FIXTURES["ctxsyn"] = ("test.syn.ctx", :Synapse, CTX_SYN, "BN_test_syn_ctx_fedcba987654321c", "fedcba987654321c")

cable_alloc_ctx(sim, n) = @allocated (for _ in 1:n; BNE.sim_step!(sim); end)

@testset "ctx synapse: i0, npop, nstep per chunk" begin
    reg = cached_gen_registry("lif", "ctxsyn")
    @test reg["test.syn.ctx"].base.ctx_args && !reg["test.lif"].base.ctx_args
    ref = nothing
    for (P, thr) in [(1, false), (3, false), (7, true)]
        sim = Base.invokelatest(build_sim, spec_of(0.1, 1, [("pre", 1, "bionet.lif", ["i_e" => 1000.0]), ("post", 10, "test.lif", [])],
            [("s", "pre", "post", "test.syn.ctx", :all, 1.0, 1.0, [])]), reg; P = P, threaded = thr)
        rec = run_record!(sim, 300)
        G = vcat(sim.projs[1].G...)
        k = count(r -> r[2] == 0 && r[1] <= 298, rec)        # pre spikes delivered (delay 1 step)
        @test k >= 2
        @test G[:, 1] == k .* (1:10) && all(==(299.0), G[:, 2])
        cur = (state_hash(sim), rec)
        ref === nothing && (ref = cur)
        @test cur == ref
        if !thr
            for _ in 1:3; stepsim!(sim); end
            @test Base.invokelatest(cable_alloc_ctx, sim, 100) == 0
        end
    end
end
