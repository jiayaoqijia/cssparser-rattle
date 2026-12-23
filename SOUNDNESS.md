# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**One definition of the tokens.** [`cssparser/specs/Tokens.antt`](cssparser/specs/Tokens.antt) defines "consume a
token" of [CSS Syntax Level 3](https://www.w3.org/TR/css-syntax-3/) step by step, over the bytes of the text: by the
first byte, whitespace, strings and bad strings with their escapes, hashes, at-keywords, comments, numbers with sign,
fraction and exponent, percentages and dimensions, idents, functions, URLs and bad URLs, CDO, CDC, the match tokens,
brackets and delimiters. [`cssparser/specs/Lex.antt`](cssparser/specs/Lex.antt) defines the list of all the tokens of
a text.

**`tokenize` gives exactly those tokens**, for every text: their kinds and values are those of the definition, in
the same order. A number's integer value is clamped to `i32` as in the crate.

**The ranges cover the text.** The first range starts at 0, each one starts where the one before ended, none is
empty, each ends at a character boundary, and the last ends at the end of the text. So every byte, in whitespace and
comments too, is in exactly one token.

**The serializers write what their definitions say.** [`cssparser/specs/Write.antt`](cssparser/specs/Write.antt)
defines `write_name`, `write_identifier` and `write_string` byte by byte, after CSSOM's "serialize an identifier" and
"serialize a string", and `css` for each kind of token. `serialize_name`, `serialize_identifier`, `serialize_string`
and `to_css` append that text.

**What they write is read back as the same value.** [`cssparser/specs/Lemmas.antt`](cssparser/specs/Lemmas.antt):

- `string_round_trip`: for every text and every text after it, the first token of the written string and the text
  is the string token with that text, and what is left is that text. NUL and control characters are included: the
  value read back is the text with each NUL as U+FFFD (`fix_nul`), which is how CSS Syntax 3 reads a NUL; a text
  without NUL is read back unchanged (`fix_clean`).
- `identifier_round_trip`: the same for every nonempty text written as an identifier, if the text after it doesn't
  go on with it (it is empty, or starts with no name byte, `\`, `(` or `>`).
- `name_round_trip`: the same for a name.
- `fixed_round_trip`: each of the 16 tokens whose text is fixed (`:`, `;`, `,`, the five matches, CDO, CDC, the
  brackets), written by `to_css`, is read back as itself, whatever follows.

So a value, whatever it holds, can't end its string or identifier early and add CSS of its own. These theorems are
about one token at a time: what must stand between two tokens written one after the other, so that they don't run
together, is not proved.

**Blocks end at their own closing bracket.** [`cssparser/specs/Blocks.antt`](cssparser/specs/Blocks.antt) defines,
over the list of tokens alone, where a block ends: a stack of the open brackets, where a closing bracket ends the block
on top if it is of its kind and is content otherwise (CSS Syntax 3, 5.4.8). `parse_nested_block` gives its closure a
parser that starts at the block's content and ends at that bracket (`Inner`), or at the outer parser's end, and then
the outer parser goes on past it (`AfterBlock`), whatever the closure does. `parse_until_before` leaves the outer
parser at one of the delimiters or its end (`AfterUntil`), and `try_parse` leaves it as it was when the closure fails.

**They never panic, and always end.** `#![total]` stands at the crate's root, so this holds for every function.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. No crate here has `unsafe` code, calls foreign code, sets `proved = False`,
lists modules as `unproved` or adds an axiom.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is the definition that of CSS Syntax Level 3? | It follows the sections one by one; the tests compare its tokens with the crate's |
| Are the tokens, ranges and values those of `cssparser`? | The tests compare them, on texts of every kind of token and random texts |
| Does `to_css` write what the crate's `ToCss` writes? | The tests, for every token of those texts |
| Is what `to_css` writes for other kinds than strings and identifiers read back as the same token? | The tests, on the crate's side |
| Does the `Parser` give the crate's tokens, and move past blocks as it does? | The tests, on random calls of its methods, nested blocks included; that it ends and never panics is proved |
| Which tokens the inner parsers give, and which delimiter `parse_until_before` stops at | The tests; the proofs say only that it is one of the delimiters, or the end |
| Do two tokens written one after the other read back as those two? | Nothing; only one token at a time is covered |
| `parse_nested_block`, the `f32` value of a number, colors | Missing |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions**, in [`cssparser/specs`](cssparser/specs), and the contracts in [`cssparser/src`](cssparser/src).
  A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct.
  The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
