# LLP 0049.012.007, Observed results — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/observecode128.txt, SHA-256 4f0da829787b08c82d41283f70ed7eaa4a3bbc96c4e5b3a5cd80f04615e413e6

**Soundness & Raw-Equality Leaks**
No raw-equality leak is visible. `sameBranch` quantifies `yes`/`no : Option α` independently of the bound word, so Lean rejects rewrites when the word escapes; no raw-word theorem is emitted.

**Reliability, Replay & Coverage**
- **Unconditional emission:** `Proofs::emit` generates `zeroTestN` for every `Key`-matched reachable pair. One failed `omega` discharge (e.g., 16 `sum8`s expanding 128 lanes) aborts the entire file even if unused. Control: emit only for observed call sites or lower the `totals` cap.
- **Replay/budget risk:** Non-empty `tests` prepends a 120k-step `simp` pass (`observer.lean.in`) lacking reduction lemmas, then runs two further `simp` passes and weakens `rfl` to `with_reducible rfl`, risking heartbeat exhaustion or defeq failures. Control: test mixed reduction+observation callers against heartbeat limits.
- **Missing RFC tests:** `observations.rs` omits lane-omission, wrapping-sum cancellation, and mismatched short-view negative tests.

**Generalization Gaps**
- Rewriting requires `if` immediately after `bind`; any intervening binding, boolean flag (`let z = x == 0`), or helper breaks it pre-`bind_assoc`.
- `ZeroInputs` sorts without deduplicating (`a|a` misses `a`), `zero_inputs` omits `umax`/masks/thresholds, and the 32-theorem cap truncates arbitrarily.

**Challenging & Beating Rust**
Tuned Rust (`vaddlvq_u8`) emits the same 4-instruction sequence with inlining and zero boundary cost; single-block K won't win. To beat Rust with equal guarantees, lift observer equivalence to loop schedules—unrolled multi-iteration widened reductions and deferred zero checks—where LLVM must preserve exact values unless `unsafe` is used.
