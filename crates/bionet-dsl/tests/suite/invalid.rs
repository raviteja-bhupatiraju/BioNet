use super::common::*;
use bionet_dsl::{compile, compile_with, incomplete_fields, Code, Options};

const DIM_MISMATCH: &str = include_str!("../fixtures/invalid/dim_mismatch.bn");
const UNKNOWN_IDENT: &str = include_str!("../fixtures/invalid/unknown_ident.bn");
const DISALLOWED_FN: &str = include_str!("../fixtures/invalid/disallowed_fn.bn");
const MISSING_DIDACTIC: &str = include_str!("../fixtures/invalid/missing_didactic.bn");
const DUPLICATE_NAME: &str = include_str!("../fixtures/invalid/duplicate_name.bn");
const BAD_RANGE: &str = include_str!("../fixtures/invalid/bad_range.bn");

#[test]
fn fixture_dim_mismatch() {
    let d = expect_one_error(DIM_MISMATCH, draft(), Code::DimMismatch, 8, Some(15));
    assert_eq!(d.message, "dimension mismatch in '+': left is mV/ms, right is current [pA]");
}

#[test]
fn fixture_unknown_ident() {
    let d = expect_one_error(UNKNOWN_IDENT, draft(), Code::UnknownIdentifier, 8, Some(16));
    assert_eq!(d.message, "unknown identifier 'v_rst'");
    assert_eq!(d.help.as_deref(), Some("did you mean 'v_rest'?"));
}

#[test]
fn fixture_disallowed_fn() {
    let d = expect_one_error(DISALLOWED_FN, draft(), Code::DisallowedFunction, 7, Some(24));
    assert_eq!(d.message, "function 'log' is not allowed");
    assert_eq!(d.help.as_deref(), Some("use 'ln' for the natural logarithm"));
}

#[test]
fn fixture_missing_didactic() {
    let diags = compile(MISSING_DIDACTIC).unwrap_err();
    assert_eq!(diags.len(), 1, "{diags:#?}");
    assert_eq!(diags[0].code, Code::MissingDidactic);
    assert_eq!((diags[0].span.line, diags[0].span.col), (33, 3));
    assert_eq!(diags[0].message, "component is unfinished: missing didactic field 'derivation'");
    let ir = compile_with(MISSING_DIDACTIC, draft()).unwrap().ir;
    assert_eq!(incomplete_fields(&ir), vec!["didactic.derivation"]);
}

#[test]
fn fixture_duplicate_name() {
    let d = expect_one_error(DUPLICATE_NAME, draft(), Code::DuplicateName, 6, Some(9));
    assert_eq!(d.message, "duplicate name 'v'");
    assert_eq!(d.help.as_deref(), Some("first declared at line 5"));
}

#[test]
fn fixture_bad_range() {
    let d = expect_one_error(BAD_RANGE, draft(), Code::BadRange, 4, Some(23));
    assert_eq!(d.message, "empty range: min 100 is not less than max 1");
}

