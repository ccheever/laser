# LLP 0048, Language design — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/register98.txt, SHA-256 2b2ce471451737eba11f40fe6010ec23bc5abe26ea4dddb4179de0a5d656d03e

**Rust Comparisons & Beating Rust**
`controls.rs` tests isolated `unsafe` leaves, not shipping Rust pipelines. Unpinned five-build runs (where K drifted 64 to 84 ns across series) understate placement variance and omit admission, streaming memory, and cross-module checks. K will not beat Rust by chasing opcodes in leaves; it can beat Rust *with the same guarantees* across subsystems by propagating verified invariants (unchanged validated data, bounds) to eliminate redundant guards and width widenings, combining closed internal calling conventions with verified vectorization—matching `unsafe` Rust speed under safe Rust guarantees.

**LLP 0048.004 (Register Programs)**
This is a hygienic **inlining macro**, not a real machine call. Real calls (`bl`/`ret`) require link-register continuations, caller state preservation, and shared code text; inlining duplicates words and leaves calling conventions untested.
- *Changes:* Parameterize lane arrangements and immediates; allow bounded scalar and memory ops so authors can factor real tails and load-compute-store loops.
- *Counterexamples:* Nested `use` aliasing an `out` with an outer `in`; `shrn2` reading an uninitialized `out`; branching into an expanded body; exponential DAG expansion.

**LLP 0048.005 (Lane Permutations & Halving)**
Modeling general ops (`rev*`, `s/uhadd`, `s/uhsub`, `s/urhadd`) with Lean decoding avoids a stereo hack, but adding ISA families per RFC does not scale (`smull`, `tbl` stay blocked).
- *Changes:* Link `Halves.lean` directly to Pilot/Lean instruction semantics, and prioritize author-definable typed ISA specs over piecemeal additions.
- *Counterexamples:* `rev32` on 32-bit lanes (element ≥ group); D writes zeroing live Q upper halves; `shsub(-32768, 32767)` floor rounding; `uhsub` underflow.

**Assessment Criteria (No Ratification)**
Do not ratify. Require pinned benchmarks including wrapper and admission costs against safe and tuned Rust, a fresh-freeze unrelated task (e.g., transpose or FIR) proving zero-overhead `op` factoring without word regressions, and automated rejection of all counterexamples above.
