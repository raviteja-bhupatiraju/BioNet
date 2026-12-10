# Server: process start, main loop, command handlers, Run pacing, Stats (plan section 11).

mutable struct Engine
    io::IO
    out::IOBuffer
    hello::Bool
    reg::Registry
    sim::Union{Nothing,Sim}
    running::Bool
    speed::Float64
    pace_wall0::UInt64
    pace_n0::Int64
    pending::Vector{Any}
    win_t0::UInt64
    win_steps::Int64
    win_step_ns::Int64
    win_neuron_steps::Int64
    win_syn_events::Int64
    shutdown::Bool
    ch::Union{Nothing,Channel{String}}   # extra field (not in the plan struct): channel for slice-wise draining
end
Engine(io::IO) = Engine(io, IOBuffer(), false, default_registry(), nothing, false, 0.0, UInt64(0), Int64(0),
    Any[], UInt64(0), 0, 0, 0, 0, false, nothing)

function flush_out!(eng::Engine)
    data = take!(eng.out)
    isempty(data) && return nothing
    try
        write(eng.io, data)
        flush(eng.io)
    catch e
        (e isa Base.IOError || e isa EOFError || e isa ArgumentError) && exit(0)
        rethrow()
    end
    return nothing
end

# Returns a Cmd, a ProtoError or nothing (empty line). The EOF sentinel is handled by the caller.
function decode_or_error(line::String)
    s = String(rstrip(line, ('\r', '\n')))
    isempty(strip(s)) && return nothing
    try
        return decode_command(s)
    catch e
        e isa ProtoError && return e
        rethrow()
    end
end

function push_line!(eng::Engine, line::String)
    if line == "\0EOF"
        flush_out!(eng)
        exit(0)
    end
    item = decode_or_error(line)
    item === nothing || push!(eng.pending, item)
    return nothing
end

function drain_channel!(eng::Engine)
    ch = eng.ch
    ch === nothing && return nothing
    while isready(ch)
        push_line!(eng, take!(ch))
    end
    return nothing
end

function report_error!(eng::Engine, e)
    r = root_exception(e)
    if r isa ProtoError || r isa BuildError || r isa EngineError
        write_error(eng.out, r.code, r.msg)
    else
        println(stderr, "internal error: ", sprint(showerror, r, catch_backtrace()))
        write_error(eng.out, "internal", sprint(showerror, r))
    end
    return nothing
end

function process_item!(eng::Engine, item)
    if item isa ProtoError
        write_error(eng.out, item.code, item.msg)
    else
        Base.invokelatest(process_command!, eng, item::Cmd)
    end
    return nothing
end

function process_pending!(eng::Engine)
    while !isempty(eng.pending) && !eng.shutdown
        process_item!(eng, popfirst!(eng.pending))
        flush_out!(eng)
    end
    return nothing
end

# Test and in-process entry: decode one line, process everything pending, flush.
function handle_line!(eng::Engine, line::String)
    push_line!(eng, line)
    process_pending!(eng)
    flush_out!(eng)
    return nothing
end

function process_command!(eng::Engine, cmd::Cmd)
    try
        if !eng.hello && !(cmd isa HelloCmd)
            throw(ProtoError("protocol_mismatch", "expected Hello"))
        end
        handle!(eng, cmd)
    catch e
        report_error!(eng, e)
    end
    return nothing
end

# ---------------------------------------------------------------- stats window

function open_window!(eng::Engine)
    eng.win_t0 = time_ns()
    eng.win_steps = 0
    eng.win_step_ns = 0
    eng.win_neuron_steps = 0
    eng.win_syn_events = 0
    return nothing
end

function emit_stats!(eng::Engine; keep_open::Bool = false)
    now = time_ns()
    wall_ms = (now - eng.win_t0) / 1e6
    dt = eng.sim === nothing ? 0.0 : eng.sim.dt
    a = eng.win_step_ns / max(1, eng.win_neuron_steps)
    b = eng.win_syn_events == 0 ? 0.0 : eng.win_step_ns / eng.win_syn_events
    c = (eng.win_steps * dt) / max(1e-9, wall_ms)
    write_stats(eng.out, a, b, c)
    if keep_open
        open_window!(eng)
    else
        eng.win_t0 = 0
        eng.win_steps = 0
        eng.win_step_ns = 0
        eng.win_neuron_steps = 0
        eng.win_syn_events = 0
    end
    return nothing
end

