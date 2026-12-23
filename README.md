<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">cssparser-rattle</h1>

<p align="center">
  <strong>A CSS tokenizer by CSS Syntax Level 3, and serializers that can't be made to write CSS of their own, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/servo/rust-cssparser"><code>cssparser</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20cssparser%200.38.0-300%2C002%20cases-blue" alt="tested against cssparser 0.38.0: 300,002 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/servo/rust-cssparser"><img src="https://img.shields.io/badge/port%20of-cssparser-dea584?logo=rust&amp;logoColor=white" alt="port of: cssparser" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **What is proved, what is only tested, and what is missing.** The tokenizer, `Token` with all its kinds, the
> serializers `serialize_identifier`, `serialize_name`, `serialize_string` and `to_css` (the crate's `ToCss` for
> tokens), and a `Parser` over the tokens, with inner parsers for blocks and for the text before a delimiter.
>
> - **Proved**, for every text: `tokenize` gives exactly the tokens of one definition that follows CSS Syntax Level
>   3's "consume a token" step by step (numbers with sign, fraction and exponent, idents, functions, URLs and bad
>   URLs, strings with escapes and bad strings, hashes, at-keywords, comments, CDO and CDC, the matches, brackets
>   and delimiters). Each token's range starts where the one before ended, is never empty and ends at a character
>   boundary, so the ranges, comments included, cover the text without a gap. It always ends, and never panics.
>   The serializers write exactly what their definitions say, and what they write is read back as the same token:
>   every text, NUL and control characters included, written by `serialize_string` is read back as one string
>   token with that text, and written by `serialize_identifier` as one identifier, a NUL read as U+FFFD as CSS reads
>   it. So no value can end its string or identifier early and add CSS of its own. The 16 tokens of fixed text
>   (`:`, `;`, `,`, the matches, CDO, CDC, the brackets) written by `to_css` are read back as themselves, whatever
>   follows. Every function, the `Parser`'s too, always ends and never panics.
>   Blocks, over the list of tokens alone (CSS Syntax 3, 5.4.8): `parse_nested_block` gives its closure an inner
>   parser that starts at the block's content and ends at the block's own closing bracket (a stack of the open
>   brackets; a closing bracket of another kind is content), or where the outer parser ends, never past it; then the
>   outer parser goes on just past that bracket, with its own end and delimiters. `parse_until_before` gives an
>   inner parser that stops at the given delimiters as well as the outer one's, and the outer parser then goes on
>   from where it was, never past its end, at one of those delimiters or its end. `try_parse` leaves the parser as it
>   was when its closure gives `None`. This holds whatever the closure does.
> - **Only tested**, against `cssparser` 0.38.0 in 300,002 cases: that the tokens, their ranges and values, and what
>   `to_css` and the three serializers write, are the crate's; the `Parser`: `next`,
>   `next_including_whitespace`, `next_including_whitespace_and_comments`, `is_exhausted`, `expect_exhausted`,
>   `position`, `state`, `reset`, `expect_ident`, `expect_string`, `expect_function`, `expect_integer`,
>   `expect_colon`, `expect_semicolon`, `expect_comma` and the `expect_*_block`s, with how it moves past a block
>   that a token opened; which tokens the inner parsers of `parse_nested_block`, `parse_until_before` and
>   `try_parse` give, and where the outer parser goes on. That other kinds of token, written by `to_css`, are read
>   back as the same token.
> - **Missing**: `parse_until_after`, `parse_comma_separated`, `set_nested_block_limit`, source locations, the rules
>   and declarations parsers; the `f32` value of a number; colors; `stylesheet_encoding`; `nth`; `unicode-range`;
>   `CowRcStr` (values are owned `String`s).
> - **Limits**: the round trips are proved for one token at a time. What has to stand between two tokens that
>   `to_css` writes, so that they don't run together (CSS Syntax 3's table of pairs), isn't proved; an identifier is
>   proved to read back if what follows can't go on with it. A number keeps its sign and its integer value, clamped
>   to `i32` as in the crate, but no `f32`. So `to_css` gives `false` and writes nothing for a number, percentage or
>   dimension whose value isn't an integer, and writes a zero with a sign as `+0`. The `Parser`'s methods give
>   `None` or `false` where the crate's give an error. A `Parser` borrows a `ParserInput` that holds the tokens, as
>   in older versions of the crate, so that inner parsers can share them. Where the crate's `parse_nested_block`
>   panics, after a token that opened no block, this one gives `None`. Past the limit of 75 nested blocks it gives
>   `None` and stays at the block's content, as the crate does.

