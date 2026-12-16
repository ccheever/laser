# Contract native binding experiment

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Compiler, Interop
**Author:** Codex
**Date:** 2026-12-15

## Scope and constraints

[observed] LLP 0000#systems-vocabulary and LLP 0011.000 are in foundation.
LLP 0041#parallel-handoff and LLP 0041.004#one-decision-before-verification
are current. Keep portable row IDs u32, byte totals u64, and compare
published contents independently of proof counts. LLP 0037 describes
prefix ownership. The implementation uses directory.lsrk's explicit
absence and layout_graph.lsrk's unpublished work discipline. No source
is copied from either example. The lead owns shared layouts.

## Measurement rule

[inferred] Inspect the median and quartiles of paired elapsed ratios
after three warmups, rotating Rust duplicate, Rust and K. Require a
repeatable win outside noise on all primary paths before adoption.
A section lookup alone cannot decide that. No reviewer hand-off.
The lane excludes outside review. Astra 6.3, Fable and Neon seats are open.

## Platform lookup

[observed] The compiler accepted three of nine sites and retained six
checks. The [raw samples](oracle/platform.ns) measure 220,000 lookups per
column on the same strings. Median paired K/Rust was 11.73 (middle half
11.53–12.23) against Rust repeat/Rust 1.0004 (0.953–1.031). Rustc -O
uses the shipping platform constant in a direct equivalent search. K -O3
crosses the generated ABI and scans the comma-separated diagnostic list.
Both borrow the input, allocate no heap and return a four-byte scalar.
K holds 46 static bytes. Rust's seven string slices occupy 112 bytes on
this host before the name bytes. No process memory inference follows.

[inferred] Try length dispatch and direct literal comparisons in a later
integrated pass. This is an algorithm and boundary comparison, with no
evidence of a language change being needed. The mask state is one u32
owned by the enclosing row. Duplicate and unknown results are disjoint
from all seven-bit masks. Keep the Rust implementation.
