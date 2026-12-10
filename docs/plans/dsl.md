# Plan: lane `dsl` — crate `crates/bionet-dsl`

Audience: a Sonnet executor with no other context. Follow this document literally. Every design
decision is made here; if something seems unspecified, re-read the relevant section before inventing
anything. If a test expectation in this plan turns out to be wrong (e.g. a column count), fix the test
only after recounting by hand and writing the count into a code comment; never change the specified
behaviour to make a wrong test pass.

---

## 0. Ground rules

- Owned path: `crates/bionet-dsl/**` only. Plus append a `## dsl` section to `docs/NEEDS.md` in your
  copy (step 16). Do NOT edit `crates/bionet-core`, `crates/bionet-proto`, `docs/CONTRACT.md`,
  the workspace `Cargo.toml`, or anything else. The workspace already has `members = ["crates/*"]`,
  so the new crate is picked up automatically.
- Frozen types used (from `bionet_core`): `ir::{Expr, BinOp, Cond, ParamDecl, StateDecl, PortDecl,
  Ode, Solver, Effect, Trigger, EventRule, Kind, Differentiable, Didactic, ComponentIr}`,
  `ports::{PortType, PortDir}`, `units::{Dim, Unit}`.
- Dependencies: `bionet-core` (path) only. Dev-dependency: `serde_json` (workspace) for one JSON
  round-trip test. No other crates, no proc-macros of our own, no `build.rs`, no regex.
  Justification: hand-written lexer + recursive-descent parser are ~1500 lines and compile in seconds;
  `serde` is not needed by this crate directly (core already derives it).
- `#![forbid(unsafe_code)]` at the top of `lib.rs`.
- Rust compiles/tests happen only on `dn1` (section 12). Never run `cargo` locally.
- One `.bn` file contains exactly one `component`.

---

## 1. Crate layout

```
crates/bionet-dsl/
  Cargo.toml
  src/
    lib.rs        public API: compile, compile_with, check, Options, Compiled, format_dim, re-exports
    span.rs       Span
    diag.rs       Severity, Code, Diagnostic, render_diagnostics
    lexer.rs      Tok, Token, lex()
    ast.rs        AST types with spans (pub(crate))
    parser.rs     recursive-descent parser -> ComponentAst
    units.rs      PUBLIC: unit table, lookup, parse_unit, to_internal/from_internal; Scale; checked Dim ops
    names.rs      reserved names, ALLOWED_FUNCTIONS + arity, validate_ir (public), levenshtein
    dims.rs       dimension synthesis + lowering of AExpr/ACond -> ir::Expr/ir::Cond
    lower.rs      ComponentAst -> ComponentIr (symbols, value checks, kind rules, linearity, warnings)
    complete.rs   didactic completeness (incomplete_fields, public)
    render.rs     PUBLIC: text + LaTeX rendering of IR
  tests/
    suite/
      main.rs     `mod common; mod valid; mod invalid; mod render; mod props;`
      common.rs   helpers (errors(), skeleton(), assert_close(), Rng)
      valid.rs
      invalid.rs
      render.rs
      props.rs
    fixtures/
      lif.bn
      units_demo.bn
      invalid/dim_mismatch.bn
      invalid/unknown_ident.bn
      invalid/disallowed_fn.bn
      invalid/missing_didactic.bn
      invalid/duplicate_name.bn
      invalid/bad_range.bn
```

Cargo autodiscovers `tests/suite/main.rs` as one test binary named `suite` (one link, per the build
rules). Fixtures are loaded with `include_str!("../fixtures/lif.bn")` from files in `tests/suite/`.
Unit tests live in `#[cfg(test)] mod tests` at the bottom of each `src/*.rs` file.

`Cargo.toml`:
```toml
[package]
name = "bionet-dsl"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
bionet-core = { path = "../bionet-core" }

[dev-dependencies]
serde_json = { workspace = true }
```

---

## 2. Language reference (.bn)

### 2.1 Lexical rules

- Encoding UTF-8. A leading BOM (U+FEFF) is skipped and does not count as a column.
- Whitespace: space, `\t`, `\r`, `\n`. Lines are counted on `\n` only (`\r\n` works; `\r` is plain
  whitespace). Columns are 1-based and count Unicode scalar values (`char`s) since the last `\n`;
  a tab counts as 1 column.
- Comments: `// ...` to end of line; `/* ... */` (not nested). Unterminated block comment -> E0005.
- IDENT: `[A-Za-z_][A-Za-z0-9_]*` (ASCII only). Keywords are NOT separate tokens; the parser matches
  identifier text contextually. The lexer accepts any length; a DECLARED name longer than 64 chars is
  rejected by the parser (2.3 rule 10, E0114), because codegen rejects longer identifiers.
- NUMBER (unsigned): `DIGIT+ ( "." DIGIT+ )? ( [eE] [+-]? DIGIT+ )?`.
  - The `.` is consumed only if the next char is a digit. If the char after `.` is another `.`, stop
    before the first `.` (so `1..200` lexes as `1`, `..`, `200`). If the char after `.` is anything
    else (not digit, not `.`), emit E0004 `malformed number '1.'` with help `write 1.0`, consume the
    `.`, and produce the number token anyway (value of the integer part).
  - The exponent is consumed only if `e`/`E` is followed by a digit, or by `+`/`-` and then a digit.
    Otherwise the number ends before the `e` (so `2em` = NUMBER `2`, IDENT `em`; `1e3ms` = NUMBER 1000,
    IDENT `ms`).
  - Value = `text.parse::<f64>()`. If the result is not finite -> E0507 `number is too large`,
    token value 0.0.
  - `.5` is not a number (`.` alone is E0001).
- STRING: `"` ... `"`; may span lines. Escapes: `\"` `\\` `\n` `\t`. Any other `\x` -> E0003
  `unknown escape sequence '\x'` (help `valid escapes: \" \\ \n \t`), the char is kept literally.
  Missing closing quote -> E0002 `unterminated string literal` spanning from the opening quote to EOF.
- Punctuation tokens: `{ } ( ) [ ] ; : , = += + - * / ^ < <= > >= == != .. ?`
  (`==`, `!=`, `?` exist only so the parser can give good errors). A lone `!` or `.` or any other
  char -> E0001 `unexpected character 'c'`; skip that char and continue lexing.
- The lexer never stops early; it always ends with an `Eof` token whose span is empty at `src.len()`.

### 2.2 Grammar (EBNF)

`"x"` = identifier text or punctuation literally; UPPER = token class. `{ }` = repetition,
`[ ]` = optional.

```ebnf
file          = component EOF ;
component     = "component" IDENT ":" kind "{" { item } "}" ;
kind          = "neuron" | "synapse" | "input" | "plasticity" | "adapter" | "instrument" ;

item          = id_item | version_item | rung_item | diff_item | param | state | port
              | solver_item | maxdt_item | dynamics | on_rule | doc_block | ";" ;   (* stray ';' ignored *)
id_item       = "id" STRING ";" ;
version_item  = "version" STRING ";" ;
rung_item     = "rung" NUMBER ";" ;                       (* integer 0..=255, checked in lower *)
diff_item     = "differentiable" ( "none" | "surrogate" | "exact" ) ";" ;
solver_item   = "solver" ( "exact_linear" | "exp_euler" | "euler" | "rk4" ) ";" ;
maxdt_item    = "max_dt" NUMBER unit ";" ;

param         = "param" IDENT ":" unit "=" signed_num [ range ] [ "live" | "recompile" ] [ strings ] ";" ;
range         = "[" [ signed_num ] ".." [ signed_num ] "]" ;
signed_num    = [ "-" | "+" ] NUMBER ;
state         = "state" IDENT ":" unit "=" expr [ strings ] ";" ;
port          = "port" ( "in" | "out" ) IDENT ":" port_type ";" ;
port_type     = "Spikes" | "Voltage" | "Current" | "Conductance" | "Rate"
              | "Modulator" | "Error" | "Reward" | "Data" ;

dynamics      = "dynamics" "{" { ode } "}" ;
ode           = "d" "(" IDENT ")" "/" "dt" "=" expr ";" ;

on_rule       = "on" trigger "{" { effect } "}" ;
trigger       = "when" cond | "pre" | "post" | "spike" IDENT ;
effect        = "emit" IDENT ";"
              | "refractory" expr ";"
              | IDENT "=" expr ";"
              | IDENT "+=" expr ";" ;

doc_block     = "doc" "{" { doc_field } "}" ;
doc_field     = doc_key strings ";" ;
doc_key       = "one" | "paragraph" | "derivation" | "grounding" | "ref" | "simplifies"
              | "elaborates" | "misconception" | "experiment" | "status" ;
strings       = STRING { STRING } ;                       (* adjacent strings concatenate, no separator *)

unit          = unit_term { ( "*" | "/" ) unit_term } ;
unit_term     = unit_atom [ "^" [ "-" ] NUMBER ] ;         (* exponent must be an integer 1..=127 *)
unit_atom     = IDENT | NUMBER ;                           (* NUMBER must be exactly 1 -> dimensionless *)

expr          = "if" cond "then" expr "else" expr
              | additive ;
additive      = mult { ( "+" | "-" ) mult } ;
mult          = unary { ( "*" | "/" ) unary } ;
unary         = ( "-" | "+" ) unary | power ;
power         = primary [ "^" unary ] ;                   (* right-assoc: a^b^c = a^(b^c); -a^2 = -(a^2) *)
primary       = NUMBER [ UNIT_NAME ]                      (* quantity literal if followed by a unit name *)
              | IDENT "(" [ expr { "," expr } ] ")"       (* call *)
              | IDENT
              | "(" expr ")" ;

cond          = cand { "or" cand } ;
cand          = cnot { "and" cnot } ;
cnot          = "not" cnot | catom ;
catom         = "(" cond ")"                              (* speculative, see 2.3 *)
              | additive relop additive ;
relop         = "<" | "<=" | ">" | ">=" ;
```

`UNIT_NAME` = an IDENT whose text is in the unit table (2.4). Inside expressions a quantity literal
takes exactly ONE unit atom (no compound units): write `(1 mV) / (1 ms)`, not `1 mV/ms`.

Unary `+` produces no AST node. `1` as a unit atom is only valid inside `unit` (declarations and
max_dt), not as a quantity-literal unit.

Items may appear in any order. Required exactly once: `id`, `version`, `rung`, `solver`, `max_dt`.
Optional at most once: `differentiable` (default `none`), `dynamics`, `doc`. Repeatable: `param`,
`state`, `port`, `on`. `live`/`recompile` omitted means `live: false` (recompile).

### 2.3 Parsing rules that are not obvious from the EBNF

1. **Item dispatch**: at item position, if the token is `;` skip it; if it is `}` the component ends;
   if it is an IDENT, dispatch on its text to one of the 12 item keywords; any other IDENT -> E0111;
   any other token -> E0101 (expected `item`).
2. **Speculative cond parentheses** (catom): if the current token is `(`, save `pos`, try to parse
   `"(" cond ")"` with errors captured locally (parser functions return `Result<T, Diagnostic>`; the
   speculative branch just drops the `Err`). Accept the result only if it succeeded AND the next token
   is NOT one of `+ - * / ^ < <= > >=`. Otherwise restore `pos` and parse `additive relop additive`.
   This is O(n²) in paren depth at worst, never exponential (arithmetic parens never speculate).
3. **Relop errors**: in catom, after the left `additive`, if the token is `==` or `!=` -> E0108
   `'==' is not supported; compare with <, <=, > or >=` (with the actual op). Any other non-relop
   -> E0101 expected `comparison operator`.
4. **`?`** anywhere an operator/terminator is expected inside an expression: E0101 with
   expected text from context, plus help `conditional expressions are written 'if c then a else b'`.
   Implementation: in `expect()`, if the found token is `?` attach that help.
5. **Nesting limit**: a `depth` counter incremented on entry to `parse_expr`, `parse_unary`,
   `parse_cnot`, `parse_cond` and decremented on exit. If it exceeds 128 -> E0112
   `expression nested too deeply (limit 128)` and return `Err` (prevents stack overflow).
6. **Quantity literal**: in `primary`, after a NUMBER, if the next token is an IDENT with
   `units::is_unit_name(text)` -> consume it and produce `ExprKind::Qty(value, unit_ident)`.
7. **Spans**: every AST node has a `Span`. Binary node span = `join(lhs.span, rhs.span)`. Unary node
   span = from the `-` to the operand end. Call span = from name start to `)` end. A parenthesized
   expression returns the inner node with its span widened to include both parens. `If` span = from
   `if` to end of the else branch. Cmp span = join of both operands.
8. **Unit label**: the text of the unit as written, with all whitespace removed:
   `src[unit.span].chars().filter(|c| !c.is_whitespace()).collect()` (e.g. `mV / ms` -> `"mV/ms"`).
9. **Strings**: `strings` concatenates adjacent STRING tokens with no separator.
10. **Reserved names** (checked in the parser where a NEW name is declared: component name, param,
    state, port): `if then else and or not t dt idx pop_size emit refractory` (`idx`, `pop_size`:
    CONTRACT A1), every unit name (2.4), every allowed function name (2.6). Violation -> E0109 `'dt' is reserved and cannot be used as a name`.
    All other keywords are contextual and may be used as names (e.g. `param d`, `param rate`).
    At the same four places, a name longer than 64 chars (`name.len() > 64`; IDENT is ASCII so bytes =
    chars) -> E0114 `name '{name}' is too long (65 characters, limit 64)` at the name. Exactly 64 is
    accepted. E0114 is an E01xx code, so (like E0109) it stops the pipeline before lowering.
11. **ODE statement**: expect IDENT with text `d` (else E0101 expected `'d(<state>)/dt'`), `(`,
    IDENT (target), `)`, `/`, IDENT with text `dt` (else E0101 expected `'dt'`), `=`, expr, `;`.
12. **Effect dispatch**: IDENT `emit` -> emit; IDENT `refractory` -> refractory; other IDENT then `=`
    -> assign, `+=` -> add-to, else E0101 expected `'=' or '+='`.
13. **rung**: NUMBER token; store `(value, span)`; validated in lower.
14. **Trailing input**: after the closing `}` of the component, any token other than `Eof` -> E0110
    `unexpected input after the end of the component` (one diagnostic, at that token).
15. **Error recovery** (so several syntax errors are reported in one run):
    - Item level: on `Err`, push the diagnostic, then skip tokens tracking brace depth `d = 0`:
      `{` -> d+=1; `}` -> if d==0 stop WITHOUT consuming (it closes the component), else d-=1 and if
      d==0 now, consume it and stop; `;` with d==0 -> consume and stop; `Eof` -> stop.
    - Statement level inside `dynamics`/`on`/`doc` blocks: on `Err`, push, skip until `;` at depth 0
      (consume) or `}` at depth 0 (do not consume) or `Eof`.
    - Stop collecting after 100 diagnostics.
16. **Found-token text** in messages: IDENT -> `'name'`; NUMBER -> `number '20'` (source text);
    STRING -> `string`; punctuation -> `'{'` etc.; `Eof` -> E0102 instead of E0101:
    `unexpected end of file, expected X`.
17. **Kind / solver / differentiable / port type / doc key / trigger** words that do not match
    -> E0103 / E0104 / E0105 / E0106 / E0107 / E0113 (messages in section 6) at that word.
