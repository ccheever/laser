# LLP 0049.019.004, Block facts — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/editcode160.txt, SHA-256 b56cb13aa81d653460b269bc0915d62720ebeb073c8f57d351debb25eaed8e1a

**Concrete Failures & Regressions**
1. **Unchecked store width (`portable.lean`)**: `tick` for `.store` writes raw `val.eval s` into `Memory` without enforcing `u32` bounds (`checked`/`word`), permitting non-`u32` values in `Outcome.wrote` and `replay`.
2. **Read-only proof regression**: The spec requires "no edits" to existing read-only proofs, yet `Clamp.lean` and `Source.lean` were modified (`resume`, `primary`, extra `run` rewrites).
3. **Loop invariant gap (`portable.lean`)**: `.loop`/`.again` skips invariant checks when `cond` is false, leaving exit-state invariants unchecked.

**Portability vs. Machine Verification & Missing Assumptions**
`Line.Edit.compose` verifies `fit` only in the portable K model (`other0`), not Arm64 machine code. Only `hit` is machine-verified (`Agrees`); `fit`'s assembly, frame clobbers, and `u64` return slot remain unverified. `Batch` also assumes strict disjointness (`separate`, `slot`) and word-addressed `Memory`, omitting byte-level aliasing and unaligned access.

**Challenge to Rust Comparison**
Rust `pilot` tests only compare concrete vectors against `portable.lean`. This is differential testing, not a proof that `portable.lean` matches Pilot or compiler lowering.

**Ranked Recommendations & Speedups**
1. **Enforce `u32` bounds in `.store`** and check invariants on loop exit.
2. **Restore backward compatibility** for read-only proofs without requiring `resume` edits.
3. **Speedups (retaining guarantees)**: Replace monolithic `simp [tick, ...]` calls (needing 2M–4M heartbeats) with targeted per-statement step lemmas, and avoid `decide +kernel` on long concrete traces via symbolic `omega` lemmas.
