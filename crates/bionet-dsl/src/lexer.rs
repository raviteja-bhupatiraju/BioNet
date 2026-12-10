//! Hand-written lexer. Never stops early; always ends with an `Eof` token.
use crate::diag::{Code, Diagnostic};
use crate::span::Span;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Tok {
    Ident(String),
    Num(f64),
    Str(String),
    LBrace,
    RBrace,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Semi,
    Colon,
    Comma,
    Eq,
    PlusEq,
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    Lt,
    Le,
    Gt,
    Ge,
    EqEq,
    NotEq,
    DotDot,
    Question,
    Eof,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Token {
    pub tok: Tok,
    pub span: Span,
}

struct Lx<'a> {
    src: &'a str,
    chars: Vec<(usize, char)>,
    i: usize,
    line: u32,
    col: u32,
}

impl Lx<'_> {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.i).map(|c| c.1)
    }
    fn peek_at(&self, n: usize) -> Option<char> {
        self.chars.get(self.i + n).map(|c| c.1)
    }
    fn byte(&self) -> usize {
        self.chars.get(self.i).map(|c| c.0).unwrap_or(self.src.len())
    }
    fn advance(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.i += 1;
        if c == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(c)
    }
    fn span_from(&self, start: usize, line: u32, col: u32) -> Span {
        Span { start, end: self.byte(), line, col }
    }
}

pub(crate) fn lex(src: &str) -> (Vec<Token>, Vec<Diagnostic>) {
    let mut lx = Lx { src, chars: src.char_indices().collect(), i: 0, line: 1, col: 1 };
    let mut toks = Vec::new();
    let mut diags = Vec::new();
    if lx.peek() == Some('\u{FEFF}') {
        lx.i += 1; // skipped without counting a column
    }
    while let Some(c) = lx.peek() {
        let (start, line, col) = (lx.byte(), lx.line, lx.col);
        if c.is_whitespace() {
            lx.advance();
            continue;
        }
        if c == '/' && lx.peek_at(1) == Some('/') {
            while let Some(c2) = lx.peek() {
                if c2 == '\n' {
                    break;
                }
                lx.advance();
            }
            continue;
        }
        if c == '/' && lx.peek_at(1) == Some('*') {
            lx.advance();
            lx.advance();
            let mut closed = false;
            while let Some(c2) = lx.advance() {
                if c2 == '*' && lx.peek() == Some('/') {
                    lx.advance();
                    closed = true;
                    break;
                }
            }
            if !closed {
                diags.push(Diagnostic::new(Code::UnterminatedComment, lx.span_from(start, line, col), "unterminated block comment"));
            }
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            while matches!(lx.peek(), Some(c2) if c2.is_ascii_alphanumeric() || c2 == '_') {
                lx.advance();
            }
            let span = lx.span_from(start, line, col);
            toks.push(Token { tok: Tok::Ident(src[span.start..span.end].to_string()), span });
            continue;
        }
        if c.is_ascii_digit() {
            lex_number(&mut lx, &mut toks, &mut diags, start, line, col);
            continue;
        }
        if c == '"' {
            lex_string(&mut lx, &mut toks, &mut diags, start, line, col);
            continue;
        }
        lx.advance();
        let n = lx.peek();
        let tok = match c {
            '{' => Some(Tok::LBrace),
            '}' => Some(Tok::RBrace),
            '(' => Some(Tok::LParen),
            ')' => Some(Tok::RParen),
            '[' => Some(Tok::LBracket),
            ']' => Some(Tok::RBracket),
            ';' => Some(Tok::Semi),
            ':' => Some(Tok::Colon),
            ',' => Some(Tok::Comma),
            '-' => Some(Tok::Minus),
            '*' => Some(Tok::Star),
            '/' => Some(Tok::Slash),
            '^' => Some(Tok::Caret),
            '?' => Some(Tok::Question),
            '+' if n == Some('=') => {
                lx.advance();
                Some(Tok::PlusEq)
            }
            '+' => Some(Tok::Plus),
            '=' if n == Some('=') => {
                lx.advance();
                Some(Tok::EqEq)
            }
            '=' => Some(Tok::Eq),
            '<' if n == Some('=') => {
                lx.advance();
                Some(Tok::Le)
            }
            '<' => Some(Tok::Lt),
            '>' if n == Some('=') => {
                lx.advance();
                Some(Tok::Ge)
            }
            '>' => Some(Tok::Gt),
            '!' if n == Some('=') => {
                lx.advance();
                Some(Tok::NotEq)
            }
            '.' if n == Some('.') => {
                lx.advance();
                Some(Tok::DotDot)
            }
            _ => None,
        };
        let span = lx.span_from(start, line, col);
        match tok {
            Some(tok) => toks.push(Token { tok, span }),
            None => diags.push(Diagnostic::new(Code::UnexpectedChar, span, format!("unexpected character '{c}'"))),
        }
    }
    let end = src.len();
    toks.push(Token { tok: Tok::Eof, span: Span { start: end, end, line: lx.line, col: lx.col } });
    (toks, diags)
}

