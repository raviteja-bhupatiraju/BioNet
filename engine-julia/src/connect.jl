# BNSS-1 3.6 connectivity -> CSR (+ CSC for STDP) (plan section 7.3 / 7.4).

const MAX_SYNAPSES = 2^32 - 2

@noinline _cfail(msg::String) = throw(BuildError("build_failed", msg))

@inline function _fp_hit(key::UInt64, i::Int, j::Int, n_post::Int, p::Float64, same::Bool)
    (same && i == j) && return false
    return u53(sm64_at(key, UInt64(i) * UInt64(n_post) + UInt64(j))) < p
end

# Returns (row_ptr::Vector{Int64} 1-based, targets::Vector{Int32} 1-based post indices).
function build_connectivity(conn::ConnSpec, key::UInt64, n_pre::Int, n_post::Int, same::Bool, pid::String)
    kind = conn.kind
    if kind === :all_to_all
        per = n_post - (same ? 1 : 0)
        total = n_pre * per
        total > MAX_SYNAPSES && _cfail("proj $pid: too many synapses")
        row_ptr = Vector{Int64}(undef, n_pre + 1)
        targets = Vector{Int32}(undef, total)
        row_ptr[1] = 1
        pos = 1
        for i in 0:(n_pre - 1)
            for j in 0:(n_post - 1)
                (same && i == j) && continue
                targets[pos] = Int32(j + 1)
                pos += 1
            end
            row_ptr[i + 2] = pos
        end
        return row_ptr, targets
    elseif kind === :one_to_one
        n_pre == n_post || _cfail("proj $pid: one_to_one needs equal sizes ($n_pre vs $n_post)")
        row_ptr = Vector{Int64}(collect(1:(n_pre + 1)))
        targets = Vector{Int32}(collect(1:n_pre))
        return row_ptr, targets
    elseif kind === :fixed_prob
        p = conn.p
        (isfinite(p) && 0.0 <= p <= 1.0) || _cfail("proj $pid: invalid probability $p")
        cnt = zeros(Int, n_pre)
        _fp_count!(cnt, key, n_pre, n_post, p, same)
        total = 0
        for i in 1:n_pre
            total += cnt[i]
        end
        total > MAX_SYNAPSES && _cfail("proj $pid: too many synapses")
        row_ptr = Vector{Int64}(undef, n_pre + 1)
        row_ptr[1] = 1
        for i in 1:n_pre
            row_ptr[i + 1] = row_ptr[i] + cnt[i]
        end
        targets = Vector{Int32}(undef, total)
        _fp_fill!(targets, row_ptr, key, n_pre, n_post, p, same)
        return row_ptr, targets
    elseif kind === :fixed_indegree
        K = conn.k
        available = n_pre - (same ? 1 : 0)
        K <= available || _cfail("proj $pid: in-degree $K exceeds available $available")
        total = n_post * K
        total > MAX_SYNAPSES && _cfail("proj $pid: too many synapses")
        pre_of = Vector{Int32}(undef, total)
        post_of = Vector{Int32}(undef, total)
        stamp = zeros(Int64, n_pre)
        pos = 0
        for j in 0:(n_post - 1)
            a = UInt64(0)
            count = 0
            while count < K
                x = sm64_at(key, (UInt64(j) << 32) | a)
                a += one(UInt64)
                c = Int(uniform_index(x, UInt32(n_pre)))
                if (same && c == j) || stamp[c + 1] == j + 1
                    continue
                end
                stamp[c + 1] = j + 1
                pos += 1
                pre_of[pos] = Int32(c + 1)
                post_of[pos] = Int32(j + 1)
                count += 1
            end
        end
        cnt = zeros(Int, n_pre)
        for s in 1:total
            cnt[pre_of[s]] += 1
        end
        row_ptr = Vector{Int64}(undef, n_pre + 1)
        row_ptr[1] = 1
        for i in 1:n_pre
            row_ptr[i + 1] = row_ptr[i] + cnt[i]
        end
        fillpos = Vector{Int64}(undef, n_pre)
        for i in 1:n_pre
            fillpos[i] = row_ptr[i]
        end
        targets = Vector{Int32}(undef, total)
        for s in 1:total
            i = pre_of[s]
            targets[fillpos[i]] = post_of[s]
            fillpos[i] += 1
        end
        return row_ptr, targets
    end
    _cfail("proj $pid: unknown connectivity")
end

function _fp_count!(cnt::Vector{Int}, key::UInt64, n_pre::Int, n_post::Int, p::Float64, same::Bool)
    Threads.@threads :static for i in 1:n_pre
        c = 0
        i0 = i - 1
        for j in 0:(n_post - 1)
            _fp_hit(key, i0, j, n_post, p, same) && (c += 1)
        end
        cnt[i] = c
    end
    return nothing
end

function _fp_fill!(targets::Vector{Int32}, row_ptr::Vector{Int64}, key::UInt64, n_pre::Int, n_post::Int,
                   p::Float64, same::Bool)
    Threads.@threads :static for i in 1:n_pre
        pos = row_ptr[i]
        i0 = i - 1
        for j in 0:(n_post - 1)
            if _fp_hit(key, i0, j, n_post, p, same)
                targets[pos] = Int32(j + 1)
                pos += 1
            end
        end
    end
    return nothing
end

# CSC for STDP: sources[s] = pre (1-based), col_ptr (n_post+1), col_syn (synapse ids ascending per column).
function build_csc(row_ptr::Vector{Int64}, targets::Vector{Int32}, n_pre::Int, n_post::Int)
    S = length(targets)
    sources = Vector{Int32}(undef, S)
    for i in 1:n_pre
        for s in row_ptr[i]:(row_ptr[i + 1] - 1)
            sources[s] = Int32(i)
        end
    end
    col_ptr = zeros(Int64, n_post + 1)
    for s in 1:S
        col_ptr[targets[s] + 1] += 1
    end
    col_ptr[1] = 1
    for j in 1:n_post
        col_ptr[j + 1] += col_ptr[j]
    end
    fillpos = Vector{Int64}(undef, n_post)
    for j in 1:n_post
        fillpos[j] = col_ptr[j]
    end
    col_syn = Vector{Int64}(undef, S)
    for s in 1:S
        j = targets[s]
        col_syn[fillpos[j]] = s
        fillpos[j] += 1
    end
    return sources, col_ptr, col_syn
end

# part_ptr: (P+1) x n_pre; chunk k owns synapses part_ptr[k,i] : part_ptr[k+1,i]-1 of row i.
function build_part_ptr(row_ptr::Vector{Int64}, targets::Vector{Int32}, n_pre::Int, post_lo::Vector{Int}, P::Int)
    pp = Matrix{Int64}(undef, P + 1, n_pre)
    for i in 1:n_pre
        ra = row_ptr[i]
        rb = row_ptr[i + 1] - 1
        v = view(targets, ra:rb)
        for k in 1:P
            pp[k, i] = searchsortedfirst(v, post_lo[k]) + ra - 1
        end
        pp[P + 1, i] = row_ptr[i + 1]
    end
    return pp
end
