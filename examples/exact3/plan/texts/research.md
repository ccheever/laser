# Plan texts research under LLP 0042

**Type:** Research  
**Status:** Draft  
**Systems:** Exact3, Language, Interop  
**Author:** Codex  
**Date:** 2026-12-15

## Hour cycle

[observed] Eight differential inputs and one killed mutation exercised the
extension scanner. The first run approved 13 of 25 sites. Rust and K
both borrow input and return scalars or static words with zero heap
bytes per lookup. See bench.csv for 15 alternating pairs of 250,000
lookups and a second Rust timing. The first run's medians were about
1.53 ms Rust and 1.19 ms K. Rust split and normalized the result to a
code. K returned that code directly. The difference includes the ABI
and this representation choice. No claim of integrated parity.

[inferred] Keep explicit bounds and byte scanning. No language change
is needed for this slice. The lane brief excludes other reviewers.
The Astra, Fable and Neon seats remain open.

## Strings

[observed] The 290-vector run found a dynamic needle lowering defect
even where the native, sanitized and Pilot answers agreed. See BLOCKERS.md.
An explicit bounded comparison fixed the disagreement. Nine mutations
failed tests. A borrowed PlanText stores two u32s and a flag. A fill
keeps one descriptor per resolved piece before allocating output.
Rust holds two machine words per piece. Callback replay repeats scans and
the Rust adapter copies input. Hour lookup timings cannot establish
interpolation or whole-plan performance. Retain shipping Rust.

[inferred] Prefer the library comparison while eq_at is investigated.
Binding a scalar loop limit and splitting expression parsing made the
proof obligations tractable without changing the message grammar.