`tokenize` reads a whole text into a list of tokens with their byte ranges. Values are the text with its escapes
read. The serializers append to a `String`.

```rust
use cssparser::{serialize_identifier, serialize_string, to_css, tokenize, Token};

let tokens = tokenize("a > b { color: #ff0 }");
assert!(tokens.len() == 14);   // whitespace and the closing bracket are tokens too
assert!(tokens[0].1 == 0 && tokens[0].2 == 1);

let mut out = String::new();
serialize_string("x\"; } body { color: red", &mut out);
assert!(out == "\"x\\\"; } body { color: red\"");   // one string token, read back as the same value

let mut name = String::new();
serialize_identifier("1st item", &mut name);
assert!(name == "\\31 st\\ item");
```

| Claim | Basis |
|:--|:--|
| `tokenize` gives the tokens of CSS Syntax Level 3's definition, for every text | **Proved** |
| The token ranges start at 0, follow each other without a gap, are never empty, end at character boundaries and end at the text's end | **Proved** |
| `tokenize` always ends, and never panics | **Proved** |
| `serialize_identifier`, `serialize_name`, `serialize_string` and `to_css` write what their definitions say | **Proved** |
| Every text, written as a string or identifier and read back, is the same token, and the text after it is left as it was | **Proved** |
| The 16 tokens of fixed text, written and read back, are the same token | **Proved** |
| The inner parser of a block ends at the block's closing bracket, never past the outer parser's end, and the outer one goes on past that bracket | **Proved** |
| After `parse_until_before`, the outer parser is at one of the delimiters or its end; after a failed `try_parse`, where it was | **Proved** |
| The `Parser` and its inner parsers give the crate's tokens and move past blocks as it does | **Tested** |
| The tokens, ranges, values and written text are the Rust crate's, in 300,002 cases | **Tested** |
| Tokenizing takes 2 to 9 times as long as in the Rust crate | **Measured**, on one loaded machine |

## Features

- **The standard, step by step**: one definition of "consume a token" in [`cssparser/specs/Tokens.antt`](cssparser/specs/Tokens.antt), with the numbers of its sections.
- **No gap, no overlap**: every byte of the text is in exactly one token, comments and whitespace included.
- **Serializers proved against injection**: what they write can't close the string or the identifier it is in.
- **The Rust crate's names and tokens**, so a program needs few changes.
- **No `unsafe`** and no axioms.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/cssparser-rattle.git
cd cssparser-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/cases.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.txt

