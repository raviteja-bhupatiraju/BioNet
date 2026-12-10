# Hand-rolled JSON (stdlib only). See plan section 5.1.

struct JSONError <: Exception
    msg::String
    pos::Int
end
Base.showerror(io::IO, e::JSONError) = print(io, "JSON error at byte ", e.pos, ": ", e.msg)

@noinline _jerr(msg::String, pos::Int) = throw(JSONError(msg, pos))

@inline function _skipws(b::AbstractVector{UInt8}, i::Int)
    n = length(b)
    while i <= n
        c = b[i]
        (c == 0x20 || c == 0x09 || c == 0x0a || c == 0x0d) || break
        i += 1
    end
    return i
end

function parse_json(s::AbstractString)::Any
    b = codeunits(s)
    n = length(b)
    i = _skipws(b, 1)
    v, i = _pvalue(b, i, 0)
    i = _skipws(b, i)
    i > n || _jerr("unexpected trailing characters", i)
    return v
end

function _pvalue(b::AbstractVector{UInt8}, i::Int, depth::Int)
    i <= length(b) || _jerr("unexpected end of input", i)
    c = b[i]
    if c == UInt8('{')
        depth >= 256 && _jerr("nesting too deep", i)
        return _pobject(b, i + 1, depth + 1)
    elseif c == UInt8('[')
        depth >= 256 && _jerr("nesting too deep", i)
        return _parray(b, i + 1, depth + 1)
    elseif c == UInt8('"')
        return _pstring(b, i + 1)
    elseif c == UInt8('t')
        return _plit(b, i, "true", true)
    elseif c == UInt8('f')
        return _plit(b, i, "false", false)
    elseif c == UInt8('n')
        return _plit(b, i, "null", nothing)
    elseif c == UInt8('-') || (UInt8('0') <= c <= UInt8('9'))
        return _pnumber(b, i)
    end
    _jerr("unexpected character", i)
end

function _plit(b::AbstractVector{UInt8}, i::Int, word::String, val)
    w = codeunits(word)
    i + length(w) - 1 <= length(b) || _jerr("invalid literal", i)
    for k in 1:length(w)
        b[i + k - 1] == w[k] || _jerr("invalid literal", i)
    end
    return val, i + length(w)
end

@inline _isdig(c::UInt8) = UInt8('0') <= c <= UInt8('9')

function _pnumber(b::AbstractVector{UInt8}, i::Int)
    n = length(b)
    j = i
    isfloat = false
    if b[j] == UInt8('-')
        j += 1
    end
    j <= n || _jerr("invalid number", i)
    if b[j] == UInt8('0')
        j += 1
    elseif UInt8('1') <= b[j] <= UInt8('9')
        while j <= n && _isdig(b[j])
            j += 1
        end
    else
        _jerr("invalid number", i)
    end
    if j <= n && b[j] == UInt8('.')
        isfloat = true
        j += 1
        (j <= n && _isdig(b[j])) || _jerr("invalid number", i)
        while j <= n && _isdig(b[j])
            j += 1
        end
    end
    if j <= n && (b[j] == UInt8('e') || b[j] == UInt8('E'))
        isfloat = true
        j += 1
        if j <= n && (b[j] == UInt8('+') || b[j] == UInt8('-'))
            j += 1
        end
        (j <= n && _isdig(b[j])) || _jerr("invalid number", i)
        while j <= n && _isdig(b[j])
            j += 1
        end
    end
    str = String(b[i:(j - 1)])
    if !isfloat
        v = tryparse(Int64, str)
        v === nothing || return v, j
        u = tryparse(UInt64, str)
        u === nothing || return u, j
    end
    return parse(Float64, str), j
end

function _hex4(b::AbstractVector{UInt8}, j::Int)
    j + 3 <= length(b) || _jerr("bad \\u escape", j)
    cp = 0
    for k in 0:3
        c = b[j + k]
        d = if UInt8('0') <= c <= UInt8('9')
            c - UInt8('0')
        elseif UInt8('a') <= c <= UInt8('f')
            c - UInt8('a') + 10
        elseif UInt8('A') <= c <= UInt8('F')
            c - UInt8('A') + 10
        else
            _jerr("bad \\u escape", j)
        end
        cp = cp * 16 + Int(d)
    end
    return cp
end

