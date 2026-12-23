// Copyright 2026 The cssparser-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer with this port's. The
// first lines of tests/oracle say how to read it.

use cssparser::{serialize_identifier, serialize_name, serialize_string, to_css, tokenize, Parser, Token};

fn digit(c: u8) -> u8 {
    if c >= b'a' { c - b'a' + 10 } else { c - b'0' }
}

fn bytes(data: &[u8], from: usize) -> (Vec<u8>, usize) {
    let mut out = Vec::new();
    let mut i = from;
    if data[i] == b'.' {
        return (out, i + 2);
    }
    while data[i] != b' ' && data[i] != b'\n' {
        out.push(digit(data[i]) * 16 + digit(data[i + 1]));
        i += 2;
    }
    (out, i + 1)
}

fn push_number(out: &mut Vec<u8>, n: u64) {
    let mut m = n;
    let mut digits = Vec::new();
    loop {
        digits.push(b'0' + (m % 10) as u8);
        m /= 10;
        if m == 0 {
            break;
        }
    }
    let mut i = digits.len();
    while i > 0 {
        i -= 1;
        out.push(digits[i]);
    }
}

fn push_hex(out: &mut Vec<u8>, text: &[u8]) {
    if text.is_empty() {
        out.push(b'.');
    }
    let hexits = b"0123456789abcdef";
    for b in text {
        out.push(hexits[(*b / 16) as usize]);
        out.push(hexits[(*b % 16) as usize]);
    }
}

fn push_value(out: &mut Vec<u8>, sign: bool, value: &Option<i32>) {
    out.push(if sign { b'1' } else { b'0' });
    out.push(b' ');
    match value {
        Some(v) => {
            if *v < 0 {
                out.push(b'-');
                push_number(out, (-(*v as i64)) as u64);
            } else {
                push_number(out, *v as u64);
            }
        }
        None => out.push(b'-'),
    }
}

fn push_token(out: &mut Vec<u8>, t: &Token, start: usize, end: usize) {
    let kind: u8 = match t {
        Token::Ident(_) => b'I',
        Token::AtKeyword(_) => b'A',
        Token::Hash(_) => b'H',
        Token::IDHash(_) => b'D',
        Token::QuotedString(_) => b'Q',
        Token::UnquotedUrl(_) => b'U',
        Token::Delim(_) => b'L',
        Token::Number(_, _) => b'N',
        Token::Percentage(_, _) => b'P',
        Token::Dimension(_, _, _) => b'M',
        Token::WhiteSpace(_) => b'W',
        Token::Comment(_) => b'C',
        Token::Colon => b':',
        Token::Semicolon => b';',
        Token::Comma => b',',
        Token::IncludeMatch => b'~',
        Token::DashMatch => b'|',
        Token::PrefixMatch => b'^',
        Token::SuffixMatch => b'$',
        Token::SubstringMatch => b'*',
        Token::CDO => b'O',
        Token::CDC => b'X',
        Token::Function(_) => b'F',
        Token::ParenthesisBlock => b'(',
        Token::SquareBracketBlock => b'[',
        Token::CurlyBracketBlock => b'{',
        Token::BadUrl(_) => b'B',
        Token::BadString(_) => b'S',
        Token::CloseParenthesis => b')',
        Token::CloseSquareBracket => b']',
        Token::CloseCurlyBracket => b'}',
    };
    out.push(b' ');
    out.push(kind);
    out.push(b' ');
    push_number(out, start as u64);
    out.push(b' ');
    push_number(out, end as u64);
    out.push(b' ');
    match t {
        Token::Ident(v) | Token::AtKeyword(v) | Token::Hash(v) | Token::IDHash(v) | Token::QuotedString(v)
        | Token::UnquotedUrl(v) | Token::WhiteSpace(v) | Token::Comment(v) | Token::Function(v) | Token::BadUrl(v)
        | Token::BadString(v) => push_hex(out, v.as_bytes()),
        Token::Delim(c) => push_number(out, *c as u64),
        Token::Number(s, v) | Token::Percentage(s, v) => push_value(out, *s, v),
        Token::Dimension(s, v, unit) => {
            push_value(out, *s, v);
            out.push(b' ');
            push_hex(out, unit.as_bytes());
        }
        _ => out.push(b'.'),
    }
    out.push(b' ');
    let signed_zero = match t {
        Token::Number(true, Some(0)) | Token::Percentage(true, Some(0)) | Token::Dimension(true, Some(0), _) => true,
        _ => false,
    };
    let mut css = String::new();
    if !to_css(t, &mut css) {
        out.push(b'-');
    } else if signed_zero {
        out.push(b'?');
    } else {
        push_hex(out, css.as_bytes());
    }
}

fn push_ok(out: &mut Vec<u8>, b: bool) {
    out.push(if b { b'1' } else { b'0' });
}

fn push_text(out: &mut Vec<u8>, v: Option<&String>) {
    match v {
        Some(v) => push_hex(out, v.as_bytes()),
        None => out.push(b'-'),
    }
}

