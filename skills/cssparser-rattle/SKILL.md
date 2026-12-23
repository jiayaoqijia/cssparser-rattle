---
name: cssparser-rattle
description: "Use cssparser-rattle, a proved CSS tokenizer, a parser over its tokens and CSS serializers for Rattle after the Rust crate `cssparser`. Use when Rattle code (.rt files) needs to split CSS into tokens with their byte ranges, to write a value as a CSS string or identifier without letting it inject CSS, or to write a token back as CSS, when porting Rust code that uses `cssparser`'s tokens or serializers, or when a proof has to say which tokens a text has or that written CSS reads back as the same value."
license: GPL-3.0-only
---

# cssparser-rattle

A tokenizer that follows CSS Syntax Level 3's "consume a token", and the serializers `serialize_identifier`,
`serialize_name`, `serialize_string` and `to_css`. The tokens of every text are proved to be those of one
definition, their ranges to cover the text without a gap, and what the serializers write to be read back as the same
value. Where the inner parsers of `parse_nested_block` and `parse_until_before` start and end, and where the outer
parser goes on, is proved over the list of tokens; the tokens the `Parser` gives are tested against the crate. There
is no `f32` value of a number and no color.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `cssparser-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/cssparser-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "cssparser_rattle")
   local_path_override(module_name = "cssparser_rattle", path = "../cssparser-rattle")
   ```

3. Add `"@cssparser_rattle//cssparser"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use cssparser::{serialize_identifier, serialize_string, to_css, tokenize, Token};

let tokens = tokenize("a > b { color: #ff0 }");    // Vec<(Token, usize, usize)>: each token, its start and end
for (token, start, end) in tokens.iter() {
    match token {
        Token::Ident(name) => { /* name: String, escapes read */ }
        Token::Number(has_sign, Some(v)) => { /* v: i32, clamped as the crate's int_value */ }
        Token::CurlyBracketBlock => { /* the closing bracket is its own token, CloseCurlyBracket */ }
        _ => {}
    }
}
let mut out = String::new();
serialize_string(value, &mut out);                  // "…", with " and \ escaped
serialize_identifier(value, &mut out);              // an identifier, a first digit as \3X
let written = to_css(&token, &mut out);             // false, with nothing written, for a number without an integer value
```

- **`tokenize` gives every token**, whitespace, comments and closing brackets included, as a flat list. Tokens in a
  block follow its opening token; nothing groups them.
- **Values are owned `String`s**, not `CowRcStr`.
- **A number is `Number(has_sign, int_value)`**, `Percentage` the same, and `Dimension(has_sign, int_value, unit)`.
  There is no `f32`, so a zero with a sign is written `+0`.
- **The serializers return nothing**: they can't fail.
- **`let input = ParserInput::new(text); let mut p = Parser::new(&input);`** gives the tokens one by one:
  `next()` (no whitespace or comments), `next_including_whitespace()`, `next_including_whitespace_and_comments()`,
  each `None` at the end, and after a token that opens a block the next call moves past the block. `expect_ident()`
  and the other `expect_*` give `Option` or `bool`.
- **Blocks**: after a token that opens one, `p.parse_nested_block(|q| ...)` runs the closure on a parser of the
  block's content, which must leave only whitespace and comments, and then goes on past the block.
  `p.parse_until_before(SEMICOLON | COMMA, |q| ...)` stops the inner parser before those delimiters outside blocks.
  `p.try_parse(|q| ...)` goes back if the closure gives `None`. Closures give `Option<R>`, and `None` stands for the
  crate's error. A closure's `requires` may assume `specs.Inner` or `specs.Until` of the parser it gets.

## Prove with it

`Rattle.cssparser.specs` has the definitions. A text is the list of its bytes.

| Word | Meaning |
|:--|:--|
| `token s` | The next token of `s` and the text after it, or `None` at the end |
| `tokens s` | All the tokens of `s`, one after another, as `Tok` values |
| `quoted v`, `ident v` | The string token and the ident token with the value `v` |
| `write_string v`, `write_identifier v`, `write_name v` | What the serializers write for `v` |
| `Bytes v` | every element of `v` is below 256: true of every text, by `text_bytes` from `IsUtf8` |
| `fix_nul v` | `v` with each NUL as U+FFFD, as CSS reads it; `v` itself if it has no NUL (`fix_clean`) |
| `Fixed k` | `k` is one of the 16 tokens of fixed text |
| `Stop s` | `s` doesn't go on with an identifier: it is empty or starts with no name byte, `\`, `(` or `>` |

| After | The fact is |
|:--|:--|
| `tokenize(text)` | `.ensures.kinds : kinds result ≡ tokens text.now`, `.ensures.spans : Chain text.now 0 (spans result) (length text.now)` |
| `serialize_string(v, dest)` | `.ensures.value : dest.new ≡ dest.old ++ write_string v.now` |
| `serialize_identifier(v, dest)` | `.ensures.value : dest.new ≡ dest.old ++ write_identifier v.now` |
| `to_css(t, dest)` | `(result, dest.new) ≡ written dest.old (shape t.now)` |

`string_round_trip v s`, `identifier_round_trip v s` and `name_round_trip v s`, in `Rattle.cssparser.specs.Lemmas`,
say that what the serializers write for every text `v` is read back as `fix_nul v`, and that `s` after it is left as
it was. `fixed_round_trip k` says the same for a token of fixed text. They cover one token at a time, not what must
stand between two.
`one_token s k` says that a text whose one token is `k`, with nothing after it, has the tokens `[ k ]`. Copy the proof
of [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt): `css_string` puts `serialize_string`,
`string_round_trip` and `one_token` together, to prove `tokens result ≡ [ quoted (fix_nul value) ]`, with `text_bytes` of `as_bytes`'s `is_utf8`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
