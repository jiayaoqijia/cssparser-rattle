// Copyright 2026 The cssparser-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `cssparser` 0.38.0.
//!
//! A case is a line `OP HEX : RESULTS`, where HEX is a text as hexadecimal bytes and `.` is the empty text.
//!
//! - `t HEX`: the tokens of the text, each as `KIND START END VALUES CSS`: the kind, its range in bytes, its values
//!   and what `to_css` writes for it (`-` for a number whose value isn't an integer, `?` for a zero with a sign,
//!   which this port writes as `+0` since it keeps no `f32` to tell `-0`). Values are hexadecimal text,
//!   except a delimiter's code point and a number's sign (0 or 1) and integer value (`-` for none), in base 10.
//!   The kinds: `I` ident, `A` at-keyword, `H` hash, `D` ID hash, `Q` string, `U` url, `L` delimiter, `N` number,
//!   `P` percentage, `M` dimension (then the unit), `W` whitespace, `C` comment, `F` function, `B` bad url, `S` bad
//!   string, and `: ; , ~ | ^ $ * O X ( [ { ) ] }` for colon, semicolon, comma, the five matches, CDO, CDC, the
//!   three openings and the three closings.
//! - `s HEX`: what `serialize_identifier`, `serialize_name` and `serialize_string` write for the text.
//! - `p HEX OPS`: calls of a `Parser` of the text, one letter each, and for each call its result and then `@` and the
//!   position after it. `n`, `w`, `c`: `next`, `next_including_whitespace`, `next_including_whitespace_and_comments`,
//!   with the token as above but at the range `0 0`, or `-` at the end. `x`: `is_exhausted`, 1 or 0. `i`, `s`, `f`:
//!   `expect_ident`, `expect_string`, `expect_function`, with the value in hex or `-`. `g`: `expect_integer`, or `-`.
//!   `o`, `e`, `m`, `k`, `r`, `q`: `expect_colon`, `expect_semicolon`, `expect_comma`, `expect_curly_bracket_block`,
//!   `expect_parenthesis_block`, `expect_square_bracket_block`, 1 or 0. `z`: `state`, kept; `b`: `reset` to the
//!   state kept last, or the first. Both give `.`.
//!   Calls on blocks hold the calls of their closure, which gives an error after a `!` (` !@POS`, the rest left out):
//!   `(…)` `parse_nested_block`, `[…]` `try_parse` and `<D…>` `parse_until_before` with the delimiters of the hexadecimal digit D
//!   (1 `;`, 2 `!`, 4 `,`, 8 `{`, added). Each shows its letter, the results of its calls, then the closing letter with
//!   1 or 0 for its result. `(` is called only after a call that showed a token that opens a block (else `-`); a
//!   failed `expect_` call shows no token. Inside `(…)`, `z` and `b` keep their own state.

use cssparser::{
    serialize_identifier, serialize_name, serialize_string, Delimiter, Delimiters, ParseError, ParseErrorKind, Parser, ToCss, Token,
};
use std::io::Write;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }
}

const PIECES: &[&str] = &[
    "a", "Z", "_x", "-", "--", "-a", "-1", "--x", "1", "12", "-3", "+4", ".5", "1.5", "1e3", "1E-2", "1e", "2e+",
    "99999999999", "-2147483648", "2147483647", "2147483648", "5%", "-0", "+0", "1px", "2em", "3e", "3E-x",
    "4\\65 ", "#", "#a", "#1", "#-", "#--", "#\\31 ", "@", "@a", "@-", "@1", "url(", "url(x)", "URL( y )",
    "url(\"q\")", "url( 'q')", "url(a b)", "url(a\"b)", "url(\\)", "url(\\\n)", "url(\u{1})", "u\\72l(x)", "f(",
    "(", ")", "[", "]", "{", "}", ":", ";", ",", "~=", "|=", "^=", "$=", "*=", "~", "|", "^", "$", "*", "<!--",
    "-->", "<", "!", "=", ">", "/", "/*", "*/", "/* c */", "'", "\"", "'s'", "\"t\"", "'a\\'b'", "\"\\\"\"",
    "'x\n", "\"\\\n\"", "\"\\\r\n\"", "\\", "\\\\", "\\41", "\\41 ", "\\000041", "\\0", "\\d800", "\\110000",
    "\\\n", "\\g", " ", "  ", "\t", "\n", "\r\n", "\r", "\u{c}", "\0", "\u{1}", "\u{7f}", "é", "→", "😀", "\u{fffd}",
    "?", "%", "&", "U+1F", "u+a-f", "!important", "\\-", "\\31", "a\\ b", ".", "+", "+.", "-.", "-.5", "+-1",
];

