# LLP 0049.006, Choose one shared count — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/sharedcode113.txt, SHA-256 c27c821c4812416a8e2492b4d10fbb23a3b5b1824ce410b0063965228e607605

**Blockers**
1. **Bitmask shift bound (untrusted inputs):** `region/mod.rs` (`1u64 << view(name)?`), `spans.rs` (`mask & (1 << view)`), and `direct.rs` (`mask & (1 << i)`) assume parameter indices `< 64` without a visible guard. At `>= 64` parameters, debug builds panic and release builds wrap modulo 64, silently aliasing views.
2. **Proof–benchmark boundary gap:** `Shared.lean` proves `outer` for K’s `paired` in `CallerModel`, and `SharedOffsets.lean` proves only the `offsets` leaf (not `layout`). Wrapping each leaf in a separate handwritten public ABI adapter leaves its cut check, `min` preparation, and ABI preservation outside the Lean proof.

**Checks & Future Work (Non-Blocking)**
- **Register aliasing:** Sound. `locals.rs` reserves `minlen@wN` in `Bank` before allocating bases, locals, and result; rejects pin conflicts and `< 2` views; and `bounds.rs` soundly verifies exact `min` across all views.
- **Element lengths & high bits:** `replay.rs`, `trial.rs`, and `spans.rs` scale per view by `params[i].bytes`, while `flow.rs` and `lifetime.rs` enforce narrowing of unspecified upper bits. Mixed-width `minlen` is only replay-tested (`compare`); `locals.rs` and `ValueModel.lean` remain `u64`-only.
- **Ownership & coverage:** `place_locals` requires checked K; hand listings reject duplicate/non-view `minlen` args, leaving disjointness as a caller-proof premise. `ranges.rs` and `guarded` conservatively skip `MinLength`, and Lean proofs are `#[ignore]`d.

**Rust Comparison & How K Can Beat Rust**
Safe Rust `zip` already hoists `min(left.len(), right.len())` to entry; `minlen@wN` merely removes K’s prior two-counter tax. On `pair_edit`, inlined `rust_pair` avoids `bl`/`ret` and K’s `lsr wN, wN, #0` (LLVM knows 32-bit Arm64 ops zero-extend), while the serial `a`/`b` dependency and early exit bound long-slice throughput for both. Benchmarking a handwritten adapter against Rust requires matching `-C target-cpu`/LTO and counting full entry, cut, and count work.

To beat optimized Rust with identical safety guarantees:
1. **Eliminate boundary tax:** Inline verified leaves or contractually zero-extend `w` inputs to drop `bl`/`ret` and `lsr`.
2. **Exploit private ABIs:** Against non-inlined Rust, pass 3 pinned registers, reusing caller-known `min(k, n-k)` without spills.
3. **Verified scheduling:** Emit machine-checked 2×-unrolled `ldp`/`stp` or NEON loops—especially on 3-view `offsets`, where nested `zip` hinders LLVM—preserving exact bounds and `noSpare`.

No ratification; no production selection.
