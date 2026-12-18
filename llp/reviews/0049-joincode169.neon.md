# LLP 0049.019.006, Linked handoffs — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/joincode169.txt, SHA-256 294ad725aa8e937c9822eab64f7b7852a336209d52016a1e26e63d869eb8bfaa

**Verdict:** Approve — no substantive correctness blockers found.

**Findings:**
- **Rust CLI (`inspect.rs`, `entry.rs`, `joint.lean`):** Peer entries go through the same `Plan::parse`, `obligations`, `locate`, and `dispatch` path as the primary, with `refine = false` so companions cannot inherit the primary's scalar refinement. Duplicate function names, companion count limits (8 total), and disjoint virtual/file intervals (`placedEntries`) are enforced and kernel-checked in Lean.
- **Lean proofs (`Wide.lean`, `Delivery.lean`, `Joint.lean`, `Lines.lean`, `HandoffChecks.lean`):** `Wide.checkWith` / `endOfWith` properly check the `x8` postcondition at `RET` after epilogue instructions while preserving the frame check. `Joint.join` derives the consumer's `nextInput` count and memory directly from `Wide.publish` of the producer's actual edit log, covers all `q : Fin 2^32`, and preserves both code intervals. Negative controls (`wrong`, `staleLine`, `slots`, and the late-clobber test) validate the intended failure modes.
- **Claims & scope:** The RFC accurately bounds what is and is not proved (no arbitrary machine producer correctness, caller register moves, relocation, or timing claims; Rust remains in production).

**Minor non-blocking note:**
- In the C test harness (`sample`), `queries` includes `width - 1`, which is fine for the four current cases but would wrap to `UINT32_MAX` (redundant, not harmful) if a zero-width case is added later.
