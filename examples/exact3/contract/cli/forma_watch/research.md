# Forma watch experiment under LLP 0042

**Type:** Research
**Status:** Draft
**Systems:** Language, Interop, Compiler
**Author:** Codex
**Date:** 2026-12-15

## Baseline rule

Before measuring, use 13 rotated Rust/K/Rust triples of 10,000 passes over
the nine row-name inputs. Compare the median paired elapsed nanoseconds
and range of ratios with the repeat Rust control. Include validation,
the generated native call and the same visible byte spans. Rust adapts
its original Vec of references to those spans. Both use a 128-word
destination. This measures the exported operation. It cannot decide
adoption, which also needs matched ownership, a direct shipping comparison,
integrated workloads and uncertainty under controlled load.

## Row references

[observed] The nine fixed cases plus malformed and short output checks
pass all arms. See evidence.json. The scanner holds offsets into the
loan, allocates no heap and requests 512 bytes of backing in the harness.
Rust additionally allocates its reference vector and the conversion
vector. Snapshot 007 supplies UTF-8 validation. A lexical guard before
reading the previous byte avoids a second cursor. The Rust implementation
includes a trailing hyphen despite the comment about the lexer.
