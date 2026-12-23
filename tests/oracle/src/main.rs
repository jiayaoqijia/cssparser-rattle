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

use cssparser::{serialize_identifier, serialize_name, serialize_string, Parser, ToCss, Token};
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

// The calls `ops` on a parser of `t`, and their results
fn script(t: &str, ops: &[u8]) -> String {
    let mut p = Parser::new(t);
    let mut kept = p.state();
    let mut out = String::new();
    for &op in ops {
        let mut r = String::new();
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
                        token(&mut r, &t, 0, 0);
                        r = r.trim_start().to_string();
                    }
                    Err(_) => r.push('-'),
                }
            }
            b'x' => r = ok(p.is_exhausted()),
            b'i' => value(&mut r, p.expect_ident().ok().map(|v| v.to_string()).as_deref()),
            b's' => value(&mut r, p.expect_string().ok().map(|v| v.to_string()).as_deref()),
            b'f' => value(&mut r, p.expect_function().ok().map(|v| v.to_string()).as_deref()),
            b'g' => match p.expect_integer() {
                Ok(v) => r.push_str(&v.to_string()),
                Err(_) => r.push('-'),
            },
            b'o' => r = ok(p.expect_colon().is_ok()),
            b'e' => r = ok(p.expect_semicolon().is_ok()),
            b'm' => r = ok(p.expect_comma().is_ok()),
            b'k' => r = ok(p.expect_curly_bracket_block().is_ok()),
            b'r' => r = ok(p.expect_parenthesis_block().is_ok()),
            b'q' => r = ok(p.expect_square_bracket_block().is_ok()),
            b'z' => {
                kept = p.state();
                r.push('.');
            }
            _ => {
                p.reset(&kept);
                r.push('.');
            }
        }
        out.push_str(&format!(" {r}@{}", p.position().byte_index()));
    }
    out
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
        for _ in 0..n {
            ops.push(OPS[r.below(OPS.len() as u64) as usize]);
        }
        let mut line = String::from("p ");
        hex(&mut line, &t);
        line.push(' ');
        line.push_str(std::str::from_utf8(&ops).unwrap());
        writeln!(file, "{line} :{}", script(&t, &ops)).unwrap();
    }
    file.flush().unwrap();
    eprintln!("wrote {} cases to {path}", 3 * count);
}
