// Copyright 2026 The cssparser-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `cssparser`, with which it compares: see README.md.

use crate::traits::{count, identifier, string};
use std::hint::black_box;
use std::time::Instant;

fn repeated(piece: &str, n: usize) -> String {
    let mut s = String::new();
    let mut i = 0;
    while i < n {
        s.push_str(piece);
        i += 1;
    }
    s
}

// Tokens of `text`, `rounds` times: nanoseconds per byte, in hundredths
fn per_byte(text: &str, rounds: u64) -> u64 {
    let start = Instant::now();
    let mut sum: u64 = 0;
    let mut r = 0;
    while r < rounds {
        sum += count(black_box(text)) as u64;
        r += 1;
    }
    black_box(sum);
    start.elapsed().as_nanos() as u64 * 100 / (rounds * text.len() as u64)
}

fn show(name: &str, hundredths: u64) {
    println!("{:<44} {:>6}.{:02} ns/byte", name, hundredths / 100, hundredths % 100);
}

pub(crate) fn all() {
    let pieces = [
        ("a stylesheet", "a.b > c:hover { color: #ff0; margin: 0 1.5em -2px; background: url(x.png) }\n"),
        ("idents and spaces", "foo bar-baz _q "),
        ("numbers and units", "12 -3.5e2 40% 7px +.5em "),
        ("strings", "\"a quoted string\" 'and another' "),
        ("escapes", "\\66\\6f o \\\" \\31 23 "),
        ("comments", "/* a comment */ "),
        ("brackets", "(a[b{c}d]e) "),
        ("long name", "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnop "),
    ];
    for (name, piece) in pieces.iter() {
        let text = repeated(piece, 4000);
        show(name, per_byte(&text, 20));
    }
    // The same pieces, 4,000, 8,000 and 16,000 times: the time per byte stays the same if the time grows with the
    // length.
    for (name, piece) in pieces.iter() {
        let a = per_byte(&repeated(piece, 4000), 8);
        let b = per_byte(&repeated(piece, 8000), 4);
        let c = per_byte(&repeated(piece, 16000), 2);
        println!("{:<44} growth {}.{:02} {}.{:02} {}.{:02} ns/byte", name, a / 100, a % 100, b / 100, b % 100, c / 100, c % 100);
    }
    let value = "1st \"quoted\" value with \\ and \u{1} and é";
    let n: u64 = 200_000;
    let start = Instant::now();
    let mut sum: u64 = 0;
    let mut r = 0;
    while r < n {
        sum += identifier(black_box(value)).len() as u64 + string(black_box(value)).len() as u64;
        r += 1;
    }
    black_box(sum);
    let ns = start.elapsed().as_nanos() as u64 * 100 / n;
    println!("{:<44} {:>6}.{:02} ns", "serialize_identifier and serialize_string", ns / 100, ns % 100);
}
