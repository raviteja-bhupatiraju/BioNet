//! Wire helpers: JSON-lines encoding, capped line reading, LISTENING parsing, command validation.
use crate::error::HostError;
use bionet_proto::{Command, Event};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineRead {
    Line,
    TooLong,
    Eof,
}

/// Encode as one JSON line: serde_json::to_vec(cmd) + b'\n'.
pub fn encode_command(cmd: &Command) -> Vec<u8> {
    let mut v = serde_json::to_vec(cmd).unwrap_or_default();
    v.push(b'\n');
    v
}

/// Blank/whitespace-only -> Ok(None). Invalid UTF-8 or JSON or wrong shape -> Err(description, max 200 chars of the line).
pub fn decode_line(line: &[u8]) -> Result<Option<Event>, String> {
    if line.iter().all(|b| b.is_ascii_whitespace()) {
        return Ok(None);
    }
    match serde_json::from_slice::<Event>(line) {
        Ok(ev) => Ok(Some(ev)),
        Err(e) => {
            let text: String = String::from_utf8_lossy(line).chars().take(200).collect();
            Err(format!("{e}: {text}"))
        }
    }
}

/// Reads up to and including b'\n' into `buf` (cleared first), strips trailing "\n" and "\r".
/// If more than `cap` bytes precede the newline: consumes through the newline (or EOF), leaves buf empty,
/// returns TooLong. EOF with no bytes -> Eof; EOF after some bytes -> Line.
pub fn read_line_capped<R: std::io::BufRead>(r: &mut R, cap: usize, buf: &mut Vec<u8>) -> std::io::Result<LineRead> {
    buf.clear();
    let mut too_long = false;
    let mut any = false;
    loop {
        let avail = match r.fill_buf() {
            Ok(a) => a,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        if avail.is_empty() {
            if too_long {
                buf.clear();
                return Ok(LineRead::TooLong);
            }
            if any {
                if buf.last() == Some(&b'\r') {
                    buf.pop();
                }
                return Ok(LineRead::Line);
            }
            return Ok(LineRead::Eof);
        }
        any = true;
        let nl = avail.iter().position(|&b| b == b'\n');
        let chunk_len = nl.unwrap_or(avail.len());
        if !too_long {
            if buf.len() + chunk_len > cap {
                too_long = true;
                buf.clear();
            } else {
                buf.extend_from_slice(&avail[..chunk_len]);
            }
        }
        let consumed = if nl.is_some() { chunk_len + 1 } else { chunk_len };
        r.consume(consumed);
        if nl.is_some() {
            if too_long {
                buf.clear();
                return Ok(LineRead::TooLong);
            }
            if buf.last() == Some(&b'\r') {
                buf.pop();
            }
            return Ok(LineRead::Line);
        }
    }
}

/// Trim whitespace both sides; must be exactly "LISTENING " + decimal u16 in 1..=65535. Else None.
pub fn parse_listening(line: &str) -> Option<u16> {
    let rest = line.trim().strip_prefix("LISTENING ")?;
    if rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    match rest.parse::<u16>() {
        Ok(0) | Err(_) => None,
        Ok(p) => Some(p),
    }
}

/// line.trim_start().starts_with("LISTENING")
pub fn is_listen_attempt(line: &str) -> bool {
    line.trim_start().starts_with("LISTENING")
}

/// Hello -> InvalidCommand; Step{0} -> InvalidCommand; Run{speed} non-finite or < 0 -> InvalidCommand;
/// SetParam{value} non-finite -> InvalidCommand; everything else Ok.
/// (NaN would serialize as JSON null and break the engine.)
pub fn validate_command(cmd: &Command) -> Result<(), HostError> {
    let bad = |m: &str| Err(HostError::InvalidCommand { message: m.to_string() });
    match cmd {
        Command::Hello { .. } => bad("Hello is sent by the host"),
        Command::Step { steps: 0 } => bad("Step needs at least 1 step"),
        Command::Run { speed } if !speed.is_finite() || *speed < 0.0 => bad("Run speed must be finite and >= 0"),
        Command::SetParam { value, .. } if !value.is_finite() => bad("SetParam value must be finite"),
        _ => Ok(()),
    }
}

/// Variant name of a command.
pub fn command_name(cmd: &Command) -> &'static str {
    match cmd {
        Command::Hello { .. } => "Hello",
        Command::LoadComponent(_) => "LoadComponent",
        Command::Build(_) => "Build",
        Command::Run { .. } => "Run",
        Command::Pause => "Pause",
        Command::Step { .. } => "Step",
        Command::SetParam { .. } => "SetParam",
        Command::Probe { .. } => "Probe",
        Command::Checkpoint => "Checkpoint",
        Command::Seek { .. } => "Seek",
        Command::Shutdown => "Shutdown",
    }
}