# The benchmark, here and with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "cssparser_rattle")
local_path_override(module_name = "cssparser_rattle", path = "../cssparser-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@cssparser_rattle//cssparser",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on the
definitions in [`cssparser/specs`](cssparser/specs). A text is the list of its bytes. This is the core:

```
token []      = None                                  -- 4.3.1: the next token of a text, and what is after it
token (c ∷ r) = Some (token_at c r)                   -- by the first byte: whitespace, a quote, #, (, +, -, …
tokens s      = lex (length s) s                      -- every token, one after another

name m s          -- 4.3.11 a name, with escapes (4.3.7) and U+FFFD for NUL
string_body q m s -- 4.3.5 a string's value, where it ends, and whether a newline made it a bad string
url_body m s      -- 4.3.6 a URL's value, or the remnants of a bad URL (4.3.14)
number_end s      -- 4.3.12 a number: sign, digits, fraction, exponent

write_string v     = 34 ∷ (each (write_byte 1) v ++ [ 34 ])   -- `"`, each byte as itself or escaped, `"`
write_identifier v = …                                       -- `--` or `-` kept, a first digit as `\3X `
```

```mermaid
flowchart LR
    src["<b>cssparser/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>cssparser/specs</b><br/>the tokens, the writers"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>cssparser/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `tokenize` | `kinds result ≡ tokens text`: the kinds and values of the tokens are those of the definition; `Chain text 0 (spans result) (length text)`: the ranges follow each other from 0 to the end, each nonempty and ending at a character boundary |
| `serialize_name` | `write_name value`: each byte as itself, U+FFFD for NUL, a control as a hex escape, other ASCII as `\` and the byte |
| `serialize_identifier` | `write_identifier value`: as a name, with `--` kept, a lone `-` as `\-`, and a first digit as a hex escape |
| `serialize_string` | `write_string value`: in double quotes, `"` and `\` escaped, controls as hex escapes |
| `to_css` | `written dest.old (shape token)`: whether the token is written and the text after it, by `css` for each kind |
| `parse_nested_block` | `AfterBlock self.old self.new`: the outer parser goes on past the block (`after_block`), with its end and delimiters; its closure gets an inner parser with `Inner self.old p.old`: from the block's content to its closing bracket (`block_close`), or the outer end |
| `enter_nested_block` | `Inner self.now inner`, or `None` if no block is pending or blocks are nested 75 deep |
| `parse_until_before` | `AfterUntil self.old stop self.new`: from where it was, not past its end, at a token of the delimiters `stop` (`StopsAt`) or its end |
| `try_parse` | `result ≡ None → self.new ≡ self.old` |
| The `Parser`'s other methods | Tested only; they never panic and always end |

`string_round_trip`, `identifier_round_trip` and `name_round_trip` in
[`cssparser/specs/Lemmas.antt`](cssparser/specs/Lemmas.antt) say that what the serializers write for every text is
read back as that text, each NUL as U+FFFD (`fix_nul`), with what follows left as it was: for a string, whatever
follows; for an identifier, if what follows doesn't go on with it. `text_bytes` gives their premise `Bytes` for
every text, and `fix_clean` says that a text without NUL is read back unchanged. `fixed_round_trip` says the same
for the 16 tokens of fixed text. `one_token` says that a text that is one token and nothing more has that one
token. [`example`](example) uses them: its function `css_string` writes a value as a CSS string, and its contract
says that the text is that one string token and nothing else, for every value.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the contracts in [`cssparser/src`](cssparser/src), and the definitions in
  [`cssparser/specs`](cssparser/specs), which follow [CSS Syntax Level 3](https://www.w3.org/TR/css-syntax-3/)
  section by section.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  is built with them. [`SOUNDNESS.md`](SOUNDNESS.md) says more.

## Design

`tokenize` calls `token_at` from each token's end until the text ends. The `Parser` holds the list of tokens and
an index into it; moving past a block keeps a stack of the open brackets, and a closing bracket of another kind is
content. A `Parser` also keeps where its part of the tokens ends and which delimiters end it; an inner parser is a
`Parser` over the same `ParserInput` with another end or other delimiters, so what the closure does to it can't move
the outer one. `token_at` looks at the first byte, as the
standard does, and calls a reader: `read_name`, `read_string`, `read_url`, `read_number`, `read_comment` or
`read_ws`. Each reader goes over the bytes once, keeps the start of the text that it copies as it is, and writes an
escape's value when the escape ends. Its contract says what it writes and where it ends, by the definition of that
part. A number keeps its sign and its integer value as the crate's `int_value` does.

The serializers go over the bytes once too, and copy the parts that need no escape as they are. `to_css` writes each
kind of token as the crate's `ToCss` does.

## API

| Item | What it does |
|:--|:--|
| `Token` | The 31 kinds of the crate's `Token`; a number is `Number(has_sign, int_value)`, a dimension adds its unit |
| `tokenize(text) -> Vec<(Token, usize, usize)>` | Every token of the text, with its start and end in bytes |
| `serialize_identifier(value, dest)` | Appends `value` as a CSS identifier |
| `serialize_name(value, dest)` | Appends `value` as a CSS name, such as a custom property's |
| `serialize_string(value, dest)` | Appends `value` as a double-quoted CSS string |
| `to_css(token, dest) -> bool` | Appends the token as CSS; `false`, with nothing written, for a number whose value isn't an integer |
| `ParserInput::new(text)`, `Parser::new(&input)` | The text's tokens, and a parser of them |
| `parse_nested_block(f)`, `enter_nested_block()` | After a token that opens a block: `f` on a parser of the block's content, then on past the block; `None` if `f` gives `None` or leaves tokens |
| `parse_until_before(delimiters, f)` | `f` on a parser that stops before the first of `delimiters` (`SEMICOLON`, `BANG`, `COMMA`, `CURLY_BRACKET_BLOCK`, joined with `\|`) outside blocks; then on to that delimiter |
| `try_parse(f)` | `f` on this parser; if it gives `None`, back to where it was |
| `next()`, `next_including_whitespace()`, `next_including_whitespace_and_comments()` | The next token, skipping whitespace and comments, comments, or nothing; `None` at the end. After a token that opens a block, the next call first moves past that block |
| `is_exhausted()`, `expect_exhausted()` | Whether only whitespace and comments are left |
| `position()`, `state()`, `reset(&state)` | Where the next token starts; where the parser stands, and going back there |
| `expect_ident()`, `expect_string()`, `expect_function()`, `expect_integer()` | The next token's value if it is of that kind, else `None` |
| `expect_colon()`, `expect_semicolon()`, `expect_comma()`, `expect_curly_bracket_block()`, `expect_parenthesis_block()`, `expect_square_bracket_block()` | Whether the next token is of that kind |

## Tests

[`tests/oracle`](tests/oracle) writes 100,000 texts with the Rust crate: pieces of every kind of token,
escapes, bad strings and URLs, numbers at the ends of `i32`, and texts made of random pieces and characters. For
each text it writes the crate's tokens, their ranges, values and `ToCss` text, and what the three serializers write
for the text as a value, and a script of random calls of the crate's `Parser` on the text with their results and
positions. The scripts nest calls of `parse_nested_block`, `parse_until_before` and `try_parse` up to three deep, with
closures that may fail, and two more scripts go 80 blocks deep. [`tests/vector_test`](tests/vector_test), a program
of this library, reads them and compares, 300,002 cases in all, and ends with exit status 0 if each one is the same.
Tokens in blocks come from the crate's `parse_nested_block`, and the closing bracket from where the parser moves past
it. Three kinds of case are counted apart and named in the output: what `to_css` writes for a zero with a sign, which
this port can't know without an `f32`; texts with `-` before `\` and a newline, which this port reads by CSS Syntax
3, section 4.3.9: there the `\` is no escape, so `-` doesn't start an identifier; and scripts on blocks nested past
the limit of 75, where this port ends each block at its own closing bracket (section 5.4.8).

## Benchmarks

`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source: tokenizing pieces of each kind,
each repeated 4,000 times, and the two serializers. On one loaded machine:

| Benchmark | This port | `cssparser` 0.38.0 |
|:--|--:|--:|
| A stylesheet | 35.4 ns/byte | 10.9 ns/byte |
| Idents and spaces | 42.1 ns/byte | 8.1 ns/byte |
| Numbers and units | 39.6 ns/byte | 12.5 ns/byte |
| Strings | 13.8 ns/byte | 3.6 ns/byte |
| Escapes | 31.2 ns/byte | 16.4 ns/byte |
| Comments | 8.2 ns/byte | 2.9 ns/byte |
| Brackets | 102.9 ns/byte | 27.1 ns/byte |
| A long name | 9.6 ns/byte | 1.1 ns/byte |
| `serialize_identifier` and `serialize_string` of one value | 1,091 ns | 567 ns |

The port reads each token with a call to a reader that has a contract, and copies values into `String`s; the crate
borrows them from the text.

The benchmark also times 4,000, 8,000 and 16,000 pieces of each kind. The time per byte stays about the same, within
the noise of the machine, so the time grows in proportion to the length of the text.

## Use it with an AI model

[`skills/cssparser-rattle/SKILL.md`](skills/cssparser-rattle/SKILL.md) tells a model how to use this library and its
lemmas. In Claude Code, add it with `/plugin marketplace add jiayaoqijia/cssparser-rattle` and then
`/plugin install cssparser-rattle@cssparser-rattle`.

## FAQ

**Why is the `Parser` only tested, and why is there no `f32`?** This port proves the tokenizer and the serializers
first, since the serializers' theorem is what keeps a value from becoming CSS. The `Parser` is tested against the
crate; the `f32` value and colors are missing, and named so above.

**Does it read the same tokens as browsers?** It follows CSS Syntax Level 3 as the crate does, and the tests compare
it with the crate, which Firefox and Servo use.

## Security

This is research code, and nobody has audited it. Report a problem as [`SECURITY.md`](SECURITY.md) says.

## License

GPL-3.0-only; see [`LICENSE`](LICENSE). The code is written from CSS Syntax Level 3, with the crate as the oracle of
the tests. [`THIRD_PARTY.md`](THIRD_PARTY.md) names what comes from elsewhere.