function _pstring(b::AbstractVector{UInt8}, i::Int)
    n = length(b)
    j = i
    while j <= n
        c = b[j]
        if c == 0x22
            return String(b[i:(j - 1)]), j + 1
        elseif c == 0x5c
            break
        elseif c < 0x20
            _jerr("control character in string", j)
        end
        j += 1
    end
    j <= n || _jerr("unterminated string", i)
    buf = IOBuffer()
    for k in i:(j - 1)
        write(buf, b[k])
    end
    while j <= n
        c = b[j]
        if c == 0x22
            return String(take!(buf)), j + 1
        elseif c == 0x5c
            j += 1
            j <= n || _jerr("unterminated string", i)
            e = b[j]
            if e == UInt8('"')
                write(buf, 0x22)
            elseif e == UInt8('\\')
                write(buf, 0x5c)
            elseif e == UInt8('/')
                write(buf, 0x2f)
            elseif e == UInt8('b')
                write(buf, 0x08)
            elseif e == UInt8('f')
                write(buf, 0x0c)
            elseif e == UInt8('n')
                write(buf, 0x0a)
            elseif e == UInt8('r')
                write(buf, 0x0d)
            elseif e == UInt8('t')
                write(buf, 0x09)
            elseif e == UInt8('u')
                cp = _hex4(b, j + 1)
                j += 4
                if 0xD800 <= cp <= 0xDBFF
                    (j + 6 <= n && b[j + 1] == 0x5c && b[j + 2] == UInt8('u')) || _jerr("lone surrogate", j)
                    lo = _hex4(b, j + 3)
                    (0xDC00 <= lo <= 0xDFFF) || _jerr("lone surrogate", j)
                    cp = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00)
                    j += 6
                elseif 0xDC00 <= cp <= 0xDFFF
                    _jerr("lone surrogate", j)
                end
                write(buf, string(Char(cp)))
            else
                _jerr("invalid escape", j)
            end
            j += 1
        elseif c < 0x20
            _jerr("control character in string", j)
        else
            write(buf, c)
            j += 1
        end
    end
    _jerr("unterminated string", i)
end

function _pobject(b::AbstractVector{UInt8}, i::Int, depth::Int)
    n = length(b)
    d = Dict{String,Any}()
    i = _skipws(b, i)
    i <= n || _jerr("unterminated object", i)
    if b[i] == UInt8('}')
        return d, i + 1
    end
    while true
        i = _skipws(b, i)
        (i <= n && b[i] == UInt8('"')) || _jerr("expected string key", i)
        k, i = _pstring(b, i + 1)
        i = _skipws(b, i)
        (i <= n && b[i] == UInt8(':')) || _jerr("expected ':'", i)
        i = _skipws(b, i + 1)
        v, i = _pvalue(b, i, depth)
        d[k] = v
        i = _skipws(b, i)
        i <= n || _jerr("unterminated object", i)
        if b[i] == UInt8(',')
            i += 1
        elseif b[i] == UInt8('}')
            return d, i + 1
        else
            _jerr("expected ',' or '}'", i)
        end
    end
end

function _parray(b::AbstractVector{UInt8}, i::Int, depth::Int)
    n = length(b)
    a = Any[]
    i = _skipws(b, i)
    i <= n || _jerr("unterminated array", i)
    if b[i] == UInt8(']')
        return a, i + 1
    end
    while true
        i = _skipws(b, i)
        v, i = _pvalue(b, i, depth)
        push!(a, v)
        i = _skipws(b, i)
        i <= n || _jerr("unterminated array", i)
        if b[i] == UInt8(',')
            i += 1
        elseif b[i] == UInt8(']')
            return a, i + 1
        else
            _jerr("expected ',' or ']'", i)
        end
    end
end

# ---------------------------------------------------------------- writer

write_json(io::IO, ::Nothing) = (write(io, "null"); nothing)
write_json(io::IO, x::Bool) = (write(io, x ? "true" : "false"); nothing)
write_json(io::IO, x::Integer) = (print(io, x); nothing)
function write_json(io::IO, x::AbstractFloat)
    isfinite(x) || throw(ArgumentError("non-finite number in JSON output"))
    if x isa Union{Float64,Float32}
        print(io, x)
    else
        print(io, Float64(x))
    end
    return nothing
end
write_json(io::IO, x::AbstractString) = write_json_string(io, x)
write_json(io::IO, x::Symbol) = write_json_string(io, String(x))
function write_json(io::IO, x::Union{AbstractVector,Tuple})
    write(io, '[')
    first = true
    for e in x
        first || write(io, ',')
        first = false
        write_json(io, e)
    end
    write(io, ']')
    return nothing
end
function write_json(io::IO, x::AbstractDict)
    write(io, '{')
    first = true
    for k in sort!(collect(keys(x)))
        first || write(io, ',')
        first = false
        write_json_string(io, String(k))
        write(io, ':')
        write_json(io, x[k])
    end
    write(io, '}')
    return nothing
end

function write_json_string(io::IO, s::AbstractString)
    write(io, '"')
    for c in s
        if c == '"'
            write(io, "\\\"")
        elseif c == '\\'
            write(io, "\\\\")
        elseif c == '\n'
            write(io, "\\n")
        elseif c == '\r'
            write(io, "\\r")
        elseif c == '\t'
            write(io, "\\t")
        elseif c == '\b'
            write(io, "\\b")
        elseif c == '\f'
            write(io, "\\f")
        elseif c < ' '
            write(io, "\\u00")
            write(io, string(UInt8(c); base = 16, pad = 2))
        else
            write(io, c)
        end
    end
    write(io, '"')
    return nothing
end

json_string(x) = sprint(write_json, x)