/// Error codes the engine can emit for `cmd` (copied from julia-engine.md section 3.3; keep in sync).
/// Codes that belong to no specific command (`bad_json`, `unknown_command`, `internal`, and `protocol_mismatch`
/// after the handshake) are in no set except as listed, so they are never attributed.
pub fn error_codes_for(cmd: &Command) -> &'static [&'static str] {
    match cmd {
        Command::Hello { .. } => &["protocol_mismatch"],
        Command::LoadComponent(_) => &[
            "bad_command",
            "ir_invalid",
            "unsupported",
            "codegen_unavailable",
            "codegen_error",
            "codegen_bad_input",
            "kernel_compile",
            "kernel_mismatch",
            "kernel_alloc",
            "kernel_runtime",
        ],
        Command::Build(_) => &[
            "unknown_component",
            "build_failed",
            "unsupported",
            "codegen_unavailable",
            "codegen_error",
            "codegen_bad_input",
            "kernel_compile",
            "kernel_mismatch",
            "kernel_alloc",
            "kernel_runtime",
        ],
        Command::Run { .. } => &["not_built", "bad_value"],
        Command::Pause => &[],
        Command::Step { .. } => &["not_built", "kernel_runtime", "nonfinite_state"],
        Command::SetParam { .. } => {
            &["not_built", "unknown_pop", "unknown_param", "param_not_live", "param_out_of_range", "bad_value"]
        }
        Command::Probe { .. } => &["not_built", "unknown_pop", "unknown_state", "bad_neuron_index", "probe_too_large"],
        Command::Checkpoint => &["not_built"],
        Command::Seek { .. } => &["not_built", "seek_failed"],
        Command::Shutdown => &[],
    }
}

/// error_codes_for(cmd).contains(&code)
pub fn error_belongs_to(cmd: &Command, code: &str) -> bool {
    error_codes_for(cmd).contains(&code)
}

