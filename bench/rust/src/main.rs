// Copyright 2026 The cssparser-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

mod traits {
    use cssparser::{serialize_identifier, serialize_string, ParseError, Parser, Token};

    // Every token, those in blocks too, as the port's `tokenize` gives them
    fn walk(p: &mut Parser<'_>, n: &mut usize) {
        while let Ok(t) = p.next_including_whitespace_and_comments() {
            *n += 1;
            let opens = matches!(
                t,
                Token::Function(_) | Token::ParenthesisBlock | Token::SquareBracketBlock | Token::CurlyBracketBlock
            );
            if opens {
                let _ = p.parse_nested_block(|q| -> Result<(), ParseError<()>> {
                    walk(q, n);
                    Ok(())
                });
                *n += 1;
            }
        }
    }

    pub fn count(text: &str) -> usize {
        let mut n = 0;
        walk(&mut Parser::new(text), &mut n);
        n
    }

    pub fn identifier(v: &str) -> String {
        let mut s = String::new();
        serialize_identifier(v, &mut s).unwrap();
        s
    }

    pub fn string(v: &str) -> String {
        let mut s = String::new();
        serialize_string(v, &mut s).unwrap();
        s
    }
}

fn main() {
    times::all();
}