fn lex_number(lx: &mut Lx, toks: &mut Vec<Token>, diags: &mut Vec<Diagnostic>, start: usize, line: u32, col: u32) {
    while matches!(lx.peek(), Some(c) if c.is_ascii_digit()) {
        lx.advance();
    }
    let mut malformed = false;
    let mut num_end = lx.byte();
    if lx.peek() == Some('.') {
        match lx.peek_at(1) {
            Some(d) if d.is_ascii_digit() => {
                lx.advance();
                while matches!(lx.peek(), Some(c) if c.is_ascii_digit()) {
                    lx.advance();
                }
                num_end = lx.byte();
            }
            Some('.') => {}
            _ => {
                malformed = true;
                lx.advance();
            }
        }
    }
    if !malformed && matches!(lx.peek(), Some('e' | 'E')) {
        let ok = match lx.peek_at(1) {
            Some(d) if d.is_ascii_digit() => true,
            Some('+' | '-') => matches!(lx.peek_at(2), Some(d) if d.is_ascii_digit()),
            _ => false,
        };
        if ok {
            lx.advance();
            if matches!(lx.peek(), Some('+' | '-')) {
                lx.advance();
            }
            while matches!(lx.peek(), Some(c) if c.is_ascii_digit()) {
                lx.advance();
            }
            num_end = lx.byte();
        }
    }
    let span = lx.span_from(start, line, col);
    let int_text = &lx.src[start..num_end];
    if malformed {
        let text = &lx.src[span.start..span.end];
        diags.push(
            Diagnostic::new(Code::BadNumber, span, format!("malformed number '{text}'")).with_help(format!("write {int_text}.0")),
        );
    }
    let span = Span { end: if malformed { span.end } else { num_end }, ..span };
    let mut value = int_text.parse::<f64>().unwrap_or(0.0);
    if !value.is_finite() {
        diags.push(Diagnostic::new(Code::NonFinite, span, "number is too large"));
        value = 0.0;
    }
    toks.push(Token { tok: Tok::Num(value), span });
}