fn text(r: &mut Random) -> String {
    let mut s = String::new();
    let n = r.below(9) as usize;
    for _ in 0..n {
        if r.below(6) == 0 {
            let c = match r.below(4) {
                0 => char::from_u32(r.below(128) as u32).unwrap(),
                1 => char::from_u32(0x80 + r.below(0x700) as u32).unwrap(),
                2 => '\u{4e2d}',
                _ => char::from_u32(32 + r.below(95) as u32).unwrap(),
            };
            s.push(c);
        } else {
            s.push_str(PIECES[r.below(PIECES.len() as u64) as usize]);
        }
    }
    s
}

fn hex(out: &mut String, t: &str) {
    if t.is_empty() {
        out.push('.');
    }
    for b in t.bytes() {
        out.push_str(&format!("{:02x}", b));
    }
}

fn number(out: &mut String, sign: bool, int: Option<i32>) {
    out.push_str(if sign { "1 " } else { "0 " });
    match int {
        Some(v) => out.push_str(&v.to_string()),
        None => out.push('-'),
    }
}

fn token(out: &mut String, t: &Token, start: usize, end: usize) {
    let (kind, value): (&str, Option<&str>) = match t {
        Token::Ident(v) => ("I", Some(v)),
        Token::AtKeyword(v) => ("A", Some(v)),
        Token::Hash(v) => ("H", Some(v)),
        Token::IDHash(v) => ("D", Some(v)),
        Token::QuotedString(v) => ("Q", Some(v)),
        Token::UnquotedUrl(v) => ("U", Some(v)),
        Token::Delim(_) => ("L", None),
        Token::Number { .. } => ("N", None),
        Token::Percentage { .. } => ("P", None),
        Token::Dimension { .. } => ("M", None),
        Token::WhiteSpace(v) => ("W", Some(v)),
        Token::Comment(v) => ("C", Some(v)),
        Token::Colon => (":", None),
        Token::Semicolon => (";", None),
        Token::Comma => (",", None),
        Token::IncludeMatch => ("~", None),
        Token::DashMatch => ("|", None),
        Token::PrefixMatch => ("^", None),
        Token::SuffixMatch => ("$", None),
        Token::SubstringMatch => ("*", None),
        Token::CDO => ("O", None),
        Token::CDC => ("X", None),
        Token::Function(v) => ("F", Some(v)),
        Token::ParenthesisBlock => ("(", None),
        Token::SquareBracketBlock => ("[", None),
        Token::CurlyBracketBlock => ("{", None),
        Token::BadUrl(v) => ("B", Some(v)),
        Token::BadString(v) => ("S", Some(v)),
        Token::CloseParenthesis => (")", None),
        Token::CloseSquareBracket => ("]", None),
        Token::CloseCurlyBracket => ("}", None),
    };
    out.push_str(&format!(" {kind} {start} {end} "));
    let mut integer = true;
    match t {
        Token::Delim(c) => out.push_str(&(*c as u32).to_string()),
        Token::Number { has_sign, int_value, .. } | Token::Percentage { has_sign, int_value, .. } => {
            number(out, *has_sign, *int_value);
            integer = int_value.is_some();
        }
        Token::Dimension { has_sign, int_value, unit, .. } => {
            number(out, *has_sign, *int_value);
            out.push(' ');
            hex(out, unit);
            integer = int_value.is_some();
        }
        _ => match value {
            Some(v) => hex(out, v),
            None => out.push('.'),
        },
    }
    out.push(' ');
    let signed_zero = match t {
        Token::Number { has_sign, int_value, .. }
        | Token::Percentage { has_sign, int_value, .. }
        | Token::Dimension { has_sign, int_value, .. } => *has_sign && *int_value == Some(0),
        _ => false,
    };
    if !integer {
        out.push('-');
    } else if signed_zero {
        out.push('?');
    } else {
        hex(out, &t.to_css_string());
    }
}

// Every token, those in blocks too. The crate gives the closing of a block by moving past it.
fn walk(p: &mut Parser<'_>, out: &mut String) {
    loop {
        let start = p.position().byte_index();
        let t = match p.next_including_whitespace_and_comments() {
            Ok(t) => t.clone(),
            Err(_) => return,
        };
        token(out, &t, start, p.position().byte_index());
        let opens = matches!(
            t,
            Token::Function(_) | Token::ParenthesisBlock | Token::SquareBracketBlock | Token::CurlyBracketBlock
        );
        if opens {
            let mut inner_end = 0;
            let _ = p.parse_nested_block(|q| -> Result<(), cssparser::ParseError<()>> {
                walk(q, out);
                inner_end = q.position().byte_index();
                Ok(())
            });
            let after = p.position().byte_index();
            if after > inner_end {
                let close = match t {
                    Token::SquareBracketBlock => Token::CloseSquareBracket,
                    Token::CurlyBracketBlock => Token::CloseCurlyBracket,
                    _ => Token::CloseParenthesis,
                };
                token(out, &close, inner_end, after);
            }
        }
    }
}

