using BioNetEngine: build_connectivity, ConnSpec, build_csc, build_part_ptr, stream_key

function g2proj(sim, id)
    return sim.projs[sim.proj_by_id[id]]
end

@testset "G2 connectivity" begin
    sim = build(G2()...)
    q = g2proj(sim, "in_exc")
    @test length(q.targets) == 61 && q.d == 15
    @test q.row_ptr .- 1 == [0,3,5,9,11,16,18,20,20,21,26,29,35,38,42,43,47,50,55,58,61]
    @test q.targets .- 1 == [0,1,9,1,8,3,4,5,8,3,8,0,1,2,5,6,5,7,6,8,4,0,1,3,6,9,1,4,8,0,2,5,6,7,9,0,4,6,1,2,3,5,6,2,4,7,9,1,2,4,3,4,5,7,9,2,7,9,4,6,9]
    q = g2proj(sim, "exc_exc")
    @test length(q.targets) == 24 && q.d == 20
    @test q.row_ptr .- 1 == [0,2,3,4,5,8,10,14,16,21,24]
    @test q.targets .- 1 == [2,9,4,1,2,3,5,6,0,2,1,3,4,7,0,5,0,2,3,5,7,3,5,6]
    for i in 1:10, s in q.row_ptr[i]:(q.row_ptr[i + 1] - 1)
        @test q.targets[s] != i
    end
    q = g2proj(sim, "exc_inh")
    @test length(q.targets) == 50 && q.d == 10
    for i in 1:10
        @test q.targets[q.row_ptr[i]:(q.row_ptr[i + 1] - 1)] == Int32[1, 2, 3, 4, 5]
    end
    q = g2proj(sim, "inh_exc")
    @test length(q.targets) == 30 && q.d == 8
    @test q.row_ptr .- 1 == [0,6,13,21,25,30]
    @test q.targets .- 1 == [0,1,2,5,6,8,1,2,3,5,6,7,9,0,3,4,5,6,7,8,9,0,2,4,8,1,3,4,7,9]
    indeg = zeros(Int, 10)
    for t in q.targets
        indeg[t] += 1
    end
    @test all(==(3), indeg)
end

@testset "small cases" begin
    key = stream_key(UInt64(1), "proj:x")
    rp, t = build_connectivity(ConnSpec(:all_to_all, 0.0, 0), key, 4, 4, true, "x")
    @test length(t) == 12
    for i in 1:4, s in rp[i]:(rp[i + 1] - 1)
        @test t[s] != i
    end
    rp, t = build_connectivity(ConnSpec(:one_to_one, 0.0, 0), key, 3, 3, true, "x")
    @test t .- 1 == [0, 1, 2]
    rp, t = build_connectivity(ConnSpec(:fixed_prob, 0.0, 0), key, 3, 4, false, "x")
    @test length(t) == 0
    rp, t = build_connectivity(ConnSpec(:fixed_prob, 1.0, 0), key, 3, 4, false, "x")
    @test length(t) == 12
end

@testset "csc and part_ptr" begin
    sim = build(G2()...; P = 3)
    q = g2proj(sim, "in_exc")
    @test q.stdp
    for s in eachindex(q.targets)
        j = q.targets[s]
        col = q.col_syn[q.col_ptr[j]:(q.col_ptr[j + 1] - 1)]
        @test s in col
        @test issorted(col)
        i = searchsortedlast(q.row_ptr, s)
        @test q.sources[s] == i
    end
    for q in sim.projs, i in 1:q.n_pre
        cover = 0
        for k in 1:3
            a, b = q.part_ptr[k, i], q.part_ptr[k + 1, i] - 1
            for s in a:b
                @test q.post_lo[k] <= q.targets[s] <= q.post_hi[k]
            end
            cover += max(0, b - a + 1)
        end
        @test cover == q.row_ptr[i + 1] - q.row_ptr[i]
    end
end

@testset "connectivity errors" begin
    @test build_code(0.1, 1, [("a", 5, "bionet.lif", []), ("b", 4, "bionet.lif", [])],
        [("p", "a", "b", "bionet.exp_cond", :one, 1.0, 1.0, [])]) == "build_failed"
    @test build_code(0.1, 1, [("a", 5, "bionet.lif", [])],
        [("p", "a", "a", "bionet.exp_cond", (:prob, 1.5), 1.0, 1.0, [])]) == "build_failed"
    @test build_code(0.1, 1, [("a", 5, "bionet.lif", [])],
        [("p", "a", "a", "bionet.exp_cond", (:indeg, 5), 1.0, 1.0, [])]) == "build_failed"
end