# Stop running before Step/Seek/Build/Pause: emit the Pause Stats if due.
function pause!(eng::Engine)
    if eng.running
        eng.running = false
    end
    if eng.win_t0 != 0
        eng.win_steps >= 1 ? emit_stats!(eng) : (eng.win_t0 = 0)
    end
    return nothing
end

# ---------------------------------------------------------------- stepping

function advance!(eng::Engine)::Bool
    sim = eng.sim::Sim
    t0 = time_ns()
    n0 = sim.n
    ev0 = sim.ctr_syn_events
    try
        sim_step!(sim)
    catch e
        step_failed!(eng, e, n0)
        return false
    end
    eng.win_step_ns += Int64(time_ns() - t0)
    sample_probes!(sim)
    write_frame(eng.out, sim, false)
    maybe_auto_snapshot!(sim)
    eng.win_steps += 1
    eng.win_neuron_steps += sim.neurons
    eng.win_syn_events += sim.ctr_syn_events - ev0
    return true
end

function step_failed!(eng::Engine, e, n0::Int64)
    sim = eng.sim::Sim
    r = root_exception(e)
    eng.running = false
    eng.win_t0 = 0
    println(stderr, "step failed at step ", n0, ": ", sprint(showerror, r, catch_backtrace()))
    code = r isa NonFiniteError ? "nonfinite_state" : "kernel_runtime"
    msg = sprint(showerror, r)
    try
        rollback!(sim, n0)
    catch e2
        println(stderr, "rollback failed: ", sprint(showerror, root_exception(e2)))
    end
    write_error(eng.out, code, msg)
    return nothing
end

function do_step!(eng::Engine, nsteps::Int)
    sim = eng.sim::Sim
    nsteps == 0 && return nothing
    maybe_branch!(sim)
    open_window!(eng)
    remaining = nsteps
    while remaining > 0
        deadline = time_ns() + 10_000_000
        while remaining > 0 && time_ns() < deadline
            advance!(eng) || return nothing
            remaining -= 1
        end
        flush_out!(eng)
        drain_channel!(eng)
        # A pending Shutdown stops the Step early (no further Frames or Stats); a pending Pause does not.
        any(c -> c isa ShutdownCmd, eng.pending) && return nothing
        yield()
    end
    emit_stats!(eng)
    return nothing
end

function run_slice!(eng::Engine)
    sim = eng.sim::Sim
    deadline = time_ns() + 10_000_000
    if eng.speed == 0.0
        while eng.running && time_ns() < deadline
            advance!(eng) || break
        end
    else
        now = time_ns()
        target = eng.pace_n0 + floor(Int64, (now - eng.pace_wall0) / 1e6 * eng.speed / sim.dt)
        if target - sim.n > ceil(Int64, 200 * eng.speed / sim.dt)
            eng.pace_wall0 = time_ns()
            eng.pace_n0 = sim.n
            target = sim.n
        end
        stepped = false
        while eng.running && sim.n < target && time_ns() < deadline
            advance!(eng) || break
            stepped = true
        end
        if !stepped && eng.running
            ch = eng.ch
            if ch === nothing
                sleep(0.001)
            else
                timedwait(() -> isready(ch), 0.002; pollint = 0.001)   # Julia requires pollint >= 1 ms
            end
        end
    end
    if eng.running && eng.win_t0 != 0 && time_ns() - eng.win_t0 >= 1_000_000_000
        emit_stats!(eng; keep_open = true)
    end
    return nothing
end

# ---------------------------------------------------------------- command handlers

function need_sim(eng::Engine)::Sim
    eng.sim === nothing && throw(ProtoError("not_built", "no network built"))
    return eng.sim::Sim
end

function handle!(eng::Engine, cmd::HelloCmd)
    cmd.protocol == PROTOCOL_VERSION ||
        throw(ProtoError("protocol_mismatch", "protocol $(cmd.protocol) is not supported (expected $PROTOCOL_VERSION)"))
    eng.hello = true
    write_ready(eng.out)
    return nothing
end

function handle!(eng::Engine, cmd::LoadComponentCmd)
    hash, ms = load_component!(eng.reg, cmd)
    write_component_loaded(eng.out, cmd.id, hash, ms)
    return nothing
end

function handle!(eng::Engine, cmd::BuildCmd)
    pause!(eng)
    old = eng.sim
    sim = build_sim(cmd.spec, eng.reg)
    eng.sim = sim
    old === nothing || release_backend!(old.backend)
    write_built(eng.out, sim.neurons, sim.synapses, sim.bytes)
    return nothing