// Calls on blocks nested past the limit of the crate, on 80 nested blocks
const DEEP: &[&str] = &["n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))", "n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(n(nxn(n)))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))n"];

const OPS: &[u8] = b"nnnnwwccxisfgoemkrqzb";

fn ok(b: bool) -> String {
    String::from(if b { "1" } else { "0" })
}

fn value(out: &mut String, v: Option<&str>) {
    match v {
        Some(v) => hex(out, v),
        None => out.push('-'),
    }
}

// Whether a token opens a block
fn opens(t: &Token) -> bool {
    matches!(t, Token::Function(_) | Token::ParenthesisBlock | Token::SquareBracketBlock | Token::CurlyBracketBlock)
}

// The delimiters of a digit of `<`
fn delimiters(d: u8) -> Delimiters {
    let mut out = Delimiter::None;
    let d = if d <= b'9' { d - b'0' } else { d - b'a' + 10 };
    if d & 1 != 0 {
        out = out | Delimiter::Semicolon;
    }
    if d & 2 != 0 {
        out = out | Delimiter::Bang;
    }
    if d & 4 != 0 {
        out = out | Delimiter::Comma;
    }
    if d & 8 != 0 {
        out = out | Delimiter::CurlyBracketBlock;
    }
    out
}

// The end of the inner calls that start at `i`: the index of their closing letter
fn inner_end(ops: &[u8], mut i: usize) -> usize {
    let mut depth = 0;
    while i < ops.len() {
        match ops[i] {
            b'(' | b'[' => depth += 1,
            b'<' => {
                depth += 1;
                i += 1;
            }
            b')' | b']' | b'>' => {
                if depth == 0 {
                    return i;
                }
                depth -= 1;
            }
            _ => {}
        }
        i += 1;
    }
    i
}

type Failure = ParseError<()>;

fn failure() -> Failure {
    ParseError { kind: ParseErrorKind::Custom(()) }
}

// The calls `ops` on `p`, and their results. `open` says whether the last call took a token that opens a block, as
// far as the results show it (a failed `expect_` call shows no token, so it counts as none). `false` if a `!` ended
// them.
fn calls(p: &mut Parser<'_>, ops: &[u8], open: &mut bool, out: &mut String) -> bool {
    let mut kept = p.state();
    let mut kept_open = *open;
    let mut i = 0;
    while i < ops.len() {
        let op = ops[i];
        let mut r = String::new();
        let mut was = false;
        match op {
            b'n' | b'w' | b'c' => {
                let got = match op {
                    b'n' => p.next(),
                    b'w' => p.next_including_whitespace(),
                    _ => p.next_including_whitespace_and_comments(),
                };
                match got {
                    Ok(t) => {
                        let t = t.clone();
                        was = opens(&t);
                        token(&mut r, &t, 0, 0);
                        r = r.trim_start().to_string();
                    }
                    Err(_) => r.push('-'),
                }
            }
            b'x' => {
                was = *open;
                r = ok(p.is_exhausted());
            }
            b'i' => value(&mut r, p.expect_ident().ok().map(|v| v.to_string()).as_deref()),
            b's' => value(&mut r, p.expect_string().ok().map(|v| v.to_string()).as_deref()),
            b'f' => {
                let got = p.expect_function().ok().map(|v| v.to_string());
                was = got.is_some();
                value(&mut r, got.as_deref());
            }
            b'g' => match p.expect_integer() {
                Ok(v) => r.push_str(&v.to_string()),
                Err(_) => r.push('-'),
            },
            b'o' => r = ok(p.expect_colon().is_ok()),
            b'e' => r = ok(p.expect_semicolon().is_ok()),
            b'm' => r = ok(p.expect_comma().is_ok()),
            b'k' | b'r' | b'q' => {
                let got = match op {
                    b'k' => p.expect_curly_bracket_block().is_ok(),
                    b'r' => p.expect_parenthesis_block().is_ok(),
                    _ => p.expect_square_bracket_block().is_ok(),
                };
                was = got;
                r = ok(got);
            }
            b'z' => {
                was = *open;
                kept = p.state();
                kept_open = *open;
                r.push('.');
            }
            b'b' => {
                p.reset(&kept);
                was = kept_open;
                r.push('.');
            }
            b'!' => {
                out.push_str(&format!(" !@{}", p.position().byte_index()));
                return false;
            }
            b'(' | b'[' | b'<' => {
                let from = if op == b'<' { i + 2 } else { i + 1 };
                let end = inner_end(ops, from);
                let inner = &ops[from..end.min(ops.len())];
                out.push_str(&format!(" {}", std::str::from_utf8(&ops[i..from]).unwrap()));
                if op == b'(' {
                    if *open {
                        let got: Result<(), Failure> = p.parse_nested_block(|q| {
                            let mut inner_open = false;
                            if calls(q, inner, &mut inner_open, out) { Ok(()) } else { Err(failure()) }
                        });
                        r = ok(got.is_ok());
                    } else {
                        r.push('-');
                    }
                } else if op == b'[' {
                    let mut inner_open = *open;
                    let got: Result<(), Failure> = p.try_parse(|q| {
                        if calls(q, inner, &mut inner_open, out) { Ok(()) } else { Err(failure()) }
                    });
                    if got.is_ok() {
                        was = inner_open;
                    } else {
                        was = *open;
                    }
                    r = ok(got.is_ok());
                } else {
                    let mut inner_open = *open;
                    let got: Result<(), Failure> = p.parse_until_before(delimiters(ops[i + 1]), |q| {
                        if calls(q, inner, &mut inner_open, out) { Ok(()) } else { Err(failure()) }
                    });
                    r = ok(got.is_ok());
                }
                r.insert(0, match op {
                    b'(' => ')',
                    b'[' => ']',
                    _ => '>',
                });
                i = end;
            }
            _ => r.push('.'),
        }
        *open = was;
        out.push_str(&format!(" {r}@{}", p.position().byte_index()));
        i += 1;
    }
    true
}

