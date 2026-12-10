# Spawn-to-ready / first-frame / compile latency (plan 16.4). Exit code 1 if a target is missed.
using Sockets
include(joinpath(@__DIR__, "..", "test", "common.jl"))
using BioNetEngine: parse_json

pkg = dirname(@__DIR__)
dir = mktempdir()
function gmjson(key)
    id, kind, src, mname, h = FIXTURES[key]
    path = joinpath(dir, "gm_$key.json")
    open(path, "w") do io
        print(io, json_string(Dict("module_name" => mname, "hash" => h, "source" => src, "interface" => Dict())), "\n")
    end
    return path
end
lifj = gmjson("lif"); currj = gmjson("curr")
script = joinpath(dir, "codegen.sh")
write(script, "#!/usr/bin/env bash\nin=\$(cat)\nif echo \"\$in\" | grep -q '\"test.syn.exp_curr\"'; then cat \"$currj\"; else cat \"$lifj\"; fi\n")
chmod(script, 0o755)

extra = String[a for a in ARGS]
t_spawn = time()
cmd = addenv(`$(Base.julia_cmd()) --startup-file=no --project=$pkg -t 4 $extra $(joinpath(pkg, "src", "main.jl"))`,
    "BIONET_CODEGEN_JULIA" => script)
proc = open(cmd, "r+")
global port = 0
while port == 0
    l = readline(proc)
    m = match(r"^LISTENING (\d+)$", l)
    m === nothing || (global port = parse(Int, m.captures[1]))
    isempty(l) && eof(proc) && error("engine exited before LISTENING")
end
t_listen = time() - t_spawn
sock = connect(ip"127.0.0.1", port)
function rt(line, pred)
    t0 = time()
    println(sock, line); flush(sock)
    while true
        x = parse_json(readline(sock))
        pred(x) && return time() - t0, x
    end
end
t_ready, _ = rt("{\"Hello\":{\"protocol\":1}}", x -> haskey(x, "Ready"))
t_built, _ = rt(spec_json(G2()...), x -> haskey(x, "Built"))
t_frame, _ = rt("{\"Step\":{\"steps\":1}}", x -> haskey(x, "Frame"))
rt("\"Pause\"", x -> haskey(x, "Stats"))
t_loadlif, r = rt(ir_line("test.lif", :Neuron), x -> haskey(x, "ComponentLoaded") || haskey(x, "Error"))
compile_ms = get(get(r, "ComponentLoaded", Dict()), "compile_ms", NaN)
t_loadsyn, r2 = rt(ir_line("test.syn.exp_curr", :Synapse), x -> haskey(x, "ComponentLoaded") || haskey(x, "Error"))
t_gbuilt, _ = rt(spec_json(gen1_spec()...), x -> haskey(x, "Built") || haskey(x, "Error"))
t_gframe, _ = rt("{\"Step\":{\"steps\":1}}", x -> haskey(x, "Frame") || haskey(x, "Error"))
println(sock, "\"Shutdown\""); flush(sock)

report = [
    ("spawn->LISTENING s", t_listen, 3.0), ("Hello->Ready s", t_ready, 0.1), ("Build(G2)->Built s", t_built, 0.5),
    ("first Step->Frame s", t_frame, 0.3), ("LoadComponent(test.lif) s", t_loadlif, Inf),
    ("compile_ms(test.lif)", compile_ms, 3000.0), ("LoadComponent(curr syn) s", t_loadsyn, Inf),
    ("Build(GEN1)->Built s", t_gbuilt, Inf), ("GEN1 first Frame s", t_gframe, 1.0)]
global bad = false
for (name, v, limit) in report
    ok = v <= limit
    ok || (global bad = true)
    println(rpad(name, 30), round(v; digits = 4), isfinite(limit) ? "   (target <= $limit) " * (ok ? "ok" : "MISSED") : "")
end
exit(bad ? 1 : 0)
