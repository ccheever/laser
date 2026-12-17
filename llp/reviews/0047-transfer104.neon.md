# LLP 0047.010.002, Machine results — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/transfer104.txt, SHA-256 8496241714393b2b2ad67e87e845b93aede16aca50e6306152d999d87ddfafdf

**Theorem scope:** Starting the no-handler theorem before `bic` closes Fable’s swap but leaves the core soundness boundary unproved. Showing `commit` preserves consistency on disjoint rows still assumes `incoming[i] == old_after[i] | uses[i]` on pass ≥ 2 without proving `gather`, `combine`, `handler`, or `latch` establish it—or that `x10 == 1` iff pass 1. Without a pass-level invariant tying `scan`, `pass`, and `latch` together, store suppression rests on unverified state.

**Controls:** Comparing `reordered` (137 words, 8.82M step bound) to `conditional` (144 words, 9.96M/10M limit) conflates store suppression with code-layout shifts, two NEON-to-GPR `umov`s per row, and near-limit credit pressure. Same-author modeling and test design also weaken transfer evidence.

**Decisive mutation:** Drop `umov x9, v20.d[1]; cbnz x9, save` or `subs x9, x10, #1; b.ne latch`. Both keep `v2`/`v3` change tracking intact while silently omitting required stores on odd-word diffs (words 1 and 3) or pass-1 zero-`after`/nonzero-`uses` rows—directly testing whether the Lean spec enforces all four words and pass-1 writes.

**Rust comparisons:** `rust`/`tuned` are handicapped by scalar loops and no native CPU override, whereas `original`/`specialized` bypass K’s checked writer, column resets, and `live` RegSet conversion—and `specialized` exploits variable width. Neither provides an apples-to-apples ceiling.

**Beating Rust (same guarantees):** Split pass 1 out of `row` (dropping per-row `x10` tests), replace double-`umov` store guards with width-specialized (1/2/4-word) kernels, and eliminate `live`’s conversion boundary under the same frozen Arm64 semantics. No ratification.