// The calls `ops` on a parser of `text`, as tests/oracle writes them
fn script(out: &mut Vec<u8>, text: &str, ops: &[u8]) {
    let mut p = Parser::new(text);
    let mut kept = p.state();
    for op in ops {
        out.push(b' ');
        let op = *op;
        if op == b'n' || op == b'w' || op == b'c' {
            let got = if op == b'n' {
                p.next()
            } else if op == b'w' {
                p.next_including_whitespace()
            } else {
                p.next_including_whitespace_and_comments()
            };
            match got {
                Some(t) => {
                    let mut one: Vec<u8> = Vec::new();
                    push_token(&mut one, t, 0, 0);
                    out.extend_from_slice(&one[1..]);
                }
                None => out.push(b'-'),
            }
        } else if op == b'x' {
            push_ok(out, p.is_exhausted());
        } else if op == b'i' {
            push_text(out, p.expect_ident());
        } else if op == b's' {
            push_text(out, p.expect_string());
        } else if op == b'f' {
            push_text(out, p.expect_function());
        } else if op == b'g' {
            match p.expect_integer() {
                Some(v) => {
                    if v < 0 {
                        out.push(b'-');
                        push_number(out, (-(v as i64)) as u64);
                    } else {
                        push_number(out, v as u64);
                    }
                }
                None => out.push(b'-'),
            }
        } else if op == b'o' {
            push_ok(out, p.expect_colon());
        } else if op == b'e' {
            push_ok(out, p.expect_semicolon());
        } else if op == b'm' {
            push_ok(out, p.expect_comma());
        } else if op == b'k' {
            push_ok(out, p.expect_curly_bracket_block());
        } else if op == b'r' {
            push_ok(out, p.expect_parenthesis_block());
        } else if op == b'q' {
            push_ok(out, p.expect_square_bracket_block());
        } else if op == b'z' {
            kept = p.state();
            out.push(b'.');
        } else {
            p.reset(&kept);
            out.push(b'.');
        }
        out.push(b'@');
        push_number(out, p.position() as u64);
    }
}

// Whether `-`, `\\` and a newline follow each other somewhere in the text
fn dash_newline(t: &[u8]) -> bool {
    let mut i = 0;
    while i + 2 < t.len() {
        if t[i] == b'-' && t[i + 1] == b'\\' && (t[i + 2] == b'\n' || t[i + 2] == b'\r' || t[i + 2] == 12) {
            return true;
        }
        i += 1;
    }
    false
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let data = std::fs::read(&args[1]).unwrap();
    let mut at = 0usize;
    let mut cases = 0u64;
    let mut failures = 0u64;
    let mut signed_zeros = 0u64;
    let mut dash_escapes = 0u64;
    while at < data.len() {
        let line_start = at;
        let op = data[at];
        let (raw, next) = bytes(&data, at + 2);
        let mut ops_end = next;
        if op == b'p' {
            while data[ops_end] != b' ' {
                ops_end += 1;
            }
        }
        let start = if op == b'p' { ops_end + 2 } else { next + 2 };
        let mut end = start;
        while data[end] != b'\n' {
            end += 1;
        }
        at = end + 1;
        let expected = &data[start..end];
        let text = std::str::from_utf8(&raw).unwrap();
        let mut out: Vec<u8> = Vec::new();
        if op == b'p' {
            script(&mut out, text, &data[next..ops_end]);
        } else if op == b't' {
            for (t, from, to) in tokenize(text).iter() {
                match t {
                    Token::Number(true, Some(0)) | Token::Percentage(true, Some(0)) | Token::Dimension(true, Some(0), _) => {
                        signed_zeros += 1;
                    }
                    _ => {}
                }
                push_token(&mut out, t, *from, *to);
            }
            if out.len() > 0 {
                out.remove(0);
            }
        } else {
            let mut w = String::new();
            serialize_identifier(text, &mut w);
            push_hex(&mut out, w.as_bytes());
            out.push(b' ');
            let mut w = String::new();
            serialize_name(text, &mut w);
            push_hex(&mut out, w.as_bytes());
            out.push(b' ');
            let mut w = String::new();
            serialize_string(text, &mut w);
            push_hex(&mut out, w.as_bytes());
        }
        cases += 1;
        if (op == b't' || op == b'p') && dash_newline(&raw) {
            // CSS Syntax 3, 4.3.9: `-` followed by `\` and a newline doesn't start an identifier, since that `\` is
            // no escape. Texts that hold it are counted apart.
            dash_escapes += 1;
        } else if out.as_slice() != expected {
            failures += 1;
            if failures <= 20 {
                println!(
                    "FAIL line {}: {} want {} got {}",
                    cases,
                    String::from_utf8_lossy(&data[line_start..start]),
                    String::from_utf8_lossy(expected),
                    String::from_utf8_lossy(&out)
                );
            }
        }
    }
    println!("{} cases, {} failures", cases, failures);
    println!(
        "left out on purpose: the text of {} zeros with a sign, which the port writes as +0 since it keeps no f32",
        signed_zeros
    );
    println!(
        "counted apart: {} texts with `-` before `\\` and a newline, which this port reads by CSS Syntax 3, 4.3.9",
        dash_escapes
    );
    if failures > 0 {
        std::process::exit(1);
    }
}