#[test]
fn inline_cases() {
    // (body, code, line, col, message)
    type Case<'a> = (&'a str, Code, u32, Option<u32>, Option<&'a str>);
    let cases: Vec<Case> = vec![
        ("  param dt : ms = 1 \"x\";", Code::ReservedName, 4, Some(9), Some("'dt' is reserved and cannot be used as a name")),
        ("  param a : ms = 1 \"x\"\n  param b : ms = 2 \"y\";", Code::UnexpectedToken, 5, Some(3), Some("expected ';', found 'param'")),
        ("  state v : mV = 0 mV \"v\"; dynamics { d(v)/dt = exp(1, 2) * (1 mV) / (1 ms); }", Code::WrongArity, 4, Some(49), Some("'exp' takes 1 argument(s), got 2")),
        ("  state v : mV = 0 mV \"v\"; dynamics { d(v)/dt = v^0.5 / (1 ms); }", Code::NonIntegerExponent, 4, Some(49), Some("exponent of a dimensioned base (voltage [mV]) must be an integer literal")),
        ("  state v : mV = 0 mV \"v\"; dynamics { d(v)/dt = exp(v) * (1 mV) / (1 ms); }", Code::NeedDimensionless, 4, Some(53), Some("argument of 'exp' must be dimensionless, got voltage [mV]")),
        ("  state v : mV = 0 mV \"v\"; dynamics { d(v)/dt = v; }", Code::OdeDim, 4, Some(49), Some("d(v)/dt must have dimension mV/ms (dim(v)/time), but the right-hand side has voltage [mV]")),
        ("  param p : mV = 0 \"p\"; dynamics { d(p)/dt = 0 mV / (1 ms); }", Code::NotAState, 4, Some(38), Some("'p' is a parameter, not a state")),
        ("  state g : nS = 0 nS \"g\"; on pre { g += 1 nS; }", Code::NotAllowedForKind, 4, Some(31), Some("'on pre' is not allowed in a neuron component")),
        ("  port in s_in : Spikes; on when t > 1 ms { emit s_in; }", Code::BadPortUse, 4, Some(50), Some("'s_in' is not an output spike port; emit needs 'port out s_in : Spikes'")),
        ("  on when t == 1 ms { }", Code::EqualityNotSupported, 4, Some(13), Some("'==' is not supported; compare with <, <=, > or >=")),
        ("  state a : mV = 0 mV \"a\"; state b : mV = a \"b\";", Code::InitNotConstant, 4, Some(43), Some("initial value of state 'b' may only use parameters and literals; 'a' is a state")),
        ("  port in s_in : Spikes; state v : mV = 0 mV \"v\"; dynamics { d(v)/dt = s_in * (1 mV) / (1 ms); }", Code::BadPortUse, 4, Some(72), Some("spike port 's_in' cannot be used in an expression")),
        ("  port out o : Voltage; state v : mV = 0 mV \"v\"; dynamics { d(v)/dt = o / (1 ms); }", Code::BadPortUse, 4, Some(71), Some("output port 'o' cannot be read in an expression")),
        ("  state v : mV = 0 mV \"v\"; dynamics { d(v)/dt = 0 mV / (1 ms); d(v)/dt = 0 mV / (1 ms); }", Code::DuplicateOde, 4, Some(66), Some("state 'v' already has an equation")),
        ("  param tau : ms = 500 [1 .. 200] \"x\";", Code::DefaultOutOfRange, 4, Some(20), Some("default 500 is outside [1 .. 200]")),
        ("  state v : mV = 0 mV \"v\"; dynamics { d(v)/dt = sqrt(v) / (1 ms); }", Code::OddSqrt, 4, Some(49), Some("sqrt of voltage [mV] is not a whole dimension")),
        ("  state v : mV = 0 mV \"v\"; dynamics { d(v)/dt = min(v, 1 ms) / (1 ms); }", Code::DimMismatch, 4, Some(49), Some("dimension mismatch in 'min': left is voltage [mV], right is time [ms]")),
        ("  state v : mV = 0 mV \"v\"; on when v > 0 mV { v = 1 ms; }", Code::AssignDim, 4, None, Some("cannot assign time [ms] to state 'v' of dimension voltage [mV]")),
        ("  state v : mV = 0 mV \"v\"; on when v > 0 mV { refractory 2 mV; }", Code::ExpectedDim, 4, None, Some("refractory duration must have dimension time [ms], got voltage [mV]")),
        ("  state v : mV = 0 mV \"v\"; on when v > 0 mV { v = if v > 0 mV then 1 mV else 1 ms; }", Code::DimMismatch, 4, None, Some("dimension mismatch in 'if/else': left is voltage [mV], right is time [ms]")),
        ("  solver rk4;", Code::DuplicateField, 4, Some(3), Some("duplicate 'solver'")),
        ("  doc { status \"maybe\"; }", Code::BadStatus, 4, None, None),
        ("  doc { simplifies \"Not An Id\"; }", Code::BadId, 4, None, None),
        ("  state v : mV = 0 mV \"v\"; on when x > 0 mV { }", Code::UnknownIdentifier, 4, None, Some("unknown identifier 'x'")),
        ("  on spikes x { }", Code::UnknownTrigger, 4, Some(6), None),
        ("  parameter x : ms = 1;", Code::UnknownItem, 4, Some(3), None),
    ];
    for (i, (body, code, line, col, msg)) in cases.into_iter().enumerate() {
        let d = expect_one_error(&skeleton(body), draft(), code, line, col);
        if let Some(m) = msg {
            assert_eq!(d.message, m, "case index {i}: {body}");
        }
    }
}

