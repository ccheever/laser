# LLP 0049.017, Composing checked operations — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/prodfinal149.txt, SHA-256 34451d87a45d5a2b3fe35c8c646b78fae03b3641b2a63bcad731aa57dd2a337e

**Verdict:** No proof-soundness blockers remain. Two small test/consistency gaps and incomplete timing/schedule reporting remain before closing the RFC.

**Proof Soundness:** Solid. The 7-bit per-view byte counters (`offset + stride ≤ size ≤ 64 < 128`) prevent cross-view carry. `vectorStep` decodes exact unsigned `umull`/`umull2`/`umlal`/`umlal2` masks (`0xffe0fc00`), reads all operands/accumulators before writing, and rejects signed twins (`Checks.lean.in`). `pack_product`, `lower32`/`upper32`, and `pack32`/`marshal` match. Lean replays with `-DwarningAsError=true` and standard axioms only; `verify.py` explicitly asserts `not caller_verified and not linked_verified` for the unproved binary refinement.

**u32 Aliases & Regression Risk:** `portable.rs` adds a `Let` branch for `u32` local aliases (`let w = v`), but no test covers it (positive or negative). Also check `machine.rs::reads()`/`total()`: if `u32` aliases sit between `SliceLoad`s, `reads()` and `portable.rs` may diverge. In `proof.rs`, `@SMALL@` runs `simp [project, ...]` on any `ForCounted` with `end ∈ 1..=4`; sound, but carries minor heartbeat regression risk on existing small-loop proofs. Version-3 `proof_input` is safely isolated to `unit == 4`.

**Correctness vs. Timing & Reproducibility:**
- *Correctness* is strong: `verify.py` checks byte-identical `lib.a` against the timed archive; `probes.c` natively validates page-end short/mixed bounds, aliased slices, tied `umull`/`umlal2` reads, counted capture, and wrong-half refusal.
- *Timing* is separate and incomplete: only sizes 341 and 4096 are reported (not all `SIZES`), and `schedule2.py` (`carry`/`double`) is unproved/unmeasured. Since ordinary K and matched Rust already emit `umlal`/`umlal2`, `fused` regresses ~2× vs. K. `short` meets targets at 4096 (1.75× over K; ≤1.13× vs. controls) but is borderline at 341 (CIs cross 1.3× over K and 1.15× vs. `coral_tuned`).