/// Variant name of an event.
pub fn event_name(ev: &Event) -> &'static str {
    match ev {
        Event::Ready { .. } => "Ready",
        Event::ComponentLoaded { .. } => "ComponentLoaded",
        Event::Built { .. } => "Built",
        Event::Frame { .. } => "Frame",
        Event::Error { .. } => "Error",
        Event::Stats { .. } => "Stats",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::minimal_component;
    use bionet_core::ir::Kind;
    use std::io::{BufReader, Cursor};

    #[test]
    fn parse_listening_cases() {
        assert_eq!(parse_listening("LISTENING 5000"), Some(5000));
        assert_eq!(parse_listening("LISTENING 5000\r"), Some(5000));
        assert_eq!(parse_listening("  LISTENING 1 "), Some(1));
        assert_eq!(parse_listening("LISTENING 0"), None);
        assert_eq!(parse_listening("LISTENING 70000"), None);
        assert_eq!(parse_listening("LISTENING abc"), None);
        assert_eq!(parse_listening("LISTENING  5"), None);
        assert_eq!(parse_listening("listening 5"), None);
        assert_eq!(parse_listening("Precompiling X"), None);
        assert!(is_listen_attempt("LISTENING abc"));
        assert!(!is_listen_attempt("Precompiling"));
    }

    #[test]
    fn encode_shapes() {
        assert_eq!(encode_command(&Command::Pause), b"\"Pause\"\n");
        assert_eq!(encode_command(&Command::Hello { protocol: 1 }), b"{\"Hello\":{\"protocol\":1}}\n");
        assert_eq!(encode_command(&Command::Step { steps: 5 }), b"{\"Step\":{\"steps\":5}}\n");
        let b = encode_command(&Command::LoadComponent(minimal_component("a", Kind::Neuron)));
        assert_eq!(b.iter().filter(|&&c| c == b'\n').count(), 1);
        assert_eq!(*b.last().unwrap(), b'\n');
    }

    #[test]
    fn decode_cases() {
        let r = decode_line(br#"{"Ready":{"protocol":1,"engine":"x","engine_version":"0.1"}}"#).unwrap().unwrap();
        assert!(matches!(r, Event::Ready { protocol: 1, .. }));
        let f = decode_line(br#"{"Frame":{"step":3,"t_ms":3.0,"spikes":[["exc",[1,2]]],"probes":[]}}"#).unwrap().unwrap();
        match f {
            Event::Frame { step, spikes, .. } => {
                assert_eq!(step, 3);
                assert_eq!(spikes, vec![("exc".to_string(), vec![1u32, 2])]);
            }
            other => panic!("{other:?}"),
        }
        assert!(decode_line(b"{not json").is_err());
        assert!(decode_line(br#"{"Stats":{"ns_per_neuron_step":null,"ns_per_syn_event":1.0,"realtime_factor":1.0}}"#).is_err());
        assert!(decode_line(b"   \r").unwrap().is_none());
        assert!(decode_line(&[0xff, 0xfe]).is_err());
    }

    #[test]
    fn read_line_capped_cases() {
        let mut buf = Vec::new();
        let mut r = Cursor::new(b"ab\ncd\n".to_vec());
        assert_eq!(read_line_capped(&mut r, 10, &mut buf).unwrap(), LineRead::Line);
        assert_eq!(buf, b"ab");
        assert_eq!(read_line_capped(&mut r, 10, &mut buf).unwrap(), LineRead::Line);
        assert_eq!(buf, b"cd");
        assert_eq!(read_line_capped(&mut r, 10, &mut buf).unwrap(), LineRead::Eof);

        let mut r = Cursor::new(b"abc".to_vec());
        assert_eq!(read_line_capped(&mut r, 10, &mut buf).unwrap(), LineRead::Line);
        assert_eq!(buf, b"abc");
        assert_eq!(read_line_capped(&mut r, 10, &mut buf).unwrap(), LineRead::Eof);

        let mut r = Cursor::new(b"abcdefgh\nxy\n".to_vec());
        assert_eq!(read_line_capped(&mut r, 4, &mut buf).unwrap(), LineRead::TooLong);
        assert!(buf.is_empty());
        assert_eq!(read_line_capped(&mut r, 4, &mut buf).unwrap(), LineRead::Line);
        assert_eq!(buf, b"xy");
        assert_eq!(read_line_capped(&mut r, 4, &mut buf).unwrap(), LineRead::Eof);

        let mut r = Cursor::new(b"ab\r\n".to_vec());
        assert_eq!(read_line_capped(&mut r, 10, &mut buf).unwrap(), LineRead::Line);
        assert_eq!(buf, b"ab");

        let mut r = BufReader::with_capacity(3, Cursor::new(b"abcdefgh\nxy\nhello world\n".to_vec()));
        assert_eq!(read_line_capped(&mut r, 4, &mut buf).unwrap(), LineRead::TooLong);
        assert_eq!(read_line_capped(&mut r, 4, &mut buf).unwrap(), LineRead::Line);
        assert_eq!(buf, b"xy");
        assert_eq!(read_line_capped(&mut r, 100, &mut buf).unwrap(), LineRead::Line);
        assert_eq!(buf, b"hello world");
    }

    #[test]
    fn validate_rejects() {
        let bad = [
            Command::Hello { protocol: 1 },
            Command::Step { steps: 0 },
            Command::Run { speed: -1.0 },
            Command::Run { speed: f64::INFINITY },
            Command::Run { speed: f64::NAN },
            Command::SetParam { pop: "a".into(), name: "b".into(), value: f64::NAN },
        ];
        for c in &bad {
            assert!(matches!(validate_command(c), Err(HostError::InvalidCommand { .. })), "{c:?}");
        }
        for c in [Command::Step { steps: 5 }, Command::Run { speed: 0.0 }, Command::Pause, Command::Shutdown] {
            assert!(validate_command(&c).is_ok());
        }
    }

    #[test]
    fn error_code_table() {
        use bionet_core::ir::Kind;
        let ir = minimal_component("a", Kind::Neuron);
        let net = crate::testing::sample_network(1);
        let lc = Command::LoadComponent(ir);
        let b = Command::Build(net);
        assert_eq!(error_codes_for(&Command::Hello { protocol: 1 }), ["protocol_mismatch"]);
        assert_eq!(
            error_codes_for(&lc),
            [
                "bad_command", "ir_invalid", "unsupported", "codegen_unavailable", "codegen_error", "codegen_bad_input",
                "kernel_compile", "kernel_mismatch", "kernel_alloc", "kernel_runtime"
            ]
        );
        assert_eq!(
            error_codes_for(&b),
            [
                "unknown_component", "build_failed", "unsupported", "codegen_unavailable", "codegen_error",
                "codegen_bad_input", "kernel_compile", "kernel_mismatch", "kernel_alloc", "kernel_runtime"
            ]
        );
        assert_eq!(error_codes_for(&Command::Run { speed: 1.0 }), ["not_built", "bad_value"]);
        assert!(error_codes_for(&Command::Pause).is_empty());
        assert_eq!(error_codes_for(&Command::Step { steps: 1 }), ["not_built", "kernel_runtime", "nonfinite_state"]);
        let sp = Command::SetParam { pop: "a".into(), name: "b".into(), value: 1.0 };
        assert_eq!(
            error_codes_for(&sp),
            ["not_built", "unknown_pop", "unknown_param", "param_not_live", "param_out_of_range", "bad_value"]
        );
        let pr = Command::Probe { pop: "a".into(), state: "v".into(), neurons: vec![] };
        assert_eq!(
            error_codes_for(&pr),
            ["not_built", "unknown_pop", "unknown_state", "bad_neuron_index", "probe_too_large"]
        );
        assert_eq!(error_codes_for(&Command::Checkpoint), ["not_built"]);
        assert_eq!(error_codes_for(&Command::Seek { step: 3 }), ["not_built", "seek_failed"]);
        assert!(error_codes_for(&Command::Shutdown).is_empty());

        assert!(error_belongs_to(&Command::Step { steps: 1 }, "kernel_runtime"));
        assert!(!error_belongs_to(&Command::Step { steps: 1 }, "unknown_pop"));
        assert!(error_belongs_to(&b, "codegen_error"));
        assert!(error_belongs_to(&Command::Seek { step: 3 }, "seek_failed"));
        assert!(!error_belongs_to(&lc, "not_built"));
        for code in ["internal", "bad_json", "unknown_command"] {
            for c in [&lc, &b, &sp, &pr, &Command::Pause, &Command::Shutdown, &Command::Checkpoint, &Command::Seek { step: 1 }, &Command::Step { steps: 1 }, &Command::Run { speed: 1.0 }] {
                assert!(!error_belongs_to(c, code), "{code}");
            }
        }
    }
}