#[test]
fn unknown_unit_message() {
    let d = expect_one_error(&skeleton("  param f : mHz = 1 \"x\";"), draft(), Code::UnknownUnit, 4, Some(13));
    assert!(d.message.starts_with("unknown unit 'mHz'"), "{}", d.message);
}

fn with_lines(l2: &str, l3: &str) -> String {
    format!("component bad : neuron {{\n{l2}\n{l3}\n}}\n")
}
const L2: &str = "  id \"bionet.test.bad\"; version \"0.0.1\"; rung 1;";
const L3: &str = "  solver euler; max_dt 0.1 ms;";

#[test]
fn missing_solver() {
    let src = "component bad : neuron {\n  id \"bionet.test.bad\"; version \"0.0.1\"; rung 1;\n  max_dt 0.1 ms;\n}\n";
    let d = expect_one_error(src, draft(), Code::MissingField, 1, Some(11));
    assert_eq!(d.message, "missing required field 'solver'");
}

#[test]
fn bad_version() {
    let src = with_lines("  id \"bionet.test.bad\"; version \"1.0\"; rung 1;", L3);
    let d = expect_one_error(&src, draft(), Code::BadVersion, 2, Some(33));
    assert_eq!(d.message, "version must look like MAJOR.MINOR.PATCH, got \"1.0\"");
}

#[test]
fn bad_rung() {
    let src = with_lines("  id \"bionet.test.bad\"; version \"0.0.1\"; rung 300;", L3);
    expect_one_error(&src, draft(), Code::BadRung, 2, Some(47));
}

#[test]
fn bad_id() {
    let src = with_lines("  id \"BioNet LIF\"; version \"0.0.1\"; rung 1;", L3);
    expect_one_error(&src, draft(), Code::BadId, 2, Some(6));
}

#[test]
fn max_dt_dimension() {
    let src = with_lines(L2, "  solver euler; max_dt 0.1 mV;");
    let d = expect_one_error(&src, draft(), Code::ExpectedDim, 3, None);
    assert_eq!(d.message, "max_dt must have dimension time [ms], got voltage [mV]");
}

#[test]
fn max_dt_zero() {
    let src = with_lines(L2, "  solver euler; max_dt 0 ms;");
    expect_one_error(&src, draft(), Code::BadMaxDt, 3, None);
}

#[test]
fn unknown_kind() {
    let src = skeleton("").replacen("component bad : neuron {", "component x : neurone {", 1);
    expect_one_error(&src, draft(), Code::UnknownKind, 1, Some(15));
}

#[test]
fn trailing_input() {
    let src = skeleton("") + "x\n";
    expect_one_error(&src, draft(), Code::TrailingInput, 6, Some(1));
}

#[test]
fn refractory_in_synapse() {
    let src = "component syn : synapse {
  id \"bionet.test.syn\"; version \"0.0.1\"; rung 1;
  solver exact_linear; max_dt 0.1 ms;
  param tau : ms = 5 \"Decay.\";
  param w : nS = 1 [0 ..] live \"Weight.\";
  state g : nS = 0 nS \"Conductance.\";
  port in pre_spk : Spikes;
  dynamics { d(g)/dt = -g/tau; }
  on pre { g += w; refractory 1 ms; }
  on spike pre_spk { g += w; }
}
";
    let d = expect_one_error(src, draft(), Code::NotAllowedForKind, 9, None);
    assert_eq!(d.message, "'refractory' is not allowed in a synapse component");
}

#[test]
fn on_post_in_neuron() {
    expect_one_error(&skeleton("  state g : nS = 0 nS \"g\"; on post { g = 0 nS; }"), draft(), Code::NotAllowedForKind, 4, None);
}

#[test]
fn exact_linear_violation() {
    let src = with_lines(L2, "  solver exact_linear; max_dt 0.1 ms;")
        .replacen("\n}\n", "\n  state v : mV = 0 mV \"v\"; dynamics { d(v)/dt = v * v / (1 mV) / (1 ms); }\n}\n", 1);
    let d = expect_one_error(&src, draft(), Code::NotLinear, 4, Some(49));
    assert_eq!(d.message, "solver exact_linear needs d(v)/dt to be affine in v");
    assert_eq!(d.help, None);
}