end

function handle!(eng::Engine, cmd::RunCmd)
    sim = need_sim(eng)
    (isfinite(cmd.speed) && cmd.speed >= 0.0) || throw(ProtoError("bad_value", "speed must be finite and >= 0"))
    maybe_branch!(sim)
    eng.running = true
    eng.speed = cmd.speed
    eng.pace_wall0 = time_ns()
    eng.pace_n0 = sim.n
    eng.win_t0 == 0 && open_window!(eng)
    return nothing
end

function handle!(eng::Engine, cmd::PauseCmd)
    pause!(eng)
    return nothing
end

function handle!(eng::Engine, cmd::StepCmd)
    need_sim(eng)
    pause!(eng)
    do_step!(eng, cmd.steps)
    return nothing
end

function handle!(eng::Engine, cmd::SetParamCmd)
    sim = need_sim(eng)
    set_param!(sim, cmd.target, cmd.name, cmd.value)
    return nothing
end

function handle!(eng::Engine, cmd::ProbeCmd)
    sim = need_sim(eng)
    add_probe!(sim, cmd.pop, cmd.state, cmd.neurons)
    return nothing
end

function handle!(eng::Engine, cmd::CheckpointCmd)
    checkpoint!(need_sim(eng))
    return nothing
end

function handle!(eng::Engine, cmd::SeekCmd)
    sim = need_sim(eng)
    pause!(eng)
    try
        seek!(sim, cmd.step)
    catch e
        r = root_exception(e)
        if r isa EngineError
            throw(EngineError("seek_failed", r.msg))
        end
        println(stderr, "seek failed: ", sprint(showerror, r, catch_backtrace()))
        target = r isa NonFiniteError ? r.step : sim.n
        try
            rollback!(sim, target)
        catch e2
            println(stderr, "rollback failed: ", sprint(showerror, root_exception(e2)))
        end
        throw(EngineError("seek_failed", sprint(showerror, r)))
    end
    sample_probes!(sim)
    write_frame(eng.out, sim, true)
    return nothing
end

function handle!(eng::Engine, cmd::ShutdownCmd)
    pause!(eng)
    eng.shutdown = true
    return nothing
end

# ---------------------------------------------------------------- main loop and process

function run_loop!(eng::Engine, ch::Channel{String})
    eng.ch = ch
    while !eng.shutdown
        drain_channel!(eng)
        if !isempty(eng.pending)
            process_item!(eng, popfirst!(eng.pending))
            flush_out!(eng)
            continue
        end
        if eng.running
            Base.invokelatest(run_slice!, eng)
            flush_out!(eng)
            yield()
            continue
        end
        push_line!(eng, take!(ch))
    end
    flush_out!(eng)
    return nothing
end

function main(args::Vector{String})::Int
    port = 0
    ignore_eof = false
    i = 1
    while i <= length(args)
        a = args[i]
        if a == "--port" && i < length(args)
            port = tryparse(Int, args[i + 1])
            if port === nothing
                println(stderr, "usage: main.jl [--port N] [--ignore-stdin-eof]")
                return 2
            end
            i += 2
        elseif a == "--ignore-stdin-eof"
            ignore_eof = true
            i += 1
        else
            println(stderr, "usage: main.jl [--port N] [--ignore-stdin-eof]")
            return 2
        end
    end
    server = Sockets.listen(Sockets.IPv4("127.0.0.1"), port)
    _, p = Sockets.getsockname(server)
    println(stdout, "LISTENING ", Int(p))
    flush(stdout)
    try
        redirect_stdout(stderr)
    catch
    end
    if !ignore_eof
        @async begin
            try
                while !eof(stdin)
                    readavailable(stdin)
                end
            catch
            end
            exit(0)
        end
    end
    # CUDA loads at startup only when the GPU is forced; in auto mode it loads lazily at the first Build that is
    # large enough to use it (choose_backend), so small networks never pay the multi-second CUDA load.
    env_backend_mode() === :gpu && load_gpu_support!()
    sock = accept(server)
    close(server)
    try
        Sockets.nagle(sock, false)
    catch
    end
    ch = Channel{String}(typemax(Int))
    @async begin
        try
            while !eof(sock)
                put!(ch, readline(sock))
            end
        catch
        end
        put!(ch, "\0EOF")
    end
    eng = Engine(sock)
    run_loop!(eng, ch)
    try
        close(sock)
    catch
    end
    return 0
end