18. **unit exponent**: after `^`, optional `-`, then a NUMBER that is an integer in 1..=127, else
    E0101 expected `integer exponent`.
19. `port` direction word must be `in` or `out`, else E0101 expected `'in' or 'out'`.
20. Every statement terminator is `expect(Tok::Semi, "';'")`. Example: `param a : ms = 1 "x"` followed
    by `param b ...` on the next line gives E0101 `expected ';', found 'param'` (the optional-strings
    loop simply ends when the next token is not a STRING; it is never listed as expected).
21. In `primary`, an IDENT whose text is one of `if then else and or not` is NOT a variable: return
    E0101 expected `expression`. (This is what makes the speculative branch of rule 2 fail cleanly on
    `(if c then a else b) < x`, after which the arithmetic branch parses `( expr )` where `expr`
    accepts `if`.)

### 2.4 Unit table

Internal units (CONTRACT): time ms, voltage mV, current pA, conductance nS, capacitance pF,
rate 1/ms. `to_internal` multiplies a value written in the unit to get the internal value.

| name            | Dim                   | to_internal | exact Scale (num/den) |
|-----------------|-----------------------|-------------|-----------------------|
| `ms`            | TIME `[1,0,0]`        | 1           | 1/1                   |
| `s`             | TIME                  | 1000        | 1000/1                |
| `mV`            | VOLTAGE `[0,1,0]`     | 1           | 1/1                   |
| `V`             | VOLTAGE               | 1000        | 1000/1                |
| `pA`            | CURRENT `[0,0,1]`     | 1           | 1/1                   |
| `nA`            | CURRENT               | 1000        | 1000/1                |
| `nS`            | CONDUCTANCE `[0,-1,1]`| 1           | 1/1                   |
| `uS`            | CONDUCTANCE           | 1000        | 1000/1                |
| `pF`            | CAPACITANCE `[1,-1,1]`| 1           | 1/1                   |
| `nF`            | CAPACITANCE           | 1000        | 1000/1                |
| `Hz`            | RATE `[-1,0,0]`       | 0.001       | 1/1000                |
| `kHz`           | RATE                  | 1           | 1/1                   |
| `dimensionless` | NONE `[0,0,0]`        | 1           | 1/1                   |

Coherence check (documented in core): pA/pF = mV/ms, nS·mV = pA, pF/nS = ms. These all hold
dimensionally with the Dim exponents; nothing extra to implement.

`Scale { num: f64, den: f64 }`; `apply(x) = x * num / den`; compound: `a*b -> (a.num*b.num, a.den*b.den)`,
`a/b -> (a.num*b.den, a.den*b.num)`, `a^n` (n>0) -> `(num^n, den^n)`, `a^-n` -> `(den^n, num^n)`.
The public `Unit.to_internal` is `num / den`. Always convert values via `Scale::apply` (multiply by
the integer factor, then divide), never by multiplying with `0.001` — `10 * 0.001` is not guaranteed
to equal `10 / 1000`.

The unit atom `1` (NUMBER exactly 1.0) means dimensionless with scale 1/1, so `1/ms` is a rate with
scale 1/1 and `1/s` a rate with scale 1/1000.

### 2.5 Didactic (doc block) mapping

| doc key         | Didactic field   | multiplicity | required for completeness |
|-----------------|------------------|--------------|---------------------------|
| `one`           | `one_sentence`   | once         | yes (non-empty after trim) |
| `paragraph`     | `paragraph`      | once         | yes |
| `derivation`    | `derivation`     | once         | yes |
| `grounding`     | `grounding`      | once         | yes |
| `ref`           | `references`     | repeat (push)| yes (>= 1 non-empty) |
| `simplifies`    | `simplifies`     | repeat       | no (each must be a valid id, E0505) |
| `elaborates`    | `elaborates`     | repeat       | no (each must be a valid id, E0505) |
| `misconception` | `misconceptions` | repeat       | yes (>= 1 non-empty) |
| `experiment`    | `experiments`    | repeat       | no |
| `status`        | `status`         | once         | yes; must be exactly one of `established biology`, `useful abstraction`, `engineering trick` (otherwise E0508 always, even in draft mode) |

Also required for completeness: every `param` and every `state` has a non-empty (trimmed) doc string.
A `once` key given twice -> E0203. No doc block at all -> `Didactic::default()` (completeness fails).

### 2.6 Allowed functions (whitelist; exactly the list in `ir.rs`)

| name        | arity | argument dims                      | result dim |
|-------------|-------|------------------------------------|------------|
| `exp`       | 1     | NONE                               | NONE |
| `ln`        | 1     | NONE                               | NONE |
| `tanh`      | 1     | NONE                               | NONE |
| `sigmoid`   | 1     | NONE                               | NONE |
| `sqrt`      | 1     | any with all exponents even        | each exponent / 2 |
| `abs`       | 1     | any                                | same |
| `heaviside` | 1     | any                                | NONE |
| `min`       | 2     | both equal                         | that dim |
| `max`       | 2     | both equal                         | that dim |
| `clamp`     | 3     | all three equal (x, lo, hi)        | that dim |
| `pow`       | 2     | same rules as `^` (2.7)            | as `^` |
| `sin`       | 1     | NONE                               | NONE (A1) |
| `cos`       | 1     | NONE                               | NONE (A1) |
| `rand_uniform` | 1  | a bare name of a parameter with dim NONE (the seed) | NONE (A1); uniform [0, 1) |
| `rand_normal`  | 1  | same                               | NONE (A1); standard normal |
| `rand_shared`  | 1  | same                               | NONE (A1); uniform [0, 1), identical for all instances |

`pub const ALLOWED_FUNCTIONS: [(&str, usize); 16]` in this order:
`exp, ln, sqrt, abs, min, max, pow, tanh, sigmoid, heaviside, clamp, sin, cos, rand_uniform, rand_normal, rand_shared`.
**Amendment A1** (lane L-whitelist, `docs/plans/l-whitelist.md`; CONTRACT A1): `sin`, `cos` and the three counter-based
draws were added at the end; `pub const RNG_FUNCTIONS = ["rand_uniform", "rand_normal", "rand_shared"]`,
`pub fn is_rng_function`, `pub const INSTANCE_VARS = ["idx", "pop_size"]`. The `rand_*` argument is checked before
generic synthesis: it must be `Var(n)` resolving to a parameter of dimension NONE, else **E0303** (the parameter is
then marked used). Reserved builtin variables `idx` (0-based instance index) and `pop_size` (number of instances)
are dimensionless and, unlike `t`/`dt`, allowed in state init expressions; `rand_*` are allowed in inits too. The
draw semantics (keys, sites, steps) are fixed by codegen loader contract 0.9; the DSL only checks shape and units.
`validate_ir` knows `idx`/`pop_size` and reports `seed of '{f}' must be a dimensionless parameter name`.
Any other call name -> E0301 (special help for `log`: `use 'ln' for the natural logarithm`;
otherwise help `allowed functions: exp, ln, sqrt, abs, min, max, pow, tanh, sigmoid, heaviside, clamp`).
Wrong arg count -> E0302. The IR keeps `Call("pow", ..)` as a call (no normalisation to `BinOp::Pow`).

### 2.7 Dimension rules (synthesis algorithm)

All dims are known from declarations, so "inference" is bottom-up synthesis with no unknowns.
`synth(e) -> Option<Dim>`; `None` = poisoned (an error was already reported in this subtree).
Rule: if any operand is `None`, return `None` WITHOUT a new diagnostic (prevents cascades).
Rule: a node at which a diagnostic is reported also returns `None` (e.g. `exp(v)` with v a voltage
reports E0404 once and the call is `None`, so the enclosing ODE check stays silent).
All Dim arithmetic uses checked helpers in `units.rs` (`dmul`, `ddiv`, `dpow(d, n: i32)`,
`dhalf`) returning `Option<Dim>`; overflow beyond i8 -> E0406 `dimension exponent overflow`.
NEVER call `Dim::mul/div/pow` from core directly: they use plain `+`/`*` on i8 and panic on overflow
in debug builds.

| node | rule |
|---|---|
| `Num(x)` | NONE |
| `Qty(x, u)` | dim(u); lowered value `Scale(u).apply(x)` -> `Expr::Num` |
| `Var(name)` | param/state: declared dim; input port: `PortType::dim()`, but `Spikes` input -> E0208; unbound output port -> E0208 (a bound out port resolves to its state, 3.9); `t`, `dt` -> TIME; otherwise E0201 (with suggestion) |
| `Neg(a)` | dim(a) |
| `Add/Sub(a,b)` | dims equal -> that dim; else E0401 (op `+`/`-`) |
| `Mul(a,b)` | dmul |
| `Div(a,b)` | ddiv |
| `Pow(a,b)` / `pow(a,b)` | if dim(a)==NONE: dim(b) must be NONE (else E0404 `exponent must be dimensionless, got R`), result NONE. Else b must be an integer literal: AST `Num(n)` or `Neg(Num(n))` with `n.fract()==0` and `|n| <= 127` (else E0405), result `dpow(dim(a), ±n)` |
| `Call(f, args)` | not whitelisted -> E0301 (args are NOT synthesised); wrong arity -> E0302 (args not synthesised); else synth all args, apply table 2.6 (E0404 for non-dimensionless args of exp/ln/tanh/sigmoid/sin/cos; `rand_*`: E0303 rule above; E0407 for odd sqrt, E0401 with op = function name for min/max/clamp mismatches, comparing arg 1 with the first differing arg) |
| `If(c, a, b)` | check cond; dim(a)==dim(b) else E0401 (op `if/else`); result dim(a) |
| `Cmp(op, a, b)` | dims equal else E0401 (op `<`,`<=`,`>`,`>=`) |
| `And/Or/Not` | check children |

Statement-level checks:
- **ODE** `d(x)/dt = rhs`: x must be a declared state (unknown -> E0201, other symbol -> E0206).
  Expected dim `E = ddiv(dim(x), TIME)`. If `synth(rhs) = Some(R)` and `R != E` -> E0403 at rhs span.
  One ODE per state (second one -> E0205 at the target ident of the second ODE).
- **State init**: may reference only params, `idx`, `pop_size` (A1) and literals (Num/Qty). A Var that is a state, port,
  `t` or `dt` -> E0210 (span = that Var). Then dim(init) must equal dim(state) else E0402.
- **Assign / AddTo**: target must be a state (E0201 / E0206); dim(value) == dim(state) else E0402.
- **Refractory**: dim must be TIME else E0408; only allowed when kind == Neuron (else E0209).
- **Emit p**: p must be a declared `out` port of type `Spikes` (unknown -> E0201, else E0208).
- **Trigger** `when c`: check cond. `pre`/`post`: kind must be Synapse or Plasticity (else E0209 at
  the `pre`/`post` word). `spike p`: p must be a declared `in` port of type `Spikes` (E0201/E0208).
- **max_dt**: unit dim must be TIME (E0408 at unit span); value after scaling must be > 0 (E0506).
- **Param**: unit must resolve (E0207 per unknown atom); `default` stored as `Scale.apply(default)`;
  range checks use SOURCE values: if both bounds given and `!(min < max)` -> E0501 (and skip the next
  check); default outside `[min, max]` (inclusive; missing bound = unbounded) -> E0502 at default span.
  Any scaled value non-finite -> E0507.
- **State**: unit must resolve.

### 2.8 Exact-linear check (E0509)

Only when `solver exact_linear`. This check is IDENTICAL to codegen's ExactLinear admissibility
(codegen plan §5.2 `lin` + §5.3); anything dsl accepts, codegen must accept, and vice versa. It runs
in lower on the LOWERED `ir::Expr` rhs (quantity literals already scaled to `Num`), for each ODE in
source order whose target is a state and whose rhs synthesised to `Some(_)` (no error inside it;
poisoned rhs are skipped, pitfall 17). Implement as private functions in `lower.rs`:

1. Simplifying constructors (copy codegen §4.1 exactly). `is_zero(e)` ⇔ `e == Num(c)` with `c == 0.0`
   (true for `-0.0`); `is_one(e)` ⇔ `Num(c)` with `c == 1.0`; `num(c)` = `Num(0.0)` if `c == 0.0`
   else `Num(c)`.
   - `add(x,y)`: both Num -> `num(a+b)`; `is_zero(x)` -> y; `is_zero(y)` -> x; else `Bin(Add,x,y)`.
   - `sub(x,y)`: both Num -> `num(a-b)`; `is_zero(y)` -> x; `is_zero(x)` -> `neg(y)`; else `Bin(Sub,x,y)`.
   - `mul(x,y)`: both Num -> `num(a*b)`; `is_zero(x) || is_zero(y)` -> `Num(0.0)`; `is_one(x)` -> y;
     `is_one(y)` -> x; else `Bin(Mul,x,y)`.
   - `div(x,y)`: both Num and `b != 0.0` -> `num(a/b)`; `is_zero(x)` -> `Num(0.0)`; `is_one(y)` -> x;
     else `Bin(Div,x,y)`.
   - `neg(x)`: `Num(c)` -> `num(-c)`; `Neg(y)` -> y; else `Neg(x)`.
   No folding of `Pow` or `Call`.
2. `contains_var(e, name)` (recurses into `If` conditions).
3. `lin(e, x) -> Option<(Expr, Expr)>` meaning `e ≡ a·x + b`, structural recursion:
   | `e` | result |
   |---|---|
   | `Num(c)` | `(Num(0.0), num(c))` |
   | `Var(x)` | `(Num(1.0), Num(0.0))` |
   | `Var(other)` | `(Num(0.0), Var(other))` |
   | `Neg(u)` | `(neg(a_u), neg(b_u))` |
   | `Bin(Add,u,v)` | `(add(a_u,a_v), add(b_u,b_v))` |
   | `Bin(Sub,u,v)` | `(sub(a_u,a_v), sub(b_u,b_v))` |
   | `Bin(Mul,u,v)` | if `is_zero(a_u)`: `(mul(b_u,a_v), mul(b_u,b_v))`; else if `is_zero(a_v)`: `(mul(a_u,b_v), mul(b_u,b_v))`; else `None` |
   | `Bin(Div,u,v)` | if `!contains_var(v,x)`: `(div(a_u,v), div(b_u,v))`; else `None` |
   | `Bin(Pow,u,v)` | if neither contains x: `(Num(0.0), e.clone())`; else `None` |
   | `Call(..)` (incl. `pow`) | if no arg contains x: `(Num(0.0), e.clone())`; else `None` |
   | `If(c,u,v)` | if none of c, u, v contains x: `(Num(0.0), e.clone())`; else `None` |
   (Codegen pow-normalizes `Call("pow")` to `Bin(Pow)` first; both rows give the same verdict and the
   same variable set, so dsl does not normalize.)
