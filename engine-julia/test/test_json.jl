using BioNetEngine: JSONError, parse_json, json_string, write_json_string

const CMD_EXAMPLES = [
    """{"Hello":{"protocol":1}}""",
    """{"LoadComponent":{"id":"bionet.syn.exp_cond","name":"exp_cond","kind":"Synapse","version":"0.1.0","rung":3,"params":[{"name":"tau_syn","dim":[1,0,0],"unit_label":"ms","default":5.0,"min":0.1,"max":100.0,"live":true,"doc":""},{"name":"w","dim":[0,-1,1],"unit_label":"nS","default":1.0,"min":0.0,"max":100.0,"live":true,"doc":""}],"states":[{"name":"g","dim":[0,-1,1],"unit_label":"nS","init":{"Num":0.0},"doc":""}],"ports":[{"name":"g","dir":"Out","ty":"Conductance"}],"odes":[{"state":"g","rhs":{"Bin":["Div",{"Neg":{"Var":"g"}},{"Var":"tau_syn"}]}}],"solver":"ExactLinear","max_dt_ms":1.0,"events":[{"trigger":"OnPre","effects":[{"AddTo":{"state":"g","value":{"Var":"w"}}}]}],"differentiable":"None","didactic":{"one_sentence":"Exponentially decaying synaptic conductance.","paragraph":"","derivation":"","grounding":"","references":[],"simplifies":[],"elaborates":[],"misconceptions":[],"experiments":[],"status":""}}}""",
    """{"Build":{"dt_ms":0.1,"seed":2026,"pops":[{"id":"in","size":20,"component":"bionet.poisson","params":[["rate",0.05]]},{"id":"exc","size":10,"component":"bionet.lif","params":[["i_e",120.0]]}],"projs":[{"id":"in_exc","pre":"in","post":"exc","synapse":"bionet.exp_cond","conn":{"FixedProb":0.3},"weight":2.0,"delay_ms":1.5,"params":[]}]}}""",
    """{"Run":{"speed":0.0}}""", "\"Pause\"", """{"Step":{"steps":10}}""",
    """{"SetParam":{"pop":"exc","name":"i_e","value":300.0}}""", """{"Probe":{"pop":"exc","state":"v","neurons":[0,3]}}""",
    "\"Checkpoint\"", """{"Seek":{"step":1000}}""", "\"Shutdown\""]

@testset "round trip" begin
    for s in CMD_EXAMPLES
        t = parse_json(s)
        @test parse_json(json_string(t)) == t
    end
end

@testset "numbers" begin
    @test parse_json("1") === Int64(1)
    @test parse_json("-0.5") === -0.5
    @test parse_json("1e-5") === 1.0e-5
    @test parse_json("1.5E+3") === 1500.0
    @test parse_json("18446744073709551615") === typemax(UInt64)
    @test parse_json("-0") === Int64(0)
    @test parse_json("0.1") === 0.1
end

@testset "strings" begin
    @test parse_json("\"a\\\"b\\\\c\\n\"") == "a\"b\\c\n"
    @test parse_json("\"é\"") == "é"
    @test parse_json("\"😀\"") == "😀"
    @test parse_json("\"\\ud83d\\ude00\"") == "😀"
    @test parse_json("\"\\u00e9\"") == "é"
end

@testset "errors" begin
    for bad in ["{not json", "[1,]", "01", "NaN", "\"\\ud800\"", "\"a", "{\"a\":1} x", "["^300]
        @test_throws JSONError parse_json(bad)
    end
end

@testset "writer" begin
    @test json_string(Dict("b" => 1, "a" => Any[true, nothing, 1.5f0])) == "{\"a\":[true,null,1.5],\"b\":1}"
    @test json_string("x\ny\u0001") == "\"x\\ny\\u0001\""
    @test_throws ArgumentError json_string(NaN)
end
