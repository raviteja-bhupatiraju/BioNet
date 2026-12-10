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
