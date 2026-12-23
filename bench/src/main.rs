// Copyright 2026 The cssparser-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

mod traits {
    use cssparser::{serialize_identifier, serialize_string, tokenize};

    pub fn count(text: &str) -> usize {
        tokenize(text).len()
    }

    pub fn identifier(v: &str) -> String {
        let mut s = String::new();
        serialize_identifier(v, &mut s);
        s
    }

    pub fn string(v: &str) -> String {
        let mut s = String::new();
        serialize_string(v, &mut s);
        s
    }
}

fn main() {
    times::all();
}
