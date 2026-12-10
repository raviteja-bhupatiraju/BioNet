# CUDA kernels for the builtin components (docs/plans/gpu.md §5). Neuron index j is 1-based; bitmap word w is
# 0-based (bit b of word w = neuron 32w + b + 1). All Float64 + - * use dadd/dsub/dmul.

@inline thread_index() = (blockIdx().x - 1i32) * blockDim().x + threadIdx().x

# Finite iff the exponent field is not all ones. Bit test instead of isfinite(x), whose x - x would emit a
# plain sub.f64 and trip the PTX audit (the result is exact either way).
@inline isfinite_bits(x::Float64) = (reinterpret(UInt64, x) & 0x7ff0000000000000) != 0x7ff0000000000000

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
                isfinite_bits(vn) || (out[flag] = 0x00000001)              # same position as the CPU check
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
