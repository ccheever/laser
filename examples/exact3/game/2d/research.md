# Draw order and sprite records

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

## Decision rule

Use 524,288 mixed Y and key calls per optimized sample, 4,096 seeded
rows, 3 warmups and 21 rotating triples. Compare the shipping algorithm
at a non-inlined boundary, K through its checked ABI and a second Rust
control. Check every digest. Require a paired median slowdown interval
entirely below zero, comparable memory and an integrated win before
adoption. Keep the shipping implementation on uncertainty. No reviews
were convened under the lane restriction. Astra, Fable and Neon remain open.

## Sort

[observed] The first 16 replay tests passed natively, with forced checks,
in Pilot and on Wasm. Twelve mutants failed. The oracle includes the
pinned private sort module in a scratch crate with unchanged bodies.
It extracts both orders from tests/fixes.rs and scans test literals.
It does not trace a whole simulation. The Y branch uses integer bits to
preserve both subnormals and the zero tie. No persistent state, no heap
per call. Both arms share 4,096 16-byte input rows and a u64 accumulator.
Stack and process high-water marks remain unmeasured.

[observed] [First pairs](oracle/paired.csv) show a frequency or scheduling
change partway through. K median −1.47%, paired bootstrap 95% interval
−3.52% to +12.24%, control −0.01%. Rust can inline in production. No
integrated timing or parity claim. No syntax change proposed for sort.
