//! Diagnostics: codes, messages and the human-readable renderer.
use crate::span::Span;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Code {
    UnexpectedChar,
    UnterminatedString,
    BadEscape,
    BadNumber,
    UnterminatedComment,
    UnexpectedToken,
    UnexpectedEof,
    UnknownKind,
    UnknownSolver,
    UnknownDifferentiable,
    UnknownPortType,
    UnknownDocField,
    EqualityNotSupported,
    ReservedName,
    TrailingInput,
    UnknownItem,
    NestingTooDeep,
    UnknownTrigger,
    NameTooLong,
    UnknownIdentifier,
    DuplicateName,
    DuplicateField,
    MissingField,
    DuplicateOde,
    NotAState,
    UnknownUnit,
    BadPortUse,
    NotAllowedForKind,
    InitNotConstant,
    PortStateDimMismatch,
    PlasticityShape,
    DisallowedFunction,
    WrongArity,
    BadSeed,
    DimMismatch,
    AssignDim,
    OdeDim,
    NeedDimensionless,
    NonIntegerExponent,
    DimOverflow,
    OddSqrt,
    ExpectedDim,
    BadRange,
    DefaultOutOfRange,
    BadRung,
    BadVersion,
    BadId,
    BadMaxDt,
    NonFinite,
    BadStatus,
    NotLinear,
    MissingDidactic,
    MissingParamDoc,
    MissingStateDoc,
    UnusedParam,
    UnusedInput,
    UnboundOutput,
}

impl Code {
    pub fn as_str(self) -> &'static str {
        use Code::*;
        match self {
            UnexpectedChar => "E0001",
            UnterminatedString => "E0002",
            BadEscape => "E0003",
            BadNumber => "E0004",
            UnterminatedComment => "E0005",
            UnexpectedToken => "E0101",
            UnexpectedEof => "E0102",
            UnknownKind => "E0103",
            UnknownSolver => "E0104",
            UnknownDifferentiable => "E0105",
            UnknownPortType => "E0106",
            UnknownDocField => "E0107",
            EqualityNotSupported => "E0108",
            ReservedName => "E0109",
            TrailingInput => "E0110",
            UnknownItem => "E0111",
            NestingTooDeep => "E0112",
            UnknownTrigger => "E0113",
            NameTooLong => "E0114",
            UnknownIdentifier => "E0201",
            DuplicateName => "E0202",
            DuplicateField => "E0203",
            MissingField => "E0204",
            DuplicateOde => "E0205",
            NotAState => "E0206",
            UnknownUnit => "E0207",
            BadPortUse => "E0208",
            NotAllowedForKind => "E0209",
            InitNotConstant => "E0210",
            PortStateDimMismatch => "E0211",
            PlasticityShape => "E0212",
            DisallowedFunction => "E0301",
            WrongArity => "E0302",
            BadSeed => "E0303",
            DimMismatch => "E0401",
            AssignDim => "E0402",
            OdeDim => "E0403",
            NeedDimensionless => "E0404",
            NonIntegerExponent => "E0405",
            DimOverflow => "E0406",
            OddSqrt => "E0407",
            ExpectedDim => "E0408",
            BadRange => "E0501",
            DefaultOutOfRange => "E0502",
            BadRung => "E0503",
            BadVersion => "E0504",
            BadId => "E0505",
            BadMaxDt => "E0506",
            NonFinite => "E0507",
            BadStatus => "E0508",
            NotLinear => "E0509",
            MissingDidactic => "E0601",
            MissingParamDoc => "E0602",
            MissingStateDoc => "E0603",
            UnusedParam => "W0701",
            UnusedInput => "W0702",
            UnboundOutput => "W0703",
        }
    }

    pub fn severity(self) -> Severity {
        if self.as_str().starts_with('W') {
            Severity::Warning
        } else {
            Severity::Error
        }
    }

    /// E00xx (lexical) and E01xx (syntax) codes stop the pipeline before lowering.
    pub fn is_syntax(self) -> bool {
        let s = self.as_str();
        s.starts_with("E00") || s.starts_with("E01")
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Diagnostic {
    pub code: Code,
    pub severity: Severity,
    pub message: String,
    pub span: Span,
    pub help: Option<String>,
}

impl Diagnostic {
    pub fn new(code: Code, span: Span, message: impl Into<String>) -> Self {
        Diagnostic { code, severity: code.severity(), message: message.into(), span, help: None }
    }
    pub fn with_help(mut self, h: impl Into<String>) -> Self {
        self.help = Some(h.into());
        self
    }
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let sev = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        write!(f, "{}:{}: {}[{}]: {}", self.span.line, self.span.col, sev, self.code.as_str(), self.message)
    }
}

