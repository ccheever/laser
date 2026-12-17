# LLP 0048, Language design — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lanecheck97.txt, SHA-256 eb794ea022c9359d3dc645a7656f09e29c442195cea991f4344b1f7b20696226

**Review (no ratification):** No soundness blockers found in the changed compiler, Lean checkers, or tests. Register-bank isolation (`bits w 26 1 == 0` in `RegionBlocks.lean`, `m.a < VECTOR` in `flow.rs`), complete typed `VectorOp` decoding (`vectorImage = vectorSource`), and forward whole-register initialization across joins (`vectorFlow`, including `uadalp`/`sadalp`, `shrn2`/`rshrn2`, and `ins` destination reads) close the prior gaps. Two minor hygiene notes, not blockers: `oldVector` omits `vec` range checks on `pairQ` (relying on `legacyTransfer`), and `vectorFlow` checks `before` rather than `defined` against `0xffff00ff`.

**Challenging Rust comparisons:**
- A single-pass stereo leaf is likely memory/port-bound; shipping safe Rust with length asserts and `chunks_exact(8)` often autovectorizes to near-identical `ld2`/`saddl`/`shrn`/`st2`, while Rust intrinsics inline into callers without K's adapter/guard overhead.
- Comparing K to `unsafe` intrinsics conflates assurance levels; idiomatic safe Rust is the same-guarantee baseline, not artificially scalar code.
- Bare-leaf timings hide wrapper, disjointness, and ABI-marshaling costs; only end-to-end paired measurements are valid.

**How K can beat Rust with the same guarantees:**
- **Discharge guards statically:** Propagate caller `requires` (`src.len == dst.len`, `mode <= 1`, disjointness) to elide runtime adapter checks at the region boundary.
- **Fuse pipelines:** Merge stereo shaping with adjacent DSP/packing stages in one verified region to eliminate intermediate memory traffic where safe Rust's autovectorizer breaks down.
- **Lock deterministic schedules:** Retain unrolled, interleaved SIMD schedules immune to LLVM cost-model regressions while preserving safe Rust's memory-safety guarantees.
