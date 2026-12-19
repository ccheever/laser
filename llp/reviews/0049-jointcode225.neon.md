# LLP 0049.017.012, Composition through a loop — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/jointcode225.txt, SHA-256 e371a25aa177c6e10d99b3cf0356a3e5fc4c57281876578f1f958b795fa483bd

**Corrections Verified**
No soundness blockers remain within the stated TCB (ANF/symbolic extraction, hardware semantics, caller ABI/disjointness). The revisions close the prior review's concrete gaps:
- `expanded` in `source.rs` charges both branch arms cumulatively against the 1,024-step bound.
- `AccessOK` in `induct.lean` instantiates `address` per event in `Together.before`, linking modeled accesses to 64-bit `uxtw #2` bounds.
- `sourceTrip` rejects IV shadowing (`id ≠ p.iv`), and `counted_selection` verifies `w16` and trailing-label refusals.

**.002 Closed Caller Evaluation**
The plan is explicitly closed and claims no native caller proof (`runtime_binding_verified: false`). `composed` genuinely threads the writer's mutated post-state (`w.cells`) and scalar (`w.result`) into `Reader`, proving source-vs-machine equivalence of `(w, s)` for all initial memories and dirty high halves—not mere identity. However, `Origin`/`plan` is an overclaimed provenance check: `conforms` only checks a hardcoded literal list rather than interpreting wiring, so the negative replay tests only exercise a detached guard.

**Rust Controls Challenge & How K Can Beat Rust**
The Rust controls are asymmetric. `ordered_*` uses `read_volatile`/`write_volatile`, imposing stricter hardware barriers than K's ordinary `ldr`/`str` (which only proves model-level event order), unfairly penalizing matched Rust. Conversely, `iterator_*` and `fused` use LLVM vectorization/fusion without linked machine-code proofs, while K pays for two counters (`index` + `remaining`) and a branchy `cbz` reader. No shipping Rust counterpart is benchmarked.

To beat Rust with the same guarantees:
1. Drop the second counter via proved advancing-pointer post-indexed `ldr`/`str`.
2. Add proved branchless `csel` for `score` to avoid 50%-density mispredictions.
3. Prove stride-$k$/NEON trips with a tail, omitting LLVM's runtime alias-check prologues.

**Bounded Revisions**
1. Derive `chain` from a tiny typed caller IR so provenance governs wiring.
2. Allow read-only invariant scalars/lengths in `sourceTrip` without redundant carries.
