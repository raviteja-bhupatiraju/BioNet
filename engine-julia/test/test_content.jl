# Content check (docs/plans/content.md section 6): runs every example bundle written by
# `bionet-content-bundles` through the engine and checks the expected spike-count bands, exact
# counts (builtin-only examples, bit-exact with bionet-ref), relations and STDP weight bands.
# Not part of ALL_STEMS; run explicitly with both variables set:
#   BIONET_CONTENT_BUNDLES=<dir> BIONET_CODEGEN_JULIA=<binary> julia --project=. test/runtests.jl content
using BioNetEngine: parse_json

const CONTENT_DIR = get(ENV, "BIONET_CONTENT_BUNDLES", "")
isdir(CONTENT_DIR) || error("test_content: set BIONET_CONTENT_BUNDLES to the directory written by bionet-content-bundles")
let cg = get(ENV, "BIONET_CODEGEN_JULIA", "")
    (!isempty(cg) && isfile(cg)) || error("test_content: set BIONET_CODEGEN_JULIA to the bionet-codegen-julia binary")
end

# Loads and builds one bundle, runs it, returns (errors, counts by pop id, mean weight by builtin proj id).
function content_run(b)
    eng = new_engine()
    hello!(eng)
    errs = String[]
    for line in b["commands"]
        for ev in feed(eng, String(line))
            haskey(ev, "Error") && push!(errs, string(ev["Error"]["code"], ": ", ev["Error"]["message"]))
        end
    end
    counts = Dict{String,Int}()
    means = Dict{String,Float64}()
    (isempty(errs) && eng.sim !== nothing) || return (errs, counts, means)
    sim = eng.sim
    for p in sim.pops
        counts[p.id] = 0
    end
    for _ in 1:Int(b["steps"])
        stepsim!(sim)
        for p in sim.pops
            counts[p.id] += p.spikes.n
        end
    end
    for q in sim.projs
        if q isa BNE.BuiltinProj && !isempty(q.w)
            means[q.id] = sum(q.w) / length(q.w)
        end
    end
    return (errs, counts, means)
end

content_files = sort(filter(f -> endswith(f, ".bundle.json"), readdir(CONTENT_DIR)))
@test length(content_files) >= 15
for f in content_files
    b = parse_json(read(joinpath(CONTENT_DIR, f), String))
    slug = b["slug"]
    @testset "$slug" begin
        errs, counts, means = content_run(b)
        isempty(errs) || println("content $slug: ", join(errs, "; "))
        @test isempty(errs)
        if isempty(errs)
            ex = b["expected"]
            for pb in ex["pops"]
                c = get(counts, pb["pop"], -1)
                ok = pb["count_min"] <= c <= pb["count_max"]
                ok || println("content $slug: pop ", pb["pop"], " count ", c, " outside [", pb["count_min"], ", ", pb["count_max"], "]")
                @test ok
                if haskey(pb, "exact")
                    c == pb["exact"] || println("content $slug: pop ", pb["pop"], " count ", c, " != exact ", pb["exact"])
                    @test c == pb["exact"]
                end
            end
            for r in get(ex, "relations", Any[])
                m = get(counts, r["more"], 0)
                l = get(counts, r["less"], 0)
                ok = m >= r["factor"] * l
                ok || println("content $slug: relation ", r["more"], " (", m, ") < ", r["factor"], " * ", r["less"], " (", l, ")")
                @test ok
            end
            for w in get(ex, "weights", Any[])
                m = get(means, w["proj"], NaN)
                ok = w["mean_min"] <= m <= w["mean_max"]
                ok || println("content $slug: proj ", w["proj"], " mean weight ", m, " outside [", w["mean_min"], ", ", w["mean_max"], "]")
                @test ok
            end
        end
    end
end