#[test]
fn multiple_errors_reported_together() {
    let src = skeleton("  param a : ms = 1 [5 .. 2] \"a\";\n  param a : ms = 1 \"dup\";");
    let diags = compile_with(&src, draft()).unwrap_err();
    let errs = errors(&diags);
    assert_eq!(errs.len(), 2, "{diags:#?}");
    assert_eq!((errs[0].code, errs[0].span.line, errs[0].span.col), (Code::BadRange, 4, 20));
    assert_eq!((errs[1].code, errs[1].span.line, errs[1].span.col), (Code::DuplicateName, 5, 9));
}

#[test]
fn syntax_errors_stop_the_pipeline() {
    let src = skeleton("  param a ms = 1 \"a\";\n  state v : mV = q \"v\";");
    let diags = compile_with(&src, draft()).unwrap_err();
    assert_eq!(diags.len(), 1, "{diags:#?}");
    assert_eq!((diags[0].code, diags[0].span.line, diags[0].span.col), (Code::UnexpectedToken, 4, 11));
    assert_eq!(diags[0].message, "expected ':', found 'ms'");
}

#[test]
fn unterminated_string_in_component() {
    let src = skeleton("  param a : ms = 1 \"oops;");
    let diags = compile_with(&src, Options { require_complete: false }).unwrap_err();
    assert_eq!(diags[0].code, Code::UnterminatedString);
    assert!(errors(&diags).iter().all(|d| matches!(d.code, Code::UnterminatedString | Code::UnexpectedEof)));
}

#[test]
fn remaining_codes() {
    // Codes not covered above, one minimal source each.
    let cases: Vec<(&str, Code)> = vec![
        ("  param a : ms = 1 \"x\"; § ", Code::UnexpectedChar),
        ("  param a : ms = 1 \"x\\q\";", Code::BadEscape),
        ("  param a : ms = 1. ;", Code::BadNumber),
        ("  /* never closed", Code::UnterminatedComment),
        ("  state v : mV = 0 mV \"v\"; dynamics { d(v)/dt = ; }", Code::UnexpectedToken),
        ("  state v : mV = 0 mV \"v\"; dynamics { d(v)/dt = 0 mV / (1 ms);", Code::UnexpectedEof),
        ("  differentiable maybe;", Code::UnknownDifferentiable),
        ("  solver rk5;", Code::UnknownSolver),
        ("  port in p : Foo;", Code::UnknownPortType),
        ("  doc { oneliner \"x\"; }", Code::UnknownDocField),
        ("  param a : ms = 1 \"x\"; param a : ms = 1 \"y\";", Code::DuplicateName),
    ];
    for (body, code) in cases {
        let d = compile_with(&skeleton(body), draft()).unwrap_err();
        assert!(d.iter().any(|x| x.code == code), "{code:?} not in {d:#?} for {body}");
    }
    // Per-code checks that need specific shapes.
    let n = format!("  state sv : dimensionless = {}a \"s\";", "-".repeat(500));
    let d = compile_with(&skeleton(&n), draft()).unwrap_err();
    assert!(d.iter().any(|x| x.code == Code::NestingTooDeep));
    let d = compile_with(&skeleton("  param a : ms = 1e400 \"x\";"), draft()).unwrap_err();
    assert!(d.iter().any(|x| x.code == Code::NonFinite));
    let d = compile_with(&skeleton("  state v : mV = 0 mV \"v\"; dynamics { d(v)/dt = (v^100)^100 / (1 ms); }"), draft()).unwrap_err();
    assert!(d.iter().any(|x| x.code == Code::DimOverflow), "{d:#?}");
    let d = compile_with(&skeleton("  param a : ms = 1 [1 .. 2] \"x\"; param b : mV = 0 [-5 .. -1] \"y\";"), draft()).unwrap_err();
    assert!(d.iter().any(|x| x.code == Code::DefaultOutOfRange));
    let d = compile_with(&skeleton("  state a : dimensionless = 0 \"a\"; dynamics { d(b)/dt = 0; }"), draft()).unwrap_err();
    assert!(d.iter().any(|x| x.code == Code::UnknownIdentifier));
    let d = compile_with(&skeleton("  state v : mV = 0 \"v\";"), draft()).unwrap_err();
    assert!(d.iter().any(|x| x.code == Code::AssignDim));
    let d = compile_with(&skeleton("  state v : dimensionless = 1 mV^2 \"v\";"), draft()).unwrap_err();
    assert!(!d.is_empty());
    let d = compile_with(&skeleton("  state v : dimensionless = 2 ^ (1 ms) \"v\";"), draft()).unwrap_err();
    assert!(d.iter().any(|x| x.code == Code::NeedDimensionless));
    let d = compile_with(&skeleton("  port in sp : Spikes; on spike v { }"), draft()).unwrap_err();
    assert!(d.iter().any(|x| x.code == Code::UnknownIdentifier));
    let d = compile_with(&skeleton("  port in sp : Current; on spike sp { }"), draft()).unwrap_err();
    assert!(d.iter().any(|x| x.code == Code::BadPortUse));
}

