# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## CSS Syntax Module Level 3

The tokenizer and its definition in `cssparser/specs` follow [CSS Syntax Module Level
3](https://www.w3.org/TR/css-syntax-3/) of the W3C, section by section, and the serializers follow "serialize an
identifier" and "serialize a string" of [CSSOM](https://www.w3.org/TR/cssom-1/#common-serializing-idioms). No text of
them is copied.

## The Rust crate `cssparser`

Copyright the Servo Project Developers, under the [Mozilla Public License 2.0](licenses/cssparser/LICENSE).

No file here is derived from a file of the crate, so no file here is under the MPL 2.0. The code, the
specifications and the proofs are written anew from the standard. From the crate come only the names of the public
items (`Token` and its 31 kinds, `serialize_identifier`, `serialize_name`, `serialize_string`, `to_css` for `ToCss`)
and the behaviour that the tests compare with: where a number's integer value is clamped, and what `ToCss` writes for
each kind of token. No file of the crate is marked "Incompatible With Secondary Licenses".

`tests/oracle` and `bench/rust` depend on the crate, version 0.38.0, and `cargo` downloads it. No copy of it is in
this repository.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