fn render_one(src: &str, file: &str, d: &Diagnostic) -> String {
    let sev = match d.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
    };
    let line = d.span.line;
    let pad = " ".repeat(line.to_string().len());
    // Locate the source line containing span.start (clamped, char-boundary safe).
    let mut start = d.span.start.min(src.len());
    while start > 0 && !src.is_char_boundary(start) {
        start -= 1;
    }
    let line_start = src[..start].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let mut line_end = src[start..].find('\n').map(|i| start + i).unwrap_or(src.len());
    if line_end > line_start && src.as_bytes()[line_end - 1] == b'\r' {
        line_end -= 1;
    }
    let text = &src[line_start..line_end.max(line_start)];
    let mut end = d.span.end.min(line_end).max(start);
    while end > start && !src.is_char_boundary(end) {
        end -= 1;
    }
    let carets = src.get(start..end).map(|s| s.chars().count()).unwrap_or(0).max(1);
    let mut out = String::new();
    out.push_str(&format!("{sev}[{}]: {}\n", d.code.as_str(), d.message));
    out.push_str(&format!("{pad}--> {file}:{line}:{}\n", d.span.col));
    out.push_str(&format!("{pad} |\n"));
    out.push_str(&format!("{line} | {text}\n"));
    out.push_str(&format!("{pad} | {}{}\n", " ".repeat((d.span.col as usize).saturating_sub(1)), "^".repeat(carets)));
    if let Some(h) = &d.help {
        out.push_str(&format!("{pad} = help: {h}\n"));
    }
    out
}

pub fn render_diagnostics(src: &str, file: &str, diags: &[Diagnostic]) -> String {
    diags.iter().map(|d| render_one(src, file, d)).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    const BAD: &str = "component bad : neuron {\n  id \"bionet.test.bad\"; version \"0.0.1\"; rung 1;\n  solver euler; max_dt 0.1 ms;\n  param tau : ms = 10 \"Time constant.\";\n  state v : mV = 0 mV \"Voltage.\";\n  port in i_in : Current;\n  dynamics {\n    d(v)/dt = -v/tau + i_in;\n  }\n}\n";

    fn snippet_diag(help: Option<&str>) -> Diagnostic {
        let off = BAD.find("-v/tau + i_in").unwrap();
        let end = off + "-v/tau + i_in".len();
        let mut d = Diagnostic::new(
            Code::DimMismatch,
            Span { start: off, end, line: 8, col: 15 },
            "dimension mismatch in '+': left is mV/ms, right is current [pA]",
        );
        if let Some(h) = help {
            d = d.with_help(h);
        }
        d
    }

    const EXPECTED: &str = concat!(
        "error[E0401]: dimension mismatch in '+': left is mV/ms, right is current [pA]\n",
        " --> bad.bn:8:15\n",
        "  |\n",
        "8 |     d(v)/dt = -v/tau + i_in;\n",
        "  |               ^^^^^^^^^^^^^\n",
    );

    #[test]
    fn code_strings() {
        assert_eq!(Code::DimMismatch.as_str(), "E0401");
        assert_eq!(Code::UnusedParam.as_str(), "W0701");
        assert_eq!(Code::UnusedParam.severity(), Severity::Warning);
        assert!(Code::ReservedName.is_syntax());
        assert!(!Code::DimMismatch.is_syntax());
    }

    #[test]
    fn display_format() {
        let d = Diagnostic::new(Code::DimMismatch, Span { start: 0, end: 1, line: 8, col: 15 }, "x");
        assert_eq!(d.to_string(), "8:15: error[E0401]: x");
    }

    #[test]
    fn render_snippet() {
        assert_eq!(render_diagnostics(BAD, "bad.bn", &[snippet_diag(None)]), EXPECTED);
    }

    #[test]
    fn render_help_line() {
        let got = render_diagnostics(BAD, "bad.bn", &[snippet_diag(Some("h"))]);
        assert_eq!(got, format!("{EXPECTED}  = help: h\n"));
    }

    #[test]
    fn render_two_blocks() {
        let d = snippet_diag(None);
        let got = render_diagnostics(BAD, "bad.bn", &[d.clone(), d]);
        assert_eq!(got, format!("{EXPECTED}\n{EXPECTED}"));
    }
}
