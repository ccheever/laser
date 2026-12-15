# LLP 0038, Reusing font directories — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent follow-up review of the same directory and read experiments. The reply precedes the subsequent alternative implementations.
**Input:** Laser-TableLookup.Up00eO/panel/tablelookup.txt, SHA-256 c74ab80346c82ea2ab072ed03798a2886d56c598209949d643d8118a0f922ca6

**(a) Keep the compact directory cache experimentally.** The 49% cached-query improvement over previous K warrants further investigation. Removing aliases alone saved 40%, so much of the gain depends on directory composition. Measure independent fonts with no aliases, interleaved aliases, frequent fallback and different face lifetimes.

**(b) Revise the fixed-width spelling, retain the experiment.** The linked 32-bit loads and reversal accompany a convincing 14.96% improvement over compact K. Encapsulate reversal in checked big-endian library readers. Hand-written masks obscure intent and invite maintenance errors. Verify identical lowering, unaligned access semantics and truncation behavior. Inlining and layout remain confounders.

**Correctness and ownership.** Deduplication requires deterministic visits on identical immutable bytes, preserving first-occurrence order and distinguishing continuation from terminal zero and failed reads. The private adapter supplies the essential lifetime coupling. The exported integer cannot establish provenance. Keep it private to that ownership boundary and test stale *packed locations* against same-length replacement data, including a false positive.

Lean establishes abstract deduplication and packing, with native decision axioms for the latter. The missing argument connects executable eligibility, complete directory coverage, binary search and lazy glyph reads to the linear decoder. Test interleaved aliases with truncated final glyphs, reversed physical offsets, supplementary scalars and format-12 overflow. Explicitly retain the shipping overflow discrepancy.

**Rust comparison.** Cached parity remains unresolved. On the shipping engine, `loadonly` loses 13.61% including validation, 30.23% on masks and **77.35% on ASCII** against compact Rust. The unchanged ASCII algorithm makes that last result particularly important to investigate across independent builds. No integrated reader win is established.

Matched Rust also rereads the selected endpoint after binary search, whereas cached K omits it. Give Rust the same optimization and inspect both linked loops. Replay actual lazy indexing decisions alongside eager validation.

**Next experiment.** Prove endpoint-array bounds once, specialize search by format, and hoist invariant mask-row reads while preserving lazy failure semantics. Repeat paired comparisons on both engines, including forced checks, independent builds, face size, stack and code size. Zero metered allocations leave those costs unresolved.

Keep shipping Rust. Neither experiment establishes adoption readiness.