4. Verdict for ODE `d(x)/dt = rhs`:
   - `lin(rhs, x) == None` -> E0509 form 1 `solver exact_linear needs d(x)/dt to be affine in x`.
   - Else collect every Var in `a` and in `b` (recursing into `If` conditions). If any is a state
     (any state of the component, with or without an ODE; bound out-port names are states) -> E0509
     form 2 `solver exact_linear: the coefficients of d(x)/dt depend on state 'y'` with y = the
     lexicographically smallest such state name (codegen's BTreeSet order).
   - Else if any is `t` -> E0509 form 3 `solver exact_linear: the coefficients of d(x)/dt depend on
     time 't'`.
   - Params, non-Spikes input ports, `dt` and literals are allowed in `a` and `b` (inputs are held
     constant over a step, so the propagator is exact).
   At most one E0509 per ODE, at the rhs span. Forms 2 and 3 carry help
   `exact_linear needs d(x)/dt = a*x + b where a and b use only parameters, inputs, dt and literals`.

Worked verdicts (tests 14, 62, 80-82): `-g/tau` -> accepted (a = `Div(Num(-1), Var tau)`, b = `Num 0`);
`v * v / (1 mV) / (1 ms)` -> form 1; `(u - v) / (1 ms)` with state u -> form 2 (b = `Var u`);
`(1 mV) * heaviside(t - 5 ms) / (1 ms) - v / (1 ms)` -> form 3; `(v - v) * v / (1 mV) / (1 ms)` ->
accepted (a_u simplifies to `Num 0`), exactly as codegen.

---

## 3. Data structures

### 3.1 span.rs
```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Span { pub start: usize, pub end: usize, pub line: u32, pub col: u32 } // byte offsets; line/col of start, 1-based
impl Span { pub fn join(self, other: Span) -> Span /* start/line/col of self, end of other */ }
```

### 3.2 lexer.rs (pub(crate))
```rust
pub(crate) enum Tok { Ident(String), Num(f64), Str(String),
    LBrace, RBrace, LParen, RParen, LBracket, RBracket, Semi, Colon, Comma,
    Eq, PlusEq, Plus, Minus, Star, Slash, Caret, Lt, Le, Gt, Ge, EqEq, NotEq, DotDot, Question, Eof }
pub(crate) struct Token { pub tok: Tok, pub span: Span }
pub(crate) fn lex(src: &str) -> (Vec<Token>, Vec<Diagnostic>);
```
Derive `Clone, Debug, PartialEq` on both.

### 3.3 ast.rs (pub(crate)); derive `Clone, Debug, PartialEq`
```rust
pub(crate) struct Ident { pub name: String, pub span: Span }
pub(crate) struct SignedNum { pub value: f64, pub span: Span }          // sign included
pub(crate) struct UnitAtom { pub name: Ident, pub exp: i32 }            // name "1" for the numeric atom
pub(crate) struct UnitExpr { pub atoms: Vec<UnitAtom>, pub label: String, pub span: Span } // '/' negates the exponent of the following term
pub(crate) enum CmpOp { Lt, Le, Gt, Ge }
pub(crate) enum ExprKind { Num(f64), Qty(f64, Ident), Var(String), Neg(Box<AExpr>),
    Bin(BinOp, Box<AExpr>, Box<AExpr>), Call(Ident, Vec<AExpr>), If(Box<ACond>, Box<AExpr>, Box<AExpr>) }
pub(crate) struct AExpr { pub kind: ExprKind, pub span: Span }
pub(crate) enum CondKind { Cmp(CmpOp, AExpr, AExpr), And(Box<ACond>, Box<ACond>), Or(Box<ACond>, Box<ACond>), Not(Box<ACond>) }
pub(crate) struct ACond { pub kind: CondKind, pub span: Span }
pub(crate) struct RangeAst { pub min: Option<SignedNum>, pub max: Option<SignedNum>, pub span: Span } // span '['..']'
pub(crate) struct ParamAst { pub name: Ident, pub unit: UnitExpr, pub default: SignedNum, pub range: Option<RangeAst>, pub live: bool, pub doc: String }
pub(crate) struct StateAst { pub name: Ident, pub unit: UnitExpr, pub init: AExpr, pub doc: String }
pub(crate) struct PortAst { pub dir: PortDir, pub name: Ident, pub ty: PortType }
pub(crate) struct OdeAst { pub target: Ident, pub rhs: AExpr }
pub(crate) enum EffectAst { Assign { target: Ident, value: AExpr }, AddTo { target: Ident, value: AExpr },
    Emit { port: Ident }, Refractory { duration: AExpr, kw: Span } }
pub(crate) enum TriggerAst { When(ACond), Pre(Span), Post(Span), Spike(Ident) }
pub(crate) struct EventAst { pub trigger: TriggerAst, pub effects: Vec<EffectAst> }
pub(crate) struct DocFieldAst { pub key: Ident, pub text: String, pub span: Span }
pub(crate) struct DocAst { pub kw: Span, pub fields: Vec<DocFieldAst> }
pub(crate) struct ComponentAst {
    pub name: Ident, pub kind: Kind,
    pub id: Option<(String, Span)>, pub version: Option<(String, Span)>, pub rung: Option<(f64, Span)>,
    pub differentiable: Option<(Differentiable, Span)>, pub solver: Option<(Solver, Span)>,
    pub max_dt: Option<(f64, Span, UnitExpr)>,        // value as written + its span
    pub params: Vec<ParamAst>, pub states: Vec<StateAst>, pub ports: Vec<PortAst>,
    pub dynamics: Option<(Vec<OdeAst>, Span)>, pub events: Vec<EventAst>, pub doc: Option<DocAst>,
}
```
Duplicate `once` items (id, version, rung, differentiable, solver, max_dt, dynamics, doc) are detected
in the parser: keep the first, emit E0203 `duplicate 'solver'` (help `first given at line N`) at the
keyword of the second. Duplicate once-only doc keys likewise (detected in lower).

### 3.4 diag.rs
```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub enum Severity { Error, Warning }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub enum Code { /* one variant per row of section 6 */ }
impl Code { pub fn as_str(self) -> &'static str /* "E0401" */; pub fn severity(self) -> Severity /* W* -> Warning */;
            pub fn is_syntax(self) -> bool /* E00xx or E01xx */ }
#[derive(Clone, Debug, PartialEq)]
pub struct Diagnostic { pub code: Code, pub severity: Severity, pub message: String, pub span: Span, pub help: Option<String> }
impl Diagnostic { pub fn new(code: Code, span: Span, message: impl Into<String>) -> Self; pub fn with_help(self, h: impl Into<String>) -> Self }
impl std::fmt::Display for Diagnostic // "{line}:{col}: {error|warning}[{code}]: {message}"
pub fn render_diagnostics(src: &str, file: &str, diags: &[Diagnostic]) -> String;
```
Variant names: `UnexpectedChar, UnterminatedString, BadEscape, BadNumber, UnterminatedComment,
UnexpectedToken, UnexpectedEof, UnknownKind, UnknownSolver, UnknownDifferentiable, UnknownPortType,
UnknownDocField, EqualityNotSupported, ReservedName, TrailingInput, UnknownItem, NestingTooDeep,
UnknownTrigger, NameTooLong, UnknownIdentifier, DuplicateName, DuplicateField, MissingField, DuplicateOde,
NotAState, UnknownUnit, BadPortUse, NotAllowedForKind, InitNotConstant, PortStateDimMismatch,
DisallowedFunction, WrongArity,
DimMismatch, AssignDim, OdeDim, NeedDimensionless, NonIntegerExponent, DimOverflow, OddSqrt,
ExpectedDim, BadRange, DefaultOutOfRange, BadRung, BadVersion, BadId, BadMaxDt, NonFinite, BadStatus,
NotLinear, MissingDidactic, MissingParamDoc, MissingStateDoc, UnusedParam, UnusedInput, UnboundOutput`.

`render_diagnostics` exact format, per diagnostic (P = as many spaces as the line number has decimal
digits). Each block is these lines, each terminated by `\n`; blocks are joined with one extra `"\n"`:
```
line 1: "{error|warning}[{code}]: {message}"
line 2: P + "--> " + "{file}:{line}:{col}"
line 3: P + " |"
line 4: "{line}" + " | " + source line (without trailing \r / \n)
line 5: P + " | " + (col-1 spaces) + carets
line 6: P + " = help: " + help              (only if help is Some)
```
Carets: one `^` per char from `span.start` to `min(span.end, end of that line)`, at least 1.

### 3.5 lib.rs public API
```rust
#![forbid(unsafe_code)]
pub mod render;
pub mod units;
mod ast; mod complete; mod diag; mod dims; mod lexer; mod lower; mod names; mod parser; mod span;

pub use complete::incomplete_fields;
pub use diag::{render_diagnostics, Code, Diagnostic, Severity};
pub use names::{validate_ir, ALLOWED_FUNCTIONS};
pub use span::Span;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options { pub require_complete: bool }
impl Default for Options { fn default() -> Self { Options { require_complete: true } } }

#[derive(Clone, Debug, PartialEq)]
pub struct Compiled { pub ir: bionet_core::ir::ComponentIr, pub warnings: Vec<Diagnostic> }

/// Parse, check and lower; refuses unfinished components.
pub fn compile(src: &str) -> Result<Compiled, Vec<Diagnostic>>;              // = compile_with(src, Options::default())
/// Err contains ALL diagnostics (errors and warnings), sorted.
pub fn compile_with(src: &str, opts: Options) -> Result<Compiled, Vec<Diagnostic>>;
/// Editor helper: every diagnostic compile() would produce (errors + warnings), sorted. Empty = clean.
pub fn check(src: &str) -> Vec<Diagnostic>;
/// Human-readable dimension, see 3.8.
pub fn format_dim(d: bionet_core::units::Dim) -> String;
```

**Pipeline of `compile_with`** (exact):
1. `lex(src)` -> tokens, lex diags.
2. `parser::parse(src, &tokens)` -> `(Option<ComponentAst>, Vec<Diagnostic>)`.
3. If any diagnostic so far has `code.is_syntax()` or the AST is `None` -> return `Err(sorted all)`.
4. `lower::lower(src, &ast)` -> `(ComponentIr, Vec<Diagnostic>)` (errors + warnings).
5. If any error -> `Err(sorted all)`.
6. If `opts.require_complete`: `complete::check(&ast, &ir)` -> diags; if any -> `Err(sorted(those + warnings))`.
7. `Ok(Compiled { ir, warnings: sorted warnings })`.
Sorting: stable sort by `(span.start, span.end, code.as_str())`. Truncate to 100.

### 3.6 units.rs (public)
```rust
pub fn lookup(name: &str) -> Option<Unit>;          // table units only; Unit{name, dim, to_internal: num/den}
pub fn all() -> Vec<Unit>;                          // the 13 units in table order
pub fn is_unit_name(name: &str) -> bool;
pub fn parse_unit(label: &str) -> Option<Unit>;     // compound labels as produced by 2.3.8: "mV/ms", "nS*mV", "ms^-1", "1/s"; name = label
pub fn to_internal(value: f64, label: &str) -> Option<f64>;    // value * num / den
pub fn from_internal(value: f64, label: &str) -> Option<f64>;  // value * den / num  (for the GUI)
#[derive(Clone, Copy, Debug, PartialEq)] pub(crate) struct Scale { pub num: f64, pub den: f64 }
pub(crate) fn scale_of(name: &str) -> Option<(Dim, Scale)>;
pub(crate) fn dmul(a: Dim, b: Dim) -> Option<Dim>; pub(crate) fn ddiv(a: Dim, b: Dim) -> Option<Dim>;
pub(crate) fn dpow(a: Dim, n: i32) -> Option<Dim>; pub(crate) fn dhalf(a: Dim) -> Option<Dim>; // None if any exponent odd
```
`parse_unit` uses a tiny dedicated char-level parser over the label (same grammar as `unit`,
whitespace not allowed), sharing `scale_of` for atoms.

### 3.7 names.rs
```rust
pub const ALLOWED_FUNCTIONS: [(&str, usize); 11];
pub(crate) fn is_reserved(name: &str) -> bool;
pub(crate) fn function_arity(name: &str) -> Option<usize>;
pub(crate) fn levenshtein(a: &str, b: &str) -> usize;
pub(crate) fn suggest<'a>(name: &str, candidates: &[&'a str]) -> Option<&'a str>; // min distance <= 2, != name; ties -> first
/// Defense in depth for IR that did not come from text (JSON, documents). No dims. Traversal order:
/// state inits, ODEs (target then rhs), events (trigger then effects in order).
pub fn validate_ir(ir: &ComponentIr) -> Vec<String>;
```
`validate_ir` messages: `function 'sin' is not allowed`, `function 'exp' takes 1 argument(s), got 2`,
`unknown variable 'x'` (Var not a param/state/non-Spikes input port/`t`/`dt`), `'x' is not a state`
(ODE/Assign/AddTo target), `'p' is not an output spike port` (Emit), `'p' is not an input spike port`
(OnInputSpike).

### 3.8 format_dim
Named dims: NONE -> `dimensionless`; TIME -> `time [ms]`; VOLTAGE -> `voltage [mV]`;
CURRENT -> `current [pA]`; CONDUCTANCE -> `conductance [nS]`; CAPACITANCE -> `capacitance [pF]`;
RATE -> `rate [1/ms]`. Otherwise generic, factor order voltage (`mV`), current (`pA`), time (`ms`):
numerator = positive exponents as `u` or `u^n`, joined by `*`, or `1` if none; denominator = negative
exponents (absolute) likewise. No denominator -> numerator; one factor -> `num/den`; more ->
`num/(d1*d2)`. Examples: `[-1,1,0]` -> `mV/ms`; `[0,2,0]` -> `mV^2`; `[-2,0,0]` -> `1/ms^2`;
`[0,-1,0]` -> `1/mV`; `[1,1,0]` -> `mV*ms`; `[-1,-1,1]` -> `pA/(mV*ms)`.

### 3.9 lower.rs symbol table
```rust
enum SymKind { Param, State, InPort(PortType), OutPort(PortType), Builtin }
struct Sym { kind: SymKind, dim: Dim, span: Span }
// HashMap<String, Sym> for lookup + Vec<String> of names in declaration order (for suggestions).
// bound_outputs: HashSet<String> = names of out ports bound to a state (see below).
```
Insertion order: all params, states and ports merged and sorted by `name.span.start` (i.e. true
source order across kinds). Builtins `t`, `dt` are pre-inserted (Builtin, TIME); they can never
collide because the parser already rejects them as reserved. A name already present -> E0202 at the
new (later) name, help
`first declared at line N`; the first declaration wins. Suggestion candidates for E0201: all declared
params, states, input ports of non-Spikes type, plus `t`, `dt`, in declaration order.
Usage set (`HashSet<String>`): every Var resolved anywhere, plus every `on spike p` port.

**Output-port binding (the one allowed repeat).** A non-Spikes `out` port may share its name with a
state, in either source order (codegen §3.2 step 3; julia-engine D3: the port's value is the state).
When the second member of such a pair is inserted (existing entry is `State` and the new decl is a
non-Spikes `out` port, or existing is a non-Spikes `OutPort` not yet bound and the new decl is a
state):
- If `PortType::dim()` of the port == the state's dim -> the pair binds, no diagnostic.
- Else -> E0211 `output port 'p' of type T has dimension P, but state 'p' has dimension S` at the
  PORT name (regardless of which of the two was declared first), help
  `an output port is bound to the state of the same name and must have its dimension`.
In both cases the table entry becomes `Sym { kind: State, dim: <state dim>, span: <state name span> }`
(so every read of the name resolves to the state, with no E0208/E0206 cascade) and the name is added
to `bound_outputs`. Every other repeat stays E0202 (help = line of the FIRST declaration of the
name): a third declaration of a bound name (any kind, including a second out port), a Spikes out
port, an in port or a param sharing a state's name, two states, two ports, etc.

Lowering output order: params, states, ports, odes, events all in source order. A bound pair appears
in BOTH lists: its `StateDecl` in `states` and its `PortDecl { name, dir: Out, ty }` in `ports`
(codegen §3.2 steps 3 and 7 require exactly this). `ComponentIr.name` = component identifier;
`differentiable` default `None`; doc fields per 2.5.

Value checks in lower: `id` must match `segment ("." segment)+` with segment = `[a-z][a-z0-9_]*`
(E0505 at the string), same for every `simplifies`/`elaborates` entry (E0505 at the doc field span);
`version` must be three non-empty all-ASCII-digit segments joined by `.` (E0504); `rung` must be
integral and in 0..=255 (E0503); missing required items -> E0204 at the component name span, one per
missing item, in the order id, version, rung, solver, max_dt; `status` (if given) must be valid (E0508).

Warnings (only emitted by lower, never fail compilation):
- W0701 `parameter 'p' is never used` at the param name.
- W0702 `input port 'p' is never used` at the port name.
- W0703 `output port 'p' of type Current is not bound to a state` (help `declare a state named 'p'
  with dimension current [pA]; code generation rejects unbound output ports`) for every `out` port
  whose type is not `Spikes` and whose name is NOT in `bound_outputs` (type printed with `{:?}`,
  dimension with `format_dim(PortType::dim())`). A bound out port gets no W0703.

### 3.10 complete.rs
```rust
/// Field paths that make the component "unfinished", in this order:
/// didactic.one_sentence, didactic.paragraph, didactic.derivation, didactic.grounding,
/// didactic.references, didactic.misconceptions, didactic.status (missing OR not one of the 3 values),
/// then "param.<name>.doc" per param, then "state.<name>.doc" per state.
pub fn incomplete_fields(ir: &ComponentIr) -> Vec<String>;
pub(crate) fn check(ast: &ComponentAst, ir: &ComponentIr) -> Vec<Diagnostic>;
```
`check` maps each path to a diagnostic: didactic paths -> E0601
`component is unfinished: missing didactic field 'derivation'` using SOURCE key names
(`one, paragraph, derivation, grounding, ref, misconception, status`), span = doc keyword (or the
component name if there is no doc block); param doc -> E0602
`component is unfinished: parameter 'tau' has no description` at the param name, help
`add a string before ';', e.g. param tau_m : ms = 20 "Membrane time constant.";`;
state doc -> E0603 `component is unfinished: state 'v' has no description` at the state name.

### 3.11 render.rs (public)
```rust
pub fn var_latex(name: &str) -> String;
pub fn expr_text(e: &Expr) -> String;        pub fn expr_latex(e: &Expr) -> String;
pub fn cond_text(c: &Cond) -> String;        pub fn cond_latex(c: &Cond) -> String;
pub fn ode_text(o: &Ode) -> String;          pub fn ode_latex(o: &Ode) -> String;
pub fn effect_text(e: &Effect) -> String;    pub fn effect_latex(e: &Effect) -> String;
pub fn trigger_text(t: &Trigger) -> String;  pub fn trigger_latex(t: &Trigger) -> String;
pub fn event_text(r: &EventRule) -> String;  pub fn event_latex(r: &EventRule) -> String;
#[derive(Clone, Debug, PartialEq, Eq)] pub struct Equations { pub text: Vec<String>, pub latex: Vec<String> }
pub fn equations(ir: &ComponentIr) -> Equations; // one entry per ODE (source order), then one per event
```

Numbers: `format!("{}", x)` (Rust's shortest round-trip Display: `20.0` -> `20`, `0.5` -> `0.5`).
A negative `Num` (only possible in foreign IR) is printed as `-5` and treated as precedence 3 (like Neg).

**Text renderer** (output must re-parse to the identical `Expr` for parser-produced IR).
Precedence: If 0, Add/Sub 1, Mul/Div 2, Neg and negative Num 3, Pow 4, Var / non-negative Num / Call 5.
- `Add/Sub(l, r)`: `l + r` / `l - r`; parens on l if prec(l) < 1; on r if prec(r) <= 1.
- `Mul/Div(l, r)`: `l * r` / `l / r`; parens on l if prec(l) < 2; on r if prec(r) <= 2.
- `Pow(l, r)`: `l^r` (no spaces); parens on l if prec(l) < 5; on r if prec(r) < 3.
- `Neg(a)`: `-a`; parens on a if prec(a) <= 3.
- `Call(f, args)`: `f(a, b)`; args never parenthesised.
- `If(c, a, b)`: `if {cond_text(c)} then {a} else {b}`; a and b never parenthesised.
- Comparison: `{l} < {r}` (`<`, `<=`, `>`, `>=`); operands parenthesised if prec < 1.
- Cond precedence: Or 1, And 2, Not 3, comparison 4. `And(l, r)`: `l and r`, parens on l if prec < 2,
  on r if prec <= 2. `Or(l, r)`: `l or r`, parens on l if prec < 1, on r if prec <= 1.
  `Not(c)`: `not c`, parens on c if prec(c) < 3.
- Parens are `(` `)`. Vars print their raw name.
- `ode_text`: `d({state})/dt = {rhs}`.
- `effect_text`: `v = {e}` / `g += {e}` / `emit {port}` / `refractory {e}`.
- `trigger_text`: `when {cond}` / `on pre` / `on post` / `on spike {port}`.
- `event_text`: `{trigger}: {effect1}; {effect2}; ...` (no trailing `;`); with zero effects: `{trigger}:`.

**LaTeX renderer**.
- `var_latex(name)`: `t` -> `t`; `dt` -> `\Delta t`; `idx` -> `\mathrm{idx}`; `pop_size` -> `N_{\mathrm{pop}}` (A1). Greek set G = `alpha beta gamma delta epsilon
  zeta eta theta iota kappa lambda mu nu xi pi rho sigma tau upsilon phi chi psi omega Gamma Delta
  Theta Lambda Xi Pi Sigma Phi Psi Omega`. Let i = index of the first `_` with i > 0; if it exists and
  the part after it is non-empty: base = name[..i], sub = name[i+1..]; else the whole name is the base
  with no sub. base: in G -> `\base`; single char -> itself; else `\mathrm{base}` with `_` escaped as
  `\_`. sub: in G -> `\sub`; single char -> itself; else `\mathrm{sub}` with `_` escaped as `\_`.
  Result `base` or `base_{sub}`.
  Examples: `tau_m` -> `\tau_{m}`; `v` -> `v`; `v_rest` -> `v_{\mathrm{rest}}`; `g_ampa_max` ->
  `g_{\mathrm{ampa\_max}}`; `alpha` -> `\alpha`; `gain` -> `\mathrm{gain}`; `x_` -> `\mathrm{x\_}`;
  `_x` -> `\mathrm{\_x}`; `tau_alpha` -> `\tau_{\alpha}`; `Delta` -> `\Delta`; `spikes` -> `\mathrm{spikes}`.
- LaTeX precedence: If 0, Add/Sub 1, Mul 2, Neg and negative Num 3, Pow 4, Div / Var / non-negative
  Num / Call 5 (a fraction is atomic). Parens are `\left(` `\right)`.
- `Add/Sub`: `l + r` / `l - r`; parens on l if prec < 1; on r if prec is 0, 1 or 3.
- `Mul`: `l \cdot r`; parens on l if prec < 2; on r if prec <= 3.
- `Div`: `\frac{l}{r}`, children never parenthesised.
- `Pow(l, r)`: `{l}^{r}`; parens on l unless l is Var, non-negative Num or Call; r never parenthesised.
- `Neg(a)`: `-a`; parens on a if prec <= 3.
- Calls: `exp` -> `\exp\left(a\right)`; `ln` -> `\ln\left(a\right)`; `tanh` -> `\tanh\left(a\right)`;
  `sqrt` -> `\sqrt{a}`; `abs` -> `\left|a\right|`; `min` -> `\min\left(a, b\right)`;
  `max` -> `\max\left(a, b\right)`; `pow(a,b)` -> rendered exactly like `Pow(a,b)`;
  `sigmoid` -> `\sigma\left(a\right)`; `heaviside` -> `\Theta\left(a\right)`;
  `clamp` -> `\operatorname{clamp}\left(a, b, c\right)`; (A1) `sin` -> `\sin\left(a\right)`;
  `cos` -> `\cos\left(a\right)`; `rand_uniform(s)` -> `\mathcal{U}_{[0,1)}\left(s\right)`;
  `rand_normal(s)` -> `\mathcal{N}_{(0,1)}\left(s\right)`;
  `rand_shared(s)` -> `\mathcal{U}^{\mathrm{shared}}_{[0,1)}\left(s\right)`; any other name (foreign IR) ->
  `\operatorname{name}\left(args\right)`. Args joined with `, ` and never parenthesised.
- `If(c,a,b)`: `\begin{cases} {a} & \text{if } {cond} \\ {b} & \text{otherwise} \end{cases}`.
- Cond: `<` `\le` `>` `\ge` with spaces around (`l \le r`); `l \land r`; `l \lor r`; `\lnot c`
  (with a space after `\lnot`); same cond precedence/paren rules as text, parens `\left(` `\right)`;
  comparison operands parenthesised if prec < 1.
- `ode_latex`: `\frac{\mathrm{d}X}{\mathrm{d}t} = {rhs}` with X = `var_latex(state)`.
- `effect_latex`: Assign `X \leftarrow {e}`; AddTo `X \leftarrow X + {e}` (e parenthesised if its
  prec is 0, 1 or 3); Emit `\text{emit}\ P` (P = var_latex(port)); Refractory `\text{refractory}\ {e}`.
- `trigger_latex`: `\text{when}\ {cond}` / `\text{on pre}` / `\text{on post}` / `\text{on spike}\ P`.
- `event_latex`: `{trigger}:\quad {e1};\ {e2};\ ...` (separator `;\ `).

---

## 4. Fixtures (write these files byte-for-byte; Unix newlines; trailing newline at EOF)

### 4.1 `tests/fixtures/lif.bn` (line numbers shown for reference only — do not write them)
```
1  // Leaky integrate-and-fire neuron. Test fixture for bionet-dsl only (NOT the builtin bionet.lif).
2  component lif : neuron {
3    id "test.lif";
4    version "0.1.0";
5    rung 4;
6    differentiable none;
7
8    param tau_m   : ms = 20  [1 .. 200]   live "Membrane time constant (tau_m = R_m C_m).";
9    param c_m     : pF = 250 [10 .. 1000] live "Membrane capacitance.";
10   param v_rest  : mV = -65 [-90 .. -40] live "Resting potential (leak reversal).";
11   param v_reset : mV = -65 [-90 .. -40] live "Voltage the membrane is reset to after a spike.";
12   param v_th    : mV = -50 [-70 .. 0]   live "Spike threshold.";
13   param t_ref   : ms = 2   [0 .. 50]    recompile "Absolute refractory period.";
14
15   state v : mV = v_rest "Membrane potential.";
16
17   port in  i_syn  : Current;
18   port out spikes : Spikes;
19
20   solver exp_euler;
21   max_dt 0.5 ms;
22
23   dynamics {
24     d(v)/dt = (v_rest - v)/tau_m + i_syn/c_m;
25   }
26
27   on when v >= v_th {
28     v = v_reset;
29     emit spikes;
30     refractory t_ref;
31   }
32
33   doc {
34     one "A leaky capacitor that emits a spike and resets whenever its voltage crosses a threshold.";
35     paragraph "The membrane is modelled as a capacitor C_m in parallel with a leak resistance R_m. Input current charges the capacitor while the leak pulls the voltage back to rest. Spike generation is not modelled biophysically: crossing v_th is declared a spike, the voltage is reset and held for a refractory period.";
36     derivation "Kirchhoff's current law for the membrane: C_m dv/dt = -(v - v_rest)/R_m + I. Divide by C_m and use tau_m = R_m C_m to get dv/dt = (v_rest - v)/tau_m + I/C_m.";
37     grounding "Captures subthreshold integration and leak of real neurons; omits spike shape, adaptation, dendrites and ion-channel dynamics. Threshold and reset are phenomenological.";
38     ref "Lapicque 1907";
39     ref "Gerstner, Kistler, Naud, Paninski 2014, Neuronal Dynamics, ch. 1";
40     simplifies "bionet.adex";
41     misconception "A spike is the same as an activation value in an artificial neural network.";
42     experiment "Inject a constant current step and find the smallest current that makes the neuron fire (rheobase).";
43     status "useful abstraction";
44   }
45 }
```
(The file content is each line above with its first 3 characters — the line-number column — removed;
the file has exactly 45 lines. The id is `test.lif`, not `bionet.lif`: the `bionet.*` builtin ids
`bionet.lif`, `bionet.poisson`, `bionet.exp_cond`, `bionet.exp_cond_stdp` are reserved for the
canonical library components, whose parameters differ from this fixture (pitfall 19). Line 2 begins with `component`, line 3
with two spaces then `id`, line 24 with four spaces then `d(v)`. Line 7, 14, 16, 19, 22, 26, 32 are
empty.)

Expected IR (`compile(LIF)` must return `Ok` with `warnings` empty):
- `id "test.lif"`, `name "lif"`, `kind Neuron`, `version "0.1.0"`, `rung 4`, `solver ExpEuler`,
  `max_dt_ms 0.5`, `differentiable None`.
- params (name, dim, unit_label, default, min, max, live, doc):
  - `tau_m`, TIME, `"ms"`, 20, Some(1), Some(200), true, `"Membrane time constant (tau_m = R_m C_m)."`
  - `c_m`, CAPACITANCE, `"pF"`, 250, Some(10), Some(1000), true, `"Membrane capacitance."`
  - `v_rest`, VOLTAGE, `"mV"`, -65, Some(-90), Some(-40), true, `"Resting potential (leak reversal)."`
  - `v_reset`, VOLTAGE, `"mV"`, -65, Some(-90), Some(-40), true, `"Voltage the membrane is reset to after a spike."`
  - `v_th`, VOLTAGE, `"mV"`, -50, Some(-70), Some(0), true, `"Spike threshold."`
  - `t_ref`, TIME, `"ms"`, 2, Some(0), Some(50), false, `"Absolute refractory period."`
- states: `v`, VOLTAGE, `"mV"`, init `Var("v_rest")`, doc `"Membrane potential."`
- ports: `{i_syn, In, Current}`, `{spikes, Out, Spikes}`
- odes: `[Ode { state: "v", rhs: Bin(Add, Bin(Div, Bin(Sub, Var v_rest, Var v), Var tau_m), Bin(Div, Var i_syn, Var c_m)) }]`
- events: `[EventRule { trigger: When(Ge(Var v, Var v_th)), effects: [Assign{v, Var v_reset}, Emit{spikes}, Refractory{Var t_ref}] }]`
- didactic: the strings from lines 34-43 verbatim; `references` = both refs in order;
  `simplifies ["bionet.adex"]`; `elaborates []`; `misconceptions` 1 entry; `experiments` 1 entry;
  `status "useful abstraction"`.

### 4.2 `tests/fixtures/units_demo.bn`
```
component units_demo : neuron {
  id "bionet.test.units_demo";
  version "0.0.1";
  rung 0;
  differentiable surrogate;
  param tau   : s     = 0.02  [0.001 .. 1] recompile "Rate time constant, written in seconds.";
  param i0    : nA    = 0.5   "Bias current, written in nanoamperes.";
  param g_l   : uS    = 0.01  "Leak conductance, written in microsiemens.";
  param c     : nF    = 0.2   "Capacitance, written in nanofarads.";
  param rate  : Hz    = 10    [0 ..] live "Drive rate, written in hertz.";
  param f_max : kHz   = 0.2   "Rate ceiling, written in kilohertz.";
  param e_l   : V     = -0.07 "Leak reversal, written in volts.";
  param k     : dimensionless = 2 "Gain.";
  param drift : mV/ms = 0     "Constant voltage drift (compound unit).";
  state v : mV = e_l "Membrane potential.";
  state r : Hz = 0 Hz "Smoothed rate.";
  port in  drive  : Spikes;
  port out spikes : Spikes;
  solver rk4;
  max_dt 0.0001 s;
  dynamics {
    d(v)/dt = (g_l*(e_l - v) + i0)/c + drift;
    d(r)/dt = (min(f_max, k*rate*sigmoid((v - e_l)/(1 mV))) - r)/tau;
  }
  on spike drive { v += 2 mV; }
  on when v >= -50 mV and not (r > f_max) {
    v = if v > 0 mV then e_l else e_l - 5 mV;
    emit spikes;
    refractory 2 ms;
  }
  doc {
    one "Exercises every unit and syntax form of the DSL.";
    paragraph "Not a model of anything; a regression fixture for unit conversion and parsing.";
    derivation "None; the equations are arbitrary but dimensionally consistent.";
    grounding "None; test fixture.";
    ref "bionet-dsl plan";
    misconception "Units do not matter as long as the numbers look right.";
    status "engineering trick";
  }
}
```
Expected (`compile` -> Ok, no warnings). Float fields compared with `assert_close` (|a-b| <= 1e-12·max(1,|b|)):
- `rung 0`, `solver Rk4`, `differentiable Surrogate`, `max_dt_ms 0.1`.
- params (name, dim, label, default, min, max, live):
  `tau` TIME `"s"` 20, Some(1), Some(1000), false · `i0` CURRENT `"nA"` 500, None, None, false ·
  `g_l` CONDUCTANCE `"uS"` 10 · `c` CAPACITANCE `"nF"` 200 · `rate` RATE `"Hz"` 0.01, Some(0), None, true ·
  `f_max` RATE `"kHz"` 0.2 · `e_l` VOLTAGE `"V"` -70 · `k` NONE `"dimensionless"` 2 ·
  `drift` `Dim([-1,1,0])` `"mV/ms"` 0.
- states: `v` VOLTAGE `"mV"` init `Var("e_l")`; `r` RATE `"Hz"` init `Num(0.0)`.
- odes[0].rhs = `Add(Div(Add(Mul(Var g_l, Sub(Var e_l, Var v)), Var i0), Var c), Var drift)`
- odes[1].rhs = `Div(Sub(Call("min", [Var f_max, Mul(Mul(Var k, Var rate), Call("sigmoid", [Div(Sub(Var v, Var e_l), Num 1.0)]))]), Var r), Var tau)`
- events[0] = `{ OnInputSpike("drive"), [AddTo{ v, Num 2.0 }] }`
- events[1] = `{ When(And(Ge(Var v, Neg(Num 50.0)), Not(Gt(Var r, Var f_max)))), [Assign{ v, If(Gt(Var v, Num 0.0), Var e_l, Sub(Var e_l, Num 5.0)) }, Emit{spikes}, Refractory{ Num 2.0 }] }`
- `equations(&ir).text` =
  1. `d(v)/dt = (g_l * (e_l - v) + i0) / c + drift`
  2. `d(r)/dt = (min(f_max, k * rate * sigmoid((v - e_l) / 1)) - r) / tau`
  3. `on spike drive: v += 2`
  4. `when v >= -50 and not r > f_max: v = if v > 0 then e_l else e_l - 5; emit spikes; refractory 2`

### 4.3 Invalid fixtures (all use `compile_with(src, Options { require_complete: false })` except
`missing_didactic.bn`; each must yield EXACTLY ONE error — warnings are ignored by the helper
`errors(&diags)` which filters `severity == Error`)

`tests/fixtures/invalid/dim_mismatch.bn`
```
component bad : neuron {
  id "bionet.test.bad"; version "0.0.1"; rung 1;
  solver euler; max_dt 0.1 ms;
  param tau : ms = 10 "Time constant.";
  state v : mV = 0 mV "Voltage.";
  port in i_in : Current;
  dynamics {
    d(v)/dt = -v/tau + i_in;
  }
}
```
-> E0401 at 8:15, message `dimension mismatch in '+': left is mV/ms, right is current [pA]`.

`tests/fixtures/invalid/unknown_ident.bn`
```
component bad : neuron {
  id "bionet.test.bad"; version "0.0.1"; rung 1;
  solver euler; max_dt 0.1 ms;
  param tau : ms = 10 "Time constant.";
  param v_rest : mV = -65 "Resting potential.";
  state v : mV = v_rest "Voltage.";
  dynamics {
    d(v)/dt = (v_rst - v)/tau;
  }
}
```
-> E0201 at 8:16, message `unknown identifier 'v_rst'`, help `Some("did you mean 'v_rest'?")`.

`tests/fixtures/invalid/disallowed_fn.bn`
```
component bad : neuron {
  id "bionet.test.bad"; version "0.0.1"; rung 1;
  solver euler; max_dt 0.1 ms;
  param tau : ms = 10 "Time constant.";
  state v : mV = 0 mV "Voltage.";
  dynamics {
    d(v)/dt = -v/tau * log(2);
  }
}
```
-> E0301 at 7:24, message `function 'log' is not allowed`, help `Some("use 'ln' for the natural logarithm")`.

`tests/fixtures/invalid/missing_didactic.bn`: an exact copy of `lif.bn` with line 36 (the
`derivation` line) deleted. With `compile` (completeness on) -> exactly one diagnostic overall,
E0601 at 33:3, message `component is unfinished: missing didactic field 'derivation'`.
With `require_complete: false` -> Ok, and `incomplete_fields(&ir) == vec!["didactic.derivation"]`.

`tests/fixtures/invalid/duplicate_name.bn`
```
component bad : neuron {
  id "bionet.test.bad"; version "0.0.1"; rung 1;
  solver euler; max_dt 0.1 ms;
  param tau : ms = 10 "Time constant.";
  state v : mV = 0 mV "Voltage.";
  state v : mV = 0 mV "Voltage again.";
  dynamics {
    d(v)/dt = -v/tau;
  }
}
```
-> E0202 at 6:9, message `duplicate name 'v'`, help `Some("first declared at line 5")`.

`tests/fixtures/invalid/bad_range.bn`
```
component bad : neuron {
  id "bionet.test.bad"; version "0.0.1"; rung 1;
  solver euler; max_dt 0.1 ms;
  param tau : ms = 10 [100 .. 1] "Time constant.";
  state v : mV = 0 mV "Voltage.";
  dynamics {
    d(v)/dt = -v/tau;
  }
}
```
-> E0501 at 4:23, message `empty range: min 100 is not less than max 1` (no E0502).

---

## 5. Implementation steps (in order; each lists the tests it adds)

Batching: write steps 1-5, then checkpoint A; steps 6-8, checkpoint B; steps 9-12, checkpoint C;
steps 13-15, checkpoint D (final). Checkpoint = `dn1-build check` then targeted nextest (section 12).
Fix all compiler errors from one run in bulk.

**Step 1 — scaffold.** Create `Cargo.toml`, `src/lib.rs` with the module list and stub public
functions using `todo!()` bodies, empty module files, `tests/suite/main.rs` + empty submodules.
Test: none yet (checkpoint A compiles it).

**Step 2 — span.rs + diag.rs.** Implement Span, Code (with `as_str`, `severity`, `is_syntax`),
Diagnostic, Display, `render_diagnostics`. Unit tests:
- `code_strings`: `Code::DimMismatch.as_str() == "E0401"`, `Code::UnusedParam.as_str() == "W0701"`,
  `Code::UnusedParam.severity() == Severity::Warning`, `Code::ReservedName.is_syntax()`,
  `!Code::DimMismatch.is_syntax()`.
- `display_format`: Diagnostic{E0401, span line 8 col 15, "x"} displays `8:15: error[E0401]: x`.
- `render_snippet`: src = dim_mismatch fixture text (inline copy), diag E0401 span start=byte offset
  of `-v/tau + i_in` on line 8, end = end of `i_in`, line 8, col 15, help None, message
  `dimension mismatch in '+': left is mV/ms, right is current [pA]`, file `"bad.bn"`. Expected exactly
  (as a Rust literal):
  ```rust
  concat!(
      "error[E0401]: dimension mismatch in '+': left is mV/ms, right is current [pA]\n",
      " --> bad.bn:8:15\n",
      "  |\n",
      "8 |     d(v)/dt = -v/tau + i_in;\n",
      "  |               ^^^^^^^^^^^^^\n",
  )
  ```
  (caret line = `"  | "` + 14 spaces + 13 carets.)
- `render_help_line`: same diagnostic with help `Some("h")` appends `"  = help: h\n"`.
- `render_two_blocks`: two diagnostics -> the two blocks separated by exactly one `"\n"`.

**Step 3 — units.rs.** Table, Scale, lookup/all/is_unit_name/parse_unit/to_internal/from_internal,
checked dim ops. Unit tests:
- `table_complete`: `all().len() == 13`; names in table order.
- `factors`: lookup("s").to_internal == 1000.0; "nA" 1000; "uS" 1000; "nF" 1000; "V" 1000;
  "Hz" == 0.001; "kHz" 1.0; "dimensionless" dim NONE factor 1.0; "mHz" None; "us" None.
- `hz_exact`: `to_internal(10.0, "Hz") == Some(0.01)` (exact equality, via division).
- `compound`: parse_unit("mV/ms") -> dim [-1,1,0], to_internal 1; parse_unit("1/s") -> RATE, 0.001;
  parse_unit("nS*mV") -> CURRENT; parse_unit("ms^-1") -> RATE; parse_unit("ms^2") -> [2,0,0];
  parse_unit("mV/") -> None; parse_unit("") -> None.
- `roundtrip`: for each unit u and value in [0.0, 1.0, -65.0, 0.02, 1234.5]:
  `from_internal(to_internal(x, u)?, u)` within 1e-12 relative of x.
- `checked_ops`: `dmul(Dim([127,0,0]), Dim::TIME) == None`; `dpow(Dim::VOLTAGE, -2) == Some(Dim([0,-2,0]))`;
  `dhalf(Dim([0,2,-4])) == Some(Dim([0,1,-2]))`; `dhalf(Dim::VOLTAGE) == None`;
  for all a, b in {-3..=3}³ (loop): `ddiv(dmul(a,b)?, b) == Some(a)`.

**Step 4 — names.rs + format_dim.** Reserved list, ALLOWED_FUNCTIONS, function_arity, levenshtein,
suggest; put `format_dim` in lib.rs (or a private `fmt` helper re-exported). Unit tests:
- `reserved`: is_reserved for each of `if then else and or not t dt emit refractory ms s mV V pA nA
  nS uS pF nF Hz kHz dimensionless exp ln sqrt abs min max pow tanh sigmoid heaviside clamp` is true;
  `d`, `rate`, `id`, `tau` false.
- `arity`: exp 1, clamp 3, min 2, sin None.
- `levenshtein_cases`: ("v_rst","v_rest") 1; ("","abc") 3; ("kitten","sitting") 3.
- `suggest_cases`: suggest("v_rst", ["tau","v_rest","v"]) == Some("v_rest"); suggest("zzzz", ["tau"]) == None.
- `format_dim_cases`: all examples from 3.8 plus the 7 named dims.
(`validate_ir` is implemented in step 12.)

**Step 5 — lexer.rs.** Unit tests (compare `Tok` sequences, ignoring spans unless stated):
- `decl_tokens`: `param tau_m : ms = 20 [1 .. 200] live;` -> `[Ident param, Ident tau_m, Colon,
  Ident ms, Eq, Num 20, LBracket, Num 1, DotDot, Num 200, RBracket, Ident live, Semi, Eof]`.
- `dotdot_no_space`: `1..200` -> `[Num 1, DotDot, Num 200, Eof]`.
- `numbers`: `2.5e-3` -> Num 0.0025; `1e3ms` -> Num 1000, Ident ms; `2em` -> Num 2, Ident em.
- `operators`: `+= >= <= == != .. ? ^` -> `[PlusEq, Ge, Le, EqEq, NotEq, DotDot, Question, Caret, Eof]`.
- `comments_and_lines`: `"a // x\n b /* y \n z */ c"` -> idents a, b, c; c has line 3, col 6.
- `string_escapes`: `"a\"b\n"` (source chars: quote a backslash quote b backslash n quote) -> Str("a\"b\n").
- `bad_escape`: `"\q"` -> one E0003 diag; token Str("q").
- `unterminated_string`: `"abc` -> E0002 at 1:1.
- `unexpected_char`: `§ x` -> E0001 at 1:1, and token Ident x at 1:3 still produced.
- `unicode_cols`: `"é" x` -> Ident x at col 5.
- `crlf`: `"a\r\nb"` -> b at line 2 col 1.
- `bom`: `"\u{FEFF}a"` -> a at line 1 col 1, span.start 3.
- `bad_number`: `1.` -> E0004; `1e400` -> E0507.
- `unterminated_comment`: `/* x` -> E0005.
- `eof_span`: last token is Eof with start == end == src.len().

**Checkpoint A.**

**Step 6 — ast.rs + parser: component header, items, decls, units, recovery.** Implement everything
except expression/cond internals (stub `parse_expr` can be written now fully, see step 7 — it is fine
to do 6 and 7 together). Unit tests in parser.rs (call `parse` on lexed text, inspect AST/diags):
- `parse_lif_shape`: lif fixture (include_str from `../tests/fixtures/lif.bn`) -> no diags; 6 params,
  1 state, 2 ports, 1 ODE, 1 event, doc with 10 fields; param `t_ref.live == false`; `tau_m.range`
  min 1 max 200; `v_rest.default.value == -65.0`.
- `unit_label_whitespace`: `param x : mV / ms = 1 "d";` (in skeleton) -> label `"mV/ms"`.
- `string_concat`: `param x : ms = 1 "ab" "cd";` -> doc `"abcd"`.
- `open_range`: `[0 ..]` -> min Some(0), max None; `[.. 5]` -> min None, max Some(5).
- `stray_semicolons`: `;;` between items accepted, no diags.
- `recovery_two_errors`: skeleton with body lines `  param a ms = 1 "x";` and
  `  param b : ms 2 "y";` -> exactly 2 E0101 diags (lines 4 and 5).
- `duplicate_solver`: skeleton + `  solver rk4;` -> E0203 at 4:3, help `first given at line 3`.

**Step 7 — expressions and conditions.** Unit tests (parse via a skeleton containing
`  state s : dimensionless = <expr> "s";` or an `on when <cond> { }`; then inspect the AST, or
simply compile_with(require_complete false) and look at the IR once step 9 exists — before that,
assert on AST via a pub(crate) helper `parse_expr_str(&str) -> Result<AExpr, Diagnostic>` and
`parse_cond_str`):
- `precedence`: `a + b * c` -> Add(a, Mul(b, c)); `a - b - c` -> Sub(Sub(a,b),c);
  `-a^2` -> Neg(Pow(a,2)); `a^b^c` -> Pow(a, Pow(b,c)); `a^-2` -> Pow(a, Neg(2));
  `2 * -x` -> Mul(2, Neg(x)); `+a` -> Var a.
- `quantity_literals`: `-50 mV` -> Neg(Qty(50, mV)); `(1 mV) / (1 ms)` -> Div(Qty, Qty);
  `2 tau` -> E0101 (no implicit multiplication; expected text whatever the terminator check says).
- `calls`: `max(a, b)`; `clamp(x, 0, 1)` -> 3 args; `f()` -> Call with 0 args (rejected later).
- `if_expr`: `if v > 0 then a else b + 1` -> If(Gt(v,0), a, Add(b,1)).
- `cond_paren_speculation`: `(a < b) and c >= d` -> And(Lt, Ge); `(a + b) < c` -> Lt(Add(a,b), c);
  `not (r > f) or x < y` -> Or(Not(Gt), Lt); `((a)) < b` -> Lt(a, b).
- `equality_error`: `on when t == 1 ms { }` -> E0108.
- `question_help`: `state s : dimensionless = a ? b : c "s";` -> E0101 with help containing
  `if c then a else b`.
- `nesting_limit`: `"(".repeat(500) + "a" + ")".repeat(500)` as state init -> E0112, no panic;
  `"-".repeat(500) + "a"` -> E0112; `on when ` + `"not ".repeat(500)` + `a < b { }` -> E0112.
- `spans`: in `    d(v)/dt = (v_rst - v)/tau;` (line 8 of unknown_ident fixture) the Var `v_rst`
  span is 8:16, and the paren expression span starts at col 15.

**Step 8 — blocks.** dynamics, on-rules (all 4 triggers, 4 effects), doc block, item dispatch errors.
Unit tests:
- `triggers`: `on pre { g += w; }`, `on post { g = 0 nS; }`, `on spike s { v += 1 mV; }` parse.
- `unknown_trigger`: `on spikes x { }` -> E0113.
- `unknown_doc_key`: `doc { oneliner "x"; }` -> E0107.
- `unknown_item`: `  parameter x : ms = 1;` -> E0111 at 4:3.
- `unknown_kind`: `component x : neurone {` ... -> E0103 at 1:15.
- `trailing_input`: `skeleton("") + "x\n"` -> E0110 at 6:1 (skeleton("") has an empty line 4 and
  `}` on line 5).
- `reserved_name`: `  param dt : ms = 1 "x";` -> E0109 at 4:9.

**Checkpoint B.**

**Step 9 — dims.rs.** `synth_expr(&AExpr, &mut Ctx) -> (ir::Expr, Option<Dim>)` and
`synth_cond(&ACond, &mut Ctx) -> ir::Cond` where `Ctx` holds the symbol table, usage set, diags and an
`InitMode { state_name }` flag for E0210. Lowering: Num -> Num; Qty -> Num(scaled); Var -> Var;
Neg/Bin/Call/If map 1:1; CmpOp -> Cond::Lt/Le/Gt/Ge. (Tests run through `compile_with`, step 15
helpers; add them now in `tests/suite/invalid.rs` — they compile once lower exists.)

**Step 10 — lower.rs.** Symbol table, all statement checks from 2.7, value checks 3.9, kind rules,
exact-linear (2.8), warnings, assembling `ComponentIr`.

**Step 11 — complete.rs.** `incomplete_fields` + `check`.

**Step 12 — names::validate_ir.**

**Step 13 — render.rs.**

**Step 14 — lib.rs pipeline** (`compile`, `compile_with`, `check`).

**Step 15 — integration tests** (section 7) and property loops (section 8).

**Checkpoint C** after steps 9-12 (targeted: `cargo nextest run -p bionet-dsl invalid`), **checkpoint D**
(final) after 13-15.

**Step 16 — NEEDS.md.** Append section 10 ("Needs from other lanes") verbatim under a `## dsl`
heading to `docs/NEEDS.md` in your copy (create the file if absent).

---

## 6. Error taxonomy (codes, exact message templates)

`{X}` = substitution; dims printed with `format_dim`; numbers with `{}`. Span column says where.

| Code | Variant | Message | Span / help |
|---|---|---|---|
| E0001 | UnexpectedChar | `unexpected character '{c}'` | the char |
| E0002 | UnterminatedString | `unterminated string literal` | opening quote..EOF |
| E0003 | BadEscape | `unknown escape sequence '\{c}'` | the 2 chars; help `valid escapes: \" \\ \n \t` |
| E0004 | BadNumber | `malformed number '{text}'` | number text; help `write {int}.0` |
| E0005 | UnterminatedComment | `unterminated block comment` | `/*`..EOF |
| E0101 | UnexpectedToken | `expected {expected}, found {found}` | found token |
| E0102 | UnexpectedEof | `unexpected end of file, expected {expected}` | Eof |
| E0103 | UnknownKind | `unknown component kind '{w}'; expected one of: neuron, synapse, input, plasticity, adapter, instrument` | word |
| E0104 | UnknownSolver | `unknown solver '{w}'; expected one of: exact_linear, exp_euler, euler, rk4` | word |
| E0105 | UnknownDifferentiable | `unknown differentiable mode '{w}'; expected one of: none, surrogate, exact` | word |
| E0106 | UnknownPortType | `unknown port type '{w}'; expected one of: Spikes, Voltage, Current, Conductance, Rate, Modulator, Error, Reward, Data` | word |
| E0107 | UnknownDocField | `unknown doc field '{w}'; expected one of: one, paragraph, derivation, grounding, ref, simplifies, elaborates, misconception, experiment, status` | word |
| E0108 | EqualityNotSupported | `'{op}' is not supported; compare with <, <=, > or >=` | operator |
| E0109 | ReservedName | `'{name}' is reserved and cannot be used as a name` | name |
| E0110 | TrailingInput | `unexpected input after the end of the component` | first extra token |
| E0111 | UnknownItem | `unknown item '{w}'; expected one of: id, version, rung, differentiable, param, state, port, solver, max_dt, dynamics, on, doc` | word |
| E0112 | NestingTooDeep | `expression nested too deeply (limit 128)` | token where limit hit |
| E0113 | UnknownTrigger | `unknown trigger '{w}'; expected one of: when, pre, post, spike` | word |
| E0114 | NameTooLong | `name '{name}' is too long ({n} characters, limit 64)` | the declared name (component, param, state, port) |
| E0201 | UnknownIdentifier | `unknown identifier '{name}'` | ident; help `did you mean '{s}'?` if suggest() |
| E0202 | DuplicateName | `duplicate name '{name}'` | second name; help `first declared at line {l}` (any repeat except a bound out-port/state pair, 3.9) |
| E0203 | DuplicateField | `duplicate '{field}'` | second keyword; help `first given at line {l}` |
| E0204 | MissingField | `missing required field '{field}'` | component name |
| E0205 | DuplicateOde | `state '{name}' already has an equation` | target ident of the 2nd ODE; help `first equation at line {l}` |
| E0206 | NotAState | `'{name}' is a {what}, not a state` (what: `parameter`, `input port`, `output port`, `builtin`) | ident |
| E0207 | UnknownUnit | `unknown unit '{u}'; known units: ms, s, mV, V, pA, nA, nS, uS, pF, nF, Hz, kHz, dimensionless` | unit atom |
| E0208 | BadPortUse | one of: `spike port '{p}' cannot be used in an expression` · `output port '{p}' cannot be read in an expression` · `'{p}' is not an output spike port; emit needs 'port out {p} : Spikes'` · `'{p}' is not an input spike port; 'on spike' needs 'port in {p} : Spikes'` | ident |
| E0209 | NotAllowedForKind | `'{what}' is not allowed in a {kind} component` (what: `on pre`, `on post`, `refractory`; kind lowercase) | keyword; help `on pre/on post are only allowed in synapse and plasticity components` or `refractory is only allowed in neuron components` |
| E0210 | InitNotConstant | `initial value of state '{s}' may only use parameters and literals; '{name}' is a {what}` (what: `state`, `input port`, `output port`, `builtin`) | the Var |
| E0211 | PortStateDimMismatch | `output port '{p}' of type {T} has dimension {P}, but state '{p}' has dimension {S}` (T with `{:?}`, P = `format_dim(PortType::dim())`) | port name; help `an output port is bound to the state of the same name and must have its dimension` |
| E0212 | PlasticityShape | `plasticity component needs a state 'w' (the per-synapse weight)` (component name) / `plasticity component cannot have spike port '{p}'` / `plasticity component has more than one output port` (port name) | CONTRACT A4, lane L-plasticity; `validate_ir` emits the same texts |
| E0301 | DisallowedFunction | `function '{f}' is not allowed` | name ident; help see 2.6 |
| E0302 | WrongArity | `'{f}' takes {n} argument(s), got {m}` | call span |
| E0303 | BadSeed (A1) | `the seed of '{f}' must be a dimensionless parameter name, got {what}` (what: `a literal`, `an expression`, `state '{n}'`, `input port '{n}'`, `output port '{n}'`, `builtin '{n}'`, `parameter '{n}' of dimension {D}`); an unknown name gives E0201 instead | the argument; help `declare e.g. param seed : 1 = 1 "Random seed."; and write {f}(seed)` |
| E0401 | DimMismatch | `dimension mismatch in '{op}': left is {L}, right is {R}` | whole binary/call/if/cmp span |
| E0402 | AssignDim | `cannot assign {R} to state '{s}' of dimension {S}` · `cannot add {R} to state '{s}' of dimension {S}` · `initial value of state '{s}' has dimension {R}, expected {S}` | value expr |
| E0403 | OdeDim | `d({s})/dt must have dimension {E} (dim({s})/time), but the right-hand side has {R}` | rhs |
| E0404 | NeedDimensionless | `argument of '{f}' must be dimensionless, got {R}` · `exponent must be dimensionless, got {R}` | the arg / exponent; help for the first form: `divide by a reference quantity, e.g. (v - v_rest)/(1 mV)` |
| E0405 | NonIntegerExponent | `exponent of a dimensioned base ({B}) must be an integer literal` | whole pow expr |
| E0406 | DimOverflow | `dimension exponent overflow` | expr |
| E0407 | OddSqrt | `sqrt of {B} is not a whole dimension` | call span |
| E0408 | ExpectedDim | `refractory duration must have dimension time [ms], got {R}` · `max_dt must have dimension time [ms], got {R}` | expr / unit |
| E0501 | BadRange | `empty range: min {a} is not less than max {b}` | range `[..]` |
| E0502 | DefaultOutOfRange | `default {d} is outside [{a} .. {b}]` (missing bound printed as empty string) | default literal |
| E0503 | BadRung | `rung must be an integer between 0 and 255, got {v}` | number |
| E0504 | BadVersion | `version must look like MAJOR.MINOR.PATCH, got "{v}"` | string |
| E0505 | BadId | `component id must be lowercase and dotted like "bionet.lif", got "{v}"` | string / doc field |
| E0506 | BadMaxDt | `max_dt must be positive, got {v}` | number |
| E0507 | NonFinite | `number is too large` | literal / default |
| E0508 | BadStatus | `status must be one of "established biology", "useful abstraction", "engineering trick"; got "{v}"` | doc field |
| E0509 | NotLinear | `solver exact_linear needs d({s})/dt to be affine in {s}` · `solver exact_linear: the coefficients of d({s})/dt depend on state '{y}'` · `solver exact_linear: the coefficients of d({s})/dt depend on time 't'` (2.8) | rhs; forms 2 and 3 help `exact_linear needs d(x)/dt = a*x + b where a and b use only parameters, inputs, dt and literals` |
| E0601 | MissingDidactic | `component is unfinished: missing didactic field '{f}'` | doc kw / component name |
| E0602 | MissingParamDoc | `component is unfinished: parameter '{p}' has no description` | param name; help in 3.10 |
| E0603 | MissingStateDoc | `component is unfinished: state '{s}' has no description` | state name |
| W0701 | UnusedParam | `parameter '{p}' is never used` | name |
| W0702 | UnusedInput | `input port '{p}' is never used` | name |
| W0703 | UnboundOutput | `output port '{p}' of type {T} is not bound to a state` (only for non-Spikes out ports with no same-named state) | name; help `declare a state named '{p}' with dimension {D}; code generation rejects unbound output ports` |

---

## 7. Full test list (integration, `tests/suite/`)

`common.rs` helpers:
```rust
pub const LIF: &str = include_str!("../fixtures/lif.bn");
pub const UNITS_DEMO: &str = include_str!("../fixtures/units_demo.bn");
pub fn draft() -> Options { Options { require_complete: false } }
pub fn errors(d: &[Diagnostic]) -> Vec<&Diagnostic> // severity == Error
pub fn skeleton(body: &str) -> String // "component bad : neuron {\n  id \"bionet.test.bad\"; version \"0.0.1\"; rung 1;\n  solver euler; max_dt 0.1 ms;\n" + body + "\n}\n"
pub fn assert_close(a: f64, b: f64) // |a-b| <= 1e-12 * max(1, |b|), panics with both values
pub fn expect_one_error(src: &str, opts: Options, code: Code, line: u32, col: Option<u32>) -> Diagnostic
  // compile_with must be Err; exactly one Error; code/line(/col) match; returns it for message checks
pub struct Rng(pub u64); // SplitMix64: next() and below(n)
```
With `skeleton`, the first body line is line 4.

### valid.rs
1. `lif_compiles_to_expected_ir` — build the expected `ComponentIr` by hand from 4.1 and `assert_eq!`
   (all LIF numbers are exactly representable; exact equality is fine here).
2. `lif_has_no_warnings` — `compile(LIF).unwrap().warnings.is_empty()`.
3. `lif_incomplete_fields_empty` — `incomplete_fields(&ir).is_empty()`.
4. `lif_validate_ir_clean` — `validate_ir(&ir).is_empty()`.
5. `lif_json_roundtrip` — `serde_json::from_str::<ComponentIr>(&serde_json::to_string(&ir)?)? == ir`.
6. `lif_deterministic` — compiling twice gives equal `Compiled`.
7. `units_demo_values` — every number in 4.2 via assert_close; labels and dims exact.
8. `units_demo_shapes` — odes and events equal the expressions in 4.2 (Num values there are exact).
9. `units_demo_no_warnings`.
10. `draft_mode_accepts_missing_docs` — skeleton + `  param a : ms = 1;\n  state v : mV = 0 mV;\n  dynamics { d(v)/dt = 0 mV / a; }`
    -> `compile_with(draft())` Ok; `compile` Err with exactly 9 errors: 7 × E0601 (fields one,
    paragraph, derivation, grounding, ref, misconception, status — all at the component name span 1:11
    because there is no doc block), 1 × E0602 (param `a`, at 4:9), 1 × E0603 (state `v`, at 5:9).
11. `unused_param_warning` — skeleton + `  param a : ms = 1 "a";` -> draft Ok, warnings == [W0701 at 4:9].
12. `unused_input_warning` — skeleton + `  port in x : Current;` -> warnings == [W0702 at 4:11].
13. `unbound_output_warning` — skeleton + `  port out o : Current;` -> warnings == [W0703 at 4:12],
    message `output port 'o' of type Current is not bound to a state`, help
    `Some("declare a state named 'o' with dimension current [pA]; code generation rejects unbound output ports")`.
14. `synapse_on_pre_ok` — src:
    ```
    component syn : synapse {
      id "bionet.test.syn"; version "0.0.1"; rung 1;
      solver exact_linear; max_dt 0.1 ms;
      param tau : ms = 5 "Decay.";
      param w : nS = 1 [0 ..] live "Weight.";
      state g : nS = 0 nS "Conductance.";
      port in pre_spk : Spikes;
      dynamics { d(g)/dt = -g/tau; }
      on pre { g += w; }
      on spike pre_spk { g += w; }
    }
    ```
    -> draft Ok; events[0].trigger == OnPre; events[1].trigger == OnInputSpike("pre_spk");
    effects AddTo{g, Var w}; exact_linear accepted (-g/tau is affine).
15. `builtins_t_dt` — skeleton + `  state v : mV = 0 mV "v";\n  dynamics { d(v)/dt = (1 mV) * heaviside(t - 5 ms) / dt; }`
    -> draft Ok (dims: mV·NONE/ms).
16. `pow_rules_ok` — skeleton + `  param a : mV = 1 "a";\n  state v : dimensionless = (a / (1 mV))^2.5 + pow(a, 2) / (1 mV)^2 + sqrt(a^2) / a "v";`
    -> draft Ok.
17. `check_fn_matches_compile` — `check(LIF).is_empty()`; `check(<dim_mismatch src>)` has one error.
18. `parse_unit_for_gui` — for every param in units_demo IR: `units::from_internal(p.default, &p.unit_label)`
    equals the source value (0.02, 0.5, 0.01, 0.2, 10, 0.2, -0.07, 2, 0) within assert_close.

Added valid.rs tests (numbered after 74; they live in valid.rs):
75. `bound_output_port_compiles_clean` — src A = skeleton +
    `  param tau : ms = 5 "Decay.";\n  state i_out : pA = 0 pA "Output current.";\n  port out i_out : Current;\n  dynamics { d(i_out)/dt = -i_out / tau; }`;
    src B = the same with body lines 2 and 3 swapped (port declared before the state).
    For both: `compile_with(draft())` Ok, `warnings.is_empty()` (no W0703, no E0202);
    `ir.states == [StateDecl { name: "i_out", dim: CURRENT, unit_label: "pA", init: Num(0.0), doc: "Output current." }]`;
    `ir.ports == [PortDecl { name: "i_out", dir: Out, ty: Current }]`; `validate_ir(&ir).is_empty()`;
    IR(A) == IR(B).
76. `name_length_64_ok` — skeleton + `format!("  param {} : ms = 1 \"x\";", "a".repeat(64))` -> draft Ok
    (one W0701 warning, nothing else).
82. `exact_linear_allows_params_inputs_dt` — skeleton with line 3 replaced by
    `  solver exact_linear; max_dt 0.1 ms;` and body
    `  param tau : ms = 10 "tau";\n  param c : pF = 100 "c";\n  port in i_in : Current;\n  state v : mV = 0 mV "v";\n  dynamics { d(v)/dt = -v / tau + i_in / c + v * dt / (tau * tau); }`
    -> draft Ok, no warnings (a = `-1/tau + dt/(tau*tau)` uses params and dt; b = `i_in / c` uses an input).

### invalid.rs
Six fixture tests (exact code, line, col, message, help as in 4.3):
19. `fixture_dim_mismatch` · 20. `fixture_unknown_ident` · 21. `fixture_disallowed_fn` ·
22. `fixture_missing_didactic` (also the draft-mode and incomplete_fields assertions) ·
23. `fixture_duplicate_name` · 24. `fixture_bad_range`.

Table-driven inline cases (`skeleton(body)` unless "full src"; `draft()`; one error expected):

| # | body (exact text) | code | line:col | message (exact, if given) |
|---|---|---|---|---|
| 25 | `  param dt : ms = 1 "x";` | E0109 | 4:9 | `'dt' is reserved and cannot be used as a name` |
| 26 | `  param f : mHz = 1 "x";` | E0207 | 4:13 | starts with `unknown unit 'mHz'` |
| 27 | `  param a : ms = 1 "x"\n  param b : ms = 2 "y";` | E0101 | 5:3 | `expected ';', found 'param'` |
| 28 | `  state v : mV = 0 mV "v"; dynamics { d(v)/dt = exp(1, 2) * (1 mV) / (1 ms); }` | E0302 | 4:49 | `'exp' takes 1 argument(s), got 2` |
| 29 | `  state v : mV = 0 mV "v"; dynamics { d(v)/dt = v^0.5 / (1 ms); }` | E0405 | 4:49 | `exponent of a dimensioned base (voltage [mV]) must be an integer literal` |
| 30 | `  state v : mV = 0 mV "v"; dynamics { d(v)/dt = exp(v) * (1 mV) / (1 ms); }` | E0404 | 4:53 | `argument of 'exp' must be dimensionless, got voltage [mV]` |
| 31 | `  state v : mV = 0 mV "v"; dynamics { d(v)/dt = v; }` | E0403 | 4:49 | `d(v)/dt must have dimension mV/ms (dim(v)/time), but the right-hand side has voltage [mV]` |
| 32 | `  param p : mV = 0 "p"; dynamics { d(p)/dt = 0 mV / (1 ms); }` | E0206 | 4:38 | `'p' is a parameter, not a state` |
| 33 | `  state g : nS = 0 nS "g"; on pre { g += 1 nS; }` | E0209 | 4:31 | `'on pre' is not allowed in a neuron component` |
| 34 | `  port in s_in : Spikes; on when t > 1 ms { emit s_in; }` | E0208 | 4:50 | `'s_in' is not an output spike port; emit needs 'port out s_in : Spikes'` |
| 35 | `  on when t == 1 ms { }` | E0108 | 4:13 | `'==' is not supported; compare with <, <=, > or >=` |
| 36 | `  state a : mV = 0 mV "a"; state b : mV = a "b";` | E0210 | 4:43 | `initial value of state 'b' may only use parameters and literals; 'a' is a state` |
| 37 | `  port in s_in : Spikes; state v : mV = 0 mV "v"; dynamics { d(v)/dt = s_in * (1 mV) / (1 ms); }` | E0208 | 4:72 | `spike port 's_in' cannot be used in an expression` |
| 38 | `  port out o : Voltage; state v : mV = 0 mV "v"; dynamics { d(v)/dt = o / (1 ms); }` | E0208 | 4:71 | `output port 'o' cannot be read in an expression` |
| 39 | `  state v : mV = 0 mV "v"; dynamics { d(v)/dt = 0 mV / (1 ms); d(v)/dt = 0 mV / (1 ms); }` | E0205 | 4:66 | `state 'v' already has an equation` |
| 40 | `  param tau : ms = 500 [1 .. 200] "x";` | E0502 | 4:20 | `default 500 is outside [1 .. 200]` |
| 41 | `  state v : mV = 0 mV "v"; dynamics { d(v)/dt = sqrt(v) / (1 ms); }` | E0407 | 4:49 | `sqrt of voltage [mV] is not a whole dimension` |
| 42 | `  state v : mV = 0 mV "v"; dynamics { d(v)/dt = min(v, 1 ms) / (1 ms); }` | E0401 | 4:49 | `dimension mismatch in 'min': left is voltage [mV], right is time [ms]` |
| 43 | `  state v : mV = 0 mV "v"; on when v > 0 mV { v = 1 ms; }` | E0402 | — | `cannot assign time [ms] to state 'v' of dimension voltage [mV]` |
| 44 | `  state v : mV = 0 mV "v"; on when v > 0 mV { refractory 2 mV; }` | E0408 | — | `refractory duration must have dimension time [ms], got voltage [mV]` |
| 45 | `  state v : mV = 0 mV "v"; on when v > 0 mV { v = if v > 0 mV then 1 mV else 1 ms; }` | E0401 | — | `dimension mismatch in 'if/else': left is voltage [mV], right is time [ms]` |
| 46 | `  solver rk4;` | E0203 | 4:3 | `duplicate 'solver'` |
| 47 | `  doc { status "maybe"; }` | E0508 | — | — |
| 48 | `  doc { simplifies "Not An Id"; }` | E0505 | — | — |
| 49 | `  state v : mV = 0 mV "v"; on when x > 0 mV { }` | E0201 | — | `unknown identifier 'x'` |
| 50 | `  on spikes x { }` | E0113 | 4:6 | — |
| 51 | `  parameter x : ms = 1;` | E0111 | 4:3 | — |

Full-source cases:
52. Missing solver:
    ```
    component bad : neuron {
      id "bionet.test.bad"; version "0.0.1"; rung 1;
      max_dt 0.1 ms;
    }
    ```
    -> E0204 at 1:11, `missing required field 'solver'`.
53. Bad version: header line 2 = `  id "bionet.test.bad"; version "1.0"; rung 1;` (+ line 3 skeleton
    header, `}`) -> E0504 at 2:33, `version must look like MAJOR.MINOR.PATCH, got "1.0"`.
54. Bad rung: line 2 = `  id "bionet.test.bad"; version "0.0.1"; rung 300;` -> E0503 at 2:47.
55. Bad id: line 2 = `  id "BioNet LIF"; version "0.0.1"; rung 1;` -> E0505 at 2:6.
56. max_dt dimension: line 3 = `  solver euler; max_dt 0.1 mV;` -> E0408 (`max_dt must have dimension time [ms], got voltage [mV]`).
57. max_dt zero: line 3 = `  solver euler; max_dt 0 ms;` -> E0506.
58. Unknown kind: line 1 = `component x : neurone {` (rest skeleton) -> E0103 at 1:15.
59. Trailing input: `skeleton("") + "x\n"` -> E0110 at 6:1.
60. Refractory in synapse: the case-14 synapse source plus effect `refractory 1 ms;` inside
    `on pre` -> E0209 `'refractory' is not allowed in a synapse component`.
61. On post in neuron: skeleton + `  state g : nS = 0 nS "g"; on post { g = 0 nS; }` -> E0209.
62. Exact linear violation: line 3 = `  solver exact_linear; max_dt 0.1 ms;` and body
    `  state v : mV = 0 mV "v"; dynamics { d(v)/dt = v * v / (1 mV) / (1 ms); }` -> E0509 at 4:49,
    `solver exact_linear needs d(v)/dt to be affine in v` (help None).
63. Multiple errors reported together: body `  param a : ms = 1 [5 .. 2] "a";\n  param a : ms = 1 "dup";`
    -> exactly 2 errors, sorted: [E0501 at 4:20, E0202 at 5:9].
64. Syntax errors stop the pipeline: body `  param a ms = 1 "a";\n  state v : mV = q "v";` ->
    exactly one diagnostic in total: E0101 at 4:11 (`expected ':', found 'ms'`). The unknown `q` on
    line 5 is NOT reported (E0201 would come from lower, which does not run after a syntax error), and
    no warnings appear either.
65. Unterminated string inside a component -> E0002 and nothing else of severity Error except
    possibly E0102 (assert first error is E0002).

Added invalid.rs cases (numbered after 74; `draft()`; one error expected unless stated):
77. Name too long: skeleton + `format!("  param {} : ms = 1 \"x\";", "a".repeat(65))` -> exactly one
    diagnostic in total: E0114 at 4:9, message `name '<65 a's>' is too long (65 characters, limit 64)`.
78. Bound port dimension mismatch: body `  state o : mV = 0 mV "o";\n  port out o : Current;` -> E0211 at
    5:12, message `output port 'o' of type Current has dimension current [pA], but state 'o' has dimension voltage [mV]`,
    help `Some("an output port is bound to the state of the same name and must have its dimension")`;
    no W0703 in the diagnostics. Same with the two lines swapped -> E0211 at 4:12 (always the port name).
79. Other repeats stay E0202 (each its own source, one error each):
    | body | E0202 at | help |
    |---|---|---|
    | `  state o : pA = 0 pA "o";\n  port out o : Current;\n  port out o : Current;` | 6:12 | `first declared at line 4` |
    | `  state s : dimensionless = 0 "s";\n  port out s : Spikes;` | 5:12 | `first declared at line 4` |
    | `  state x : pA = 0 pA "x";\n  port in x : Current;` | 5:11 | `first declared at line 4` |
    | `  state o : pA = 0 pA "o";\n  port out o : Current;\n  param o : pA = 0 "p";` | 6:9 | `first declared at line 4` |
80. Exact linear, coefficient depends on another state: line 3 = `  solver exact_linear; max_dt 0.1 ms;`,
    body `  state u : mV = 0 mV "u";\n  state v : mV = 0 mV "v";\n  dynamics { d(v)/dt = (u - v) / (1 ms); }`
    -> E0509 at 6:24, message `solver exact_linear: the coefficients of d(v)/dt depend on state 'u'`,
    help `Some("exact_linear needs d(x)/dt = a*x + b where a and b use only parameters, inputs, dt and literals")`.
81. Exact linear, coefficient depends on time: line 3 as in 80, body
    `  state v : mV = 0 mV "v";\n  dynamics { d(v)/dt = (1 mV) * heaviside(t - 5 ms) / (1 ms) - v / (1 ms); }`
    -> E0509 at 5:24, message `solver exact_linear: the coefficients of d(v)/dt depend on time 't'`.

### whitelist.rs (A1, lane L-whitelist)
All seven new names compile (IR shape, no warnings, `validate_ir` clean); E0303 for a literal, a quantity, an
expression, a parameter with a unit, a state and `idx` as seed; unknown seed name -> E0201 with suggestion; E0404
for `sin(v)` (mV) and `cos(t)`; E0302 for wrong arity; E0109 for declaring any of the seven names; `idx`/`pop_size`/
`rand_*` allowed in inits while `t` is not (E0210); `idx` is dimensionless; a seed used only by `rand_*` is not
unused; `rand_*`/`idx` in an exact_linear coefficient are admissible; LaTeX strings; `validate_ir` seed message.
Tests changed by A1: the render case and `validate_ir_catches_foreign_ir` use `tan` (no longer `sin`) as the
non-whitelisted example; the property generator skips `rand_*`.

### render.rs
66. `lif_equations_text` — `equations(&lif_ir).text ==`
    `["d(v)/dt = (v_rest - v) / tau_m + i_syn / c_m", "when v >= v_th: v = v_reset; emit spikes; refractory t_ref"]`.
67. `lif_equations_latex` — `equations(&lif_ir).latex ==` (raw strings)
    - `r"\frac{\mathrm{d}v}{\mathrm{d}t} = \frac{v_{\mathrm{rest}} - v}{\tau_{m}} + \frac{i_{\mathrm{syn}}}{c_{m}}"`
    - `r"\text{when}\ v \ge v_{\mathrm{th}}:\quad v \leftarrow v_{\mathrm{reset}};\ \text{emit}\ \mathrm{spikes};\ \text{refractory}\ t_{\mathrm{ref}}"`
68. `units_demo_equations_text` — the 4 strings in 4.2.
69. `text_parens` (build Exprs by hand; `x`,`a`,`b`,`c` Vars):
    `Pow(x,2)`->`x^2`; `Neg(Pow(x,2))`->`-x^2`; `Pow(Neg(x),2)`->`(-x)^2`; `Pow(x,Neg(2))`->`x^-2`;
    `Pow(Pow(a,b),c)`->`(a^b)^c`; `Pow(a,Pow(b,c))`->`a^b^c`; `Sub(a,Sub(b,c))`->`a - (b - c)`;
    `Sub(Sub(a,b),c)`->`a - b - c`; `Mul(a,Div(b,c))`->`a * (b / c)`; `Div(Mul(a,b),c)`->`a * b / c`;
    `Neg(Neg(x))`->`-(-x)`; `Neg(Add(a,b))`->`-(a + b)`; `Add(a,Neg(b))`->`a + -b`;
    `Call("max",[a,b])`->`max(a, b)`; `If(Gt(x,0),a,b)`->`if x > 0 then a else b`;
    `Add(If(Gt(x,0),a,b),c)`->`(if x > 0 then a else b) + c`; `Num(-5)` alone -> `-5`;
    `Pow(Num(-5),2)` -> `(-5)^2`.
70. `cond_text_parens` — `And(Or(Lt(a,b),Lt(c,x)),Not(Lt(a,c)))` -> `(a < b or c < x) and not a < c`;
    `Not(And(Lt(a,b),Lt(b,c)))` -> `not (a < b and b < c)`.
71. `latex_cases` — `Div(a,b)`->`\frac{a}{b}`; `Mul(a,b)`->`a \cdot b`; `Call exp [x]`->`\exp\left(x\right)`;
    `sqrt`->`\sqrt{x}`; `abs`->`\left|x\right|`; `sigmoid`->`\sigma\left(x\right)`;
    `heaviside`->`\Theta\left(x\right)`; `clamp [x,a,b]`->`\operatorname{clamp}\left(x, a, b\right)`;
    `Pow(Div(a,b),2)`->`{\left(\frac{a}{b}\right)}^{2}`; `Pow(x,2)`->`{x}^{2}`;
    `Call("pow",[x,2])`->`{x}^{2}`; `Neg(Add(a,b))`->`-\left(a + b\right)`;
    `If(Gt(x,0),a,b)`->`\begin{cases} a & \text{if } x > 0 \\ b & \text{otherwise} \end{cases}`;
    `Mul(a, Neg(b))` -> `a \cdot \left(-b\right)`; `Call("sin",[x])` -> `\operatorname{sin}\left(x\right)`.
72. `var_latex_cases` — every example in 3.11.
73. `effect_and_trigger_latex` — AddTo{g, Var w} -> `g \leftarrow g + w`; AddTo{g, Sub(a,b)} ->
    `g \leftarrow g + \left(a - b\right)`; `Trigger::OnPre` -> `\text{on pre}`;
    `OnInputSpike("s")` -> `\text{on spike}\ s`; event_text of `{OnPost, []}` -> `on post:`.
74. `validate_ir_catches_foreign_ir` — take the LIF IR, replace odes[0].rhs with `Call("sin",[Var v])`
    -> `validate_ir` == `["function 'sin' is not allowed"]`; replace instead with `Var("zz")` ->
    `["unknown variable 'zz'"]`; push Effect::Emit{port:"i_syn"} into events[0] ->
    contains `"'i_syn' is not an output spike port"`.

---

## 8. Property checks (plain loops, deterministic, in `tests/suite/props.rs` unless noted)

P1. `text_render_roundtrip` (2000 iterations, `Rng(0x5EED)`): generate a random parser-canonical
   Expr: `gen_expr(depth)`: if depth == 0 or `below(3) == 0` -> leaf: Var from
   `["a","b","x","y","gain"]` or Num from `[0.0, 1.0, 2.5, 0.001, 1e6, 123.456, 3.0]` (50/50).
   Else pick uniformly: Neg, Bin(Add|Sub|Mul|Div|Pow), Call(random ALLOWED_FUNCTIONS entry with that
   many args), If(gen_cond(depth-1), gen_expr(depth-1), gen_expr(depth-1)). `gen_cond(depth)`: if
   depth == 0 or below(2)==0 -> random comparison of two gen_expr(depth-1 saturating), else
   And/Or/Not of gen_cond(depth-1). Start depth 5. Build source:
   skeleton with params `a b x y gain` all `: dimensionless = 1 "p";` and
   `  state s : dimensionless = {expr_text(e)} "s";`. `compile_with(draft())` must be Ok and
   `ir.states[0].init == e`. On failure print the seed iteration, the text and the diagnostics.
P2. `latex_balanced`: for the same 2000 exprs, `expr_latex` has equal counts of `{` and `}`, equal
   counts of `\left` and `\right`, and does not panic.
P3. `truncation_never_panics`: for every char boundary i of LIF, `compile_with(&LIF[..i], draft())`
   returns (Ok or Err) and every diagnostic satisfies: `span.start <= span.end <= src.len()`,
   `src.is_char_boundary(span.start)`, `line >= 1`, `col >= 1`. Same for LIF with the char at each
   position deleted.
P4. `token_soup_never_panics`: vocabulary `["component","x",":","neuron","{","}","(",")","[","]",";",
   "param","state","port","in","out","d","dt","=","+=","+","-","*","/","^","<",">=","==","..","1",
   "2.5","ms","mV","\"s\"","if","then","else","and","not","on","when","emit","doc","dynamics","max_dt",
   "solver","euler","?","//","/*"]`; 2000 sequences of length `below(60)` joined by spaces, each
   also wrapped as `component x : neuron { ... }`; must not panic; diagnostics satisfy the P3 span
   invariants.
P5. `unit_scaling`: for each unit u in `units::all()` and v in `[0.0, 1.0, 2.5, -65.0, 0.001]`,
   compile skeleton + `  param p : {u.name} = {v} "p";` (draft) and assert_close
   `params[0].default == units::to_internal(v, &u.name).unwrap()`, `params[0].dim == u.dim`,
   `params[0].unit_label == u.name`.
P6. `whitespace_comment_insensitive` (unit test in `src/lib.rs`, it needs `lexer::lex`): rebuild LIF by
   joining the source slices of its tokens with `" /* c */\n  "`; `compile` of the result must give an
   IR equal to `compile(LIF)`.
P7. `dim_algebra` (in units.rs, already listed in step 3).

---

## 9. Pitfalls (read before coding)

1. `1..200` must lex as three tokens; never consume `.` unless followed by a digit.
2. `Dim::mul/div/pow` in core use unchecked i8 arithmetic -> panic in debug on overflow. Use the
   checked helpers everywhere.
3. Param defaults and range bounds are signed literals, not expressions; `-50` is one `signed_num`.
   In expressions, `-50 mV` is `Neg(Num(50))`.
4. Plain numbers are dimensionless, including `0`: `v >= 0` is a dimension error; write `0 mV`.
   This is deliberate (didactic strictness).
5. Unit names are reserved, so nobody can name a parameter `s`, `V` or `Hz`.
6. Hz conversion: divide by 1000 (Scale), don't multiply by 0.001.
7. serde_json cannot encode NaN/inf: reject non-finite values (E0507) so the IR always serialises.
8. Rust `{}` for f64 never uses exponent notation (`1e21` prints as 22 digits) — acceptable; it is
   still shortest-round-trip, which the text round-trip property relies on.
9. Columns count `char`s, not bytes; spans are byte offsets. Caret rendering must convert.
10. Speculative parsing must not leak diagnostics from the failed branch: parser functions return
    `Result<_, Diagnostic>` and only item/statement-level recovery pushes into `diags`.
11. Deep nesting would overflow the stack without the depth guard (E0112). Render functions recurse
    over IR without a guard; IR from parsing is bounded by the guard, foreign IR is not (documented).
12. Rendering from IR shows internal-unit numbers with no units (`(1 mV)` renders as `1`, `0.5 s`
    as `500`). This is a property of the frozen IR, see Needs.
13. The CONTRACT example uses `v_rest`, `c_m`, `v_reset`, `t_ref` without declaring them; it is a
    shape sketch. Real files must declare every symbol (the LIF fixture does).
14. `d` is not reserved; the ODE form is recognised positionally inside `dynamics`.
15. Do not use `HashMap` iteration order for any output (diagnostic order, suggestions, IR order).
16. `include_str!` paths are relative to the file containing the macro.
17. Poisoned (`None`) dims must suppress follow-up errors; every test with "exactly one error"
    depends on this.
18. Doc strings may contain `'`, `//` and `/*` — strings are lexed before comments are considered.
19. Test fixtures never use the reserved builtin ids `bionet.lif`, `bionet.poisson`, `bionet.exp_cond`,
    `bionet.exp_cond_stdp` (they name the canonical library components, with other parameters); use
    `test.*` or `bionet.test.*` ids.
20. A bound out port and its state share one symbol-table entry (the state) but are TWO IR entries
    (one `StateDecl`, one `PortDecl`). Do not drop the port when lowering, and do not emit W0703 for it.
21. E0509 must agree with codegen §5.3 bit for bit: port the simplifying constructors and `lin`
    literally (2.8). A "smarter" or a cruder affinity test makes dsl accept files codegen rejects, or
    the reverse.

## 10. Needs from other lanes (do not implement; copy into docs/NEEDS.md in step 16)

1. **Contract (coordinator): document the output-port binding convention.** dsl, codegen (§3.2
   steps 3/7) and julia-engine (D3) all use: a non-Spikes `out` port's value is the state with the
   same name and dimension (both appear in the IR). CONTRACT.md should state this. An out port with
   no such state gets dsl warning W0703 and is rejected by codegen. Still open (optional): a port
   whose value is a derived expression (e.g. `out i : Current = g * (e_rev - v_post)`) needs a state
   today; a future `value: Option<Expr>` on `PortDecl` would remove that.
2. **Contract / library: no randomness in the whitelist.** A Poisson input component cannot be
   expressed (`ir.rs` allows only deterministic functions). Proposal: `Trigger::Poisson(Expr /*rate*/)`
   or a builtin counter-based `rand_uniform()` keyed per CONTRACT determinism rules.
3. **Contract: projection weight vs synapse params.** `ProjSpec.weight` has no defined link to a
   synapse component parameter (the CONTRACT example uses `g += w`). Proposal: convention "a synapse
   param named `w` receives ProjSpec.weight", documented in CONTRACT.
4. **app lane:** `ParamDecl.unit_label` is display-only and values are internal. Convert for display
   with `bionet_dsl::units::from_internal(value, &unit_label)` and back with `to_internal`.
5. **codegen lane:** call `bionet_dsl::validate_ir(&ir)` (or re-check `Expr::Call` names against
   `bionet_dsl::ALLOWED_FUNCTIONS`) before emitting Julia, for IR that did not come straight from
   `compile` (JSON files, documents). dsl mirrors three codegen rules (identifier length <= 64, the
   out-port/state binding, and the ExactLinear `lin` + coefficient check of §5.2/§5.3); if codegen
   changes any of them, tell the dsl lane so both stay identical.
6. **julia-engine / refengine:** refractory semantics (which states are clamped, whether ODEs are
   integrated during refractoriness) are not defined by the contract; dsl only checks the duration is
   a time.
7. **Contract (optional):** IR keeps no source units for literals, so rendered equations show internal
   numbers. If wanted, add `Expr::Qty { value, unit_label }` or keep `.bn` text as the doc source.
8. **Contract:** `solver` and `max_dt` are mandatory in IR even for event-only components; dsl
   therefore requires them in every `.bn` file.

## 11. Uncertainties / decisions taken (flag to the coordinator, do not re-decide)

- Conditional syntax is `if c then a else b`, not `c ? a : b` (IR comment only describes semantics).
- `live` defaults to false when neither `live` nor `recompile` is written.
- Completeness requires one, paragraph, derivation, grounding, >=1 ref, >=1 misconception, a valid
  status, and a doc string on every param and state. `simplifies`, `elaborates`, `experiment` are
  optional. This is stricter than the CONTRACT sketch (which has no per-param docs).
- Literal `0` is not dimension-polymorphic.
- `exact_linear` uses codegen's rule exactly (§5.2 `lin`, §5.3): each rhs must be affine in its own
  state, and the coefficients a and b must not mention ANY state (including states without an ODE)
  or `t`; params, inputs, `dt` and literals are allowed. So coupled systems like
  `d(v)/dt = (u - v)/tau` are rejected under `exact_linear` (use `exp_euler`), even though each ODE
  alone is affine.
- A non-Spikes `out` port binds to the same-named state of the same dimension (codegen §3.2,
  julia-engine D3); a dimension mismatch is E0211. An unbound one stays a warning (W0703), not an
  error, so drafts compile in dsl even though codegen rejects them.
- Declared names are limited to 64 chars (E0114) to match codegen; the component name is checked too,
  although codegen does not need it.
- `refractory` only in neuron components; `on pre`/`on post` only in synapse/plasticity components.
- One component per file.
- `unit_label` for compound units is the whitespace-stripped source text.

## 12. Verify commands

Let `<dir>` be the basename of your working copy (unique per lane; `dn1-build` keys on it).

After each checkpoint (from the copy root, locally):
```bash
dn1-build check
```
Then targeted tests (replace FILTER, e.g. `lexer`, `parser`, `invalid`, `render`; omit for all):
```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
export PATH=$HOME/tools/nextest:$PATH
cd ~/code/<dir>
CARGO_TARGET_DIR=$HOME/code/targets/<dir>-test cargo nextest run -p bionet-dsl FILTER
EOF
```
Final (after `dn1-build check` passes): clippy and the full crate suite concurrently, then wait:
```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
export PATH=$HOME/tools/nextest:$PATH
cd ~/code/<dir>
CARGO_TARGET_DIR=$HOME/code/targets/<dir>-clippy cargo clippy -p bionet-dsl --all-targets --message-format=short -- -D warnings > /tmp/<dir>-clippy.log 2>&1 & p1=$!
CARGO_TARGET_DIR=$HOME/code/targets/<dir>-test cargo nextest run -p bionet-dsl > /tmp/<dir>-test.log 2>&1 & p2=$!
wait $p1; c1=$?; wait $p2; c2=$?
echo "clippy=$c1 tests=$c2"
tail -n 30 /tmp/<dir>-clippy.log; tail -n 40 /tmp/<dir>-test.log
EOF
```
Summarise failures; do not paste full logs. Never `cargo clean` outside your own target dirs.

## 13. Definition of done

- [ ] `crates/bionet-dsl` exists with exactly the layout in section 1; deps = bionet-core (+ serde_json dev).
- [ ] No file outside `crates/bionet-dsl/` changed except `docs/NEEDS.md` (dsl section appended).
- [ ] Public API matches sections 3.4-3.11 (names and signatures).
- [ ] All 13 units with the factors in 2.4; Hz via exact division.
- [ ] Every error code in section 6 is produced by at least one test (grep the test files for each
      code string before declaring done; add a minimal test for any missing one).
- [ ] All tests in sections 5, 7, 8 exist and pass under `cargo nextest run -p bionet-dsl` on dn1.
- [ ] `cargo clippy -p bionet-dsl --all-targets -- -D warnings` clean.
- [ ] `dn1-build check` (whole workspace, all targets) passes.
- [ ] `compile(lif.bn)` yields exactly the IR in 4.1 with no warnings; the LaTeX/text equations match 7.66/7.67.
- [ ] No `unsafe`, no `unwrap()`/`expect()` on user-controlled data in `src/` (tests may unwrap),
      no panics on any input (P3, P4).
- [ ] Final report lists: test count, any deviation from this plan with justification, and the
      contents added to NEEDS.md.