fn lex_string(lx: &mut Lx, toks: &mut Vec<Token>, diags: &mut Vec<Diagnostic>, start: usize, line: u32, col: u32) {
    lx.advance(); // opening quote
    let mut text = String::new();
    loop {
        let Some(c) = lx.peek() else {
            let span = lx.span_from(start, line, col);
            diags.push(Diagnostic::new(Code::UnterminatedString, span, "unterminated string literal"));
            toks.push(Token { tok: Tok::Str(text), span });
            return;
        };
        match c {
            '"' => {
                lx.advance();
                let span = lx.span_from(start, line, col);
                toks.push(Token { tok: Tok::Str(text), span });
                return;
            }
            '\\' => {
                let (bs, bl, bc) = (lx.byte(), lx.line, lx.col);
                lx.advance();
                match lx.peek() {
                    None => {}
                    Some(e) => {
                        lx.advance();
                        match e {
                            '"' => text.push('"'),
                            '\\' => text.push('\\'),
                            'n' => text.push('\n'),
                            't' => text.push('\t'),
                            other => {
                                let span = lx.span_from(bs, bl, bc);
                                diags.push(
                                    Diagnostic::new(Code::BadEscape, span, format!("unknown escape sequence '\\{other}'"))
                                        .with_help("valid escapes: \\\" \\\\ \\n \\t"),
                                );
                                text.push(other);
                            }
                        }
                    }
                }
            }
            _ => {
                lx.advance();
                text.push(c);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(src: &str) -> Vec<Tok> {
        lex(src).0.into_iter().map(|t| t.tok).collect()
    }
    fn id(s: &str) -> Tok {
        Tok::Ident(s.to_string())
    }

    #[test]
    fn decl_tokens() {
        assert_eq!(
            toks("param tau_m : ms = 20 [1 .. 200] live;"),
            vec![
                id("param"), id("tau_m"), Tok::Colon, id("ms"), Tok::Eq, Tok::Num(20.0), Tok::LBracket, Tok::Num(1.0),
                Tok::DotDot, Tok::Num(200.0), Tok::RBracket, id("live"), Tok::Semi, Tok::Eof
            ]
        );
    }

    #[test]
    fn dotdot_no_space() {
        assert_eq!(toks("1..200"), vec![Tok::Num(1.0), Tok::DotDot, Tok::Num(200.0), Tok::Eof]);
    }

    #[test]
    fn numbers() {
        assert_eq!(toks("2.5e-3"), vec![Tok::Num(0.0025), Tok::Eof]);
        assert_eq!(toks("1e3ms"), vec![Tok::Num(1000.0), id("ms"), Tok::Eof]);
        assert_eq!(toks("2em"), vec![Tok::Num(2.0), id("em"), Tok::Eof]);
    }

    #[test]
    fn operators() {
        assert_eq!(
            toks("+= >= <= == != .. ? ^"),
            vec![Tok::PlusEq, Tok::Ge, Tok::Le, Tok::EqEq, Tok::NotEq, Tok::DotDot, Tok::Question, Tok::Caret, Tok::Eof]
        );
    }

    #[test]
    fn comments_and_lines() {
        let (t, d) = lex("a // x\n b /* y \n z */ c");
        assert!(d.is_empty());
        let names: Vec<_> = t.iter().filter_map(|t| if let Tok::Ident(s) = &t.tok { Some(s.as_str()) } else { None }).collect();
        assert_eq!(names, ["a", "b", "c"]);
        // Line 3 is " z */ c": space(1) z(2) space(3) *(4) /(5) space(6) c(7). The plan said col 6; recounted by hand: 7.
        let c = &t[2];
        assert_eq!((c.span.line, c.span.col), (3, 7));
    }

    #[test]
    fn string_escapes() {
        assert_eq!(toks(r#""a\"b\n""#), vec![Tok::Str("a\"b\n".into()), Tok::Eof]);
    }

    #[test]
    fn bad_escape() {
        let (t, d) = lex(r#""\q""#);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].code, Code::BadEscape);
        assert_eq!(t[0].tok, Tok::Str("q".into()));
    }

    #[test]
    fn unterminated_string() {
        let (_, d) = lex("\"abc");
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].code, Code::UnterminatedString);
        assert_eq!((d[0].span.line, d[0].span.col), (1, 1));
    }

    #[test]
    fn unexpected_char() {
        let (t, d) = lex("§ x");
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].code, Code::UnexpectedChar);
        assert_eq!((d[0].span.line, d[0].span.col), (1, 1));
        assert_eq!(t[0].tok, id("x"));
        assert_eq!((t[0].span.line, t[0].span.col), (1, 3));
    }

    #[test]
    fn unicode_cols() {
        let (t, _) = lex("\"é\" x");
        assert_eq!(t[1].tok, id("x"));
        assert_eq!(t[1].span.col, 5);
    }

    #[test]
    fn crlf() {
        let (t, _) = lex("a\r\nb");
        assert_eq!((t[1].span.line, t[1].span.col), (2, 1));
    }

    #[test]
    fn bom() {
        let (t, _) = lex("\u{FEFF}a");
        assert_eq!((t[0].span.line, t[0].span.col, t[0].span.start), (1, 1, 3));
    }

    #[test]
    fn bad_number() {
        let (_, d) = lex("1.");
        assert_eq!(d[0].code, Code::BadNumber);
        assert_eq!(d[0].help.as_deref(), Some("write 1.0"));
        let (_, d) = lex("1e400");
        assert_eq!(d[0].code, Code::NonFinite);
    }

    #[test]
    fn unterminated_comment() {
        let (_, d) = lex("/* x");
        assert_eq!(d[0].code, Code::UnterminatedComment);
    }

    #[test]
    fn eof_span() {
        let src = "a b ";
        let (t, _) = lex(src);
        let e = t.last().unwrap();
        assert_eq!(e.tok, Tok::Eof);
        assert_eq!((e.span.start, e.span.end), (src.len(), src.len()));
    }
}