const EL: &str = "  solver exact_linear; max_dt 0.1 ms;";

// 77
#[test]
fn name_too_long() {
    let n = "a".repeat(65);
    let src = skeleton(&format!("  param {n} : ms = 1 \"x\";"));
    let diags = compile_with(&src, draft()).unwrap_err();
    assert_eq!(diags.len(), 1, "{diags:#?}");
    assert_eq!((diags[0].code, diags[0].span.line, diags[0].span.col), (Code::NameTooLong, 4, 9));
    assert_eq!(diags[0].message, format!("name '{n}' is too long (65 characters, limit 64)"));
}

// 78
#[test]
fn bound_port_dimension_mismatch() {
    let msg = "output port 'o' of type Current has dimension current [pA], but state 'o' has dimension voltage [mV]";
    let help = "an output port is bound to the state of the same name and must have its dimension";
    let src = skeleton("  state o : mV = 0 mV \"o\";\n  port out o : Current;");
    let d = expect_one_error(&src, draft(), Code::PortStateDimMismatch, 5, Some(12));
    assert_eq!(d.message, msg);
    assert_eq!(d.help.as_deref(), Some(help));
    let diags = compile_with(&src, draft()).unwrap_err();
    assert!(diags.iter().all(|x| x.code != Code::UnboundOutput));
    let src = skeleton("  port out o : Current;\n  state o : mV = 0 mV \"o\";");
    let d = expect_one_error(&src, draft(), Code::PortStateDimMismatch, 4, Some(12));
    assert_eq!(d.message, msg);
    let diags = compile_with(&src, draft()).unwrap_err();
    assert!(diags.iter().all(|x| x.code != Code::UnboundOutput));
}

// 79
#[test]
fn other_repeats_stay_duplicate_name() {
    let cases = [
        ("  state o : pA = 0 pA \"o\";\n  port out o : Current;\n  port out o : Current;", 6, 12),
        // plan used `s`, which is a reserved unit name; `sv` keeps the same columns
        ("  state sv : dimensionless = 0 \"s\";\n  port out sv : Spikes;", 5, 12),
        ("  state x : pA = 0 pA \"x\";\n  port in x : Current;", 5, 11),
        ("  state o : pA = 0 pA \"o\";\n  port out o : Current;\n  param o : pA = 0 \"p\";", 6, 9),
    ];
    for (body, line, col) in cases {
        let d = expect_one_error(&skeleton(body), draft(), Code::DuplicateName, line, Some(col));
        assert_eq!(d.help.as_deref(), Some("first declared at line 4"), "{body}");
    }
}

// 80
#[test]
fn exact_linear_depends_on_state() {
    let src = with_lines(L2, EL).replacen(
        "\n}\n",
        "\n  state u : mV = 0 mV \"u\";\n  state v : mV = 0 mV \"v\";\n  dynamics { d(v)/dt = (u - v) / (1 ms); }\n}\n",
        1,
    );
    let d = expect_one_error(&src, draft(), Code::NotLinear, 6, Some(24));
    assert_eq!(d.message, "solver exact_linear: the coefficients of d(v)/dt depend on state 'u'");
    assert_eq!(
        d.help.as_deref(),
        Some("exact_linear needs d(x)/dt = a*x + b where a and b use only parameters, inputs, dt and literals")
    );
}

// 81
#[test]
fn exact_linear_depends_on_time() {
    let src = with_lines(L2, EL).replacen(
        "\n}\n",
        "\n  state v : mV = 0 mV \"v\";\n  dynamics { d(v)/dt = (1 mV) * heaviside(t - 5 ms) / (1 ms) - v / (1 ms); }\n}\n",
        1,
    );
    let d = expect_one_error(&src, draft(), Code::NotLinear, 5, Some(24));
    assert_eq!(d.message, "solver exact_linear: the coefficients of d(v)/dt depend on time 't'");
}