// The calls `ops` on a parser of `t`, and their results
fn script(t: &str, ops: &[u8]) -> String {
    let mut p = Parser::new(t);
    let mut out = String::new();
    let mut open = false;
    calls(&mut p, ops, &mut open, &mut out);
    out
}

// Random calls, with inner calls up to `depth` deep
fn random_calls(r: &mut Random, ops: &mut Vec<u8>, n: usize, depth: u32) {
    for _ in 0..n {
        let k = r.below(OPS.len() as u64 + 6) as usize;
        if k < OPS.len() {
            ops.push(OPS[k]);
        } else if depth == 0 || k == OPS.len() + 5 {
            ops.push(if depth < 3 { b'!' } else { b'n' });
        } else {
            let open = [b'(', b'(', b'[', b'<', b'<'][k - OPS.len()];
            ops.push(open);
            if open == b'<' {
                ops.push(b"123456789abcdef"[r.below(15) as usize]);
            }
            let m = r.below(6) as usize;
            random_calls(r, ops, m, depth - 1);
            ops.push(match open {
                b'(' => b')',
                b'[' => b']',
                _ => b'>',
            });
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).map(String::as_str).unwrap_or("tests/vectors/cases.txt");
    let count: usize = args.get(2).map(|s| s.parse().unwrap()).unwrap_or(100_000);
    if let Some(dir) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    let mut file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut r = Random { state: 20_261_223 };
    for i in 0..count {
        let t = if i < PIECES.len() { PIECES[i].to_string() } else { text(&mut r) };
        let mut line = String::from("t ");
        hex(&mut line, &t);
        let mut tokens = String::new();
        let mut p = Parser::new(&t);
        walk(&mut p, &mut tokens);
        writeln!(file, "{line} : {}", tokens.trim_start()).unwrap();

        let mut line = String::from("s ");
        hex(&mut line, &t);
        line.push_str(" : ");
        let mut w = String::new();
        serialize_identifier(&t, &mut w).unwrap();
        hex(&mut line, &w);
        line.push(' ');
        let mut w = String::new();
        serialize_name(&t, &mut w).unwrap();
        hex(&mut line, &w);
        line.push(' ');
        let mut w = String::new();
        serialize_string(&t, &mut w).unwrap();
        hex(&mut line, &w);
        writeln!(file, "{line}").unwrap();

        let n = 1 + r.below(12) as usize;
        let mut ops = Vec::new();
        random_calls(&mut r, &mut ops, n, 3);
        let mut line = String::from("p ");
        hex(&mut line, &t);
        line.push(' ');
        line.push_str(std::str::from_utf8(&ops).unwrap());
        writeln!(file, "{line} :{}", script(&t, &ops)).unwrap();
    }
    let deep = format!("{}x{}", "(".repeat(80), ")".repeat(80));
    for ops in DEEP {
        let mut line = String::from("p ");
        hex(&mut line, &deep);
        line.push(' ');
        line.push_str(ops);
        writeln!(file, "{line} :{}", script(&deep, ops.as_bytes())).unwrap();
    }
    file.flush().unwrap();
    eprintln!("wrote {} cases to {path}", 3 * count + DEEP.len());
}
