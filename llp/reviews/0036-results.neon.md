# LLP 0036.005 writer results, first trial — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0036.005.
**Input:** Laser-Writer.58xiNM/panel/results.txt, SHA-256 5c10df97fcf773a7cec12cf6e295e70cee0344ad88424b0d106ea515d875848b

**Verdict:** Approve the `--prefix-output` postcondition-gating experiment, but **reject the big-M disjunction encoding** in LLP 0036.005. Split them: ship fail-closed gating for existing linear `ensures` first, and redesign conditional postconditions cleanly.

**Unsoundness and design traps:**
1. *Big-M fragility:* Encoding `x>0 ∨ Y≤c` via `M = 2^32−1` is sound only when every atom has verified `[0, M]` bounds at every return. Worse, multiplying `M` by positive integer certificate weights invites `i64` overflow in linear combinations.
2. *Silent fail-open seam:* In the current lowering, `contract_goals` returning `None` records an empty `start..end` range in `diag_table.postconditions`. Gating must explicitly reject `None`, never treat zero goals as proved.
3. *Unproved real kernel:* The probe log shows `restricted_base` unproved and `restricted_fast` failing Lean cutpoint checks. Fixing why the real `boundaries` loop fails cutpoints matters more than encoding disjunctions.
4. *Syntax distortion:* Avoiding a small Lean checker change forces awkward, unreadable K (`text.len>0 or result>0 or offsets.len==0`) that does not generalize beyond `u32` constants.

**Simpler approach:**
Extend the Lean checker with guarded postconditions (`P => Q`): at each return, append linear hypotheses `P` to `retHyps` before checking `Q`. This is exact, needs no big-M arithmetic, avoids overflow, supports non-constant bounds, and lets K authors write natural implications.

**Writing K, Rust comparison, and winning cleanly:**
Proved `ensures` solves the exact semantic gap from the mutation study—catching the empty-string `0`-refusal bug at compile time with zero runtime cost—without weakening the independent prefix cursor. Still, proofs will not close the +53% `roots` FFI overhead or +9–13% reordered tuned-Rust text gap. Keep Rust in production; win by pairing ergonomic, fail-closed contracts with separate ABI/codegen work, never by trading away guarantees.

**Required tests:**
- Reject unsupported (`None`), false, stale, and misattributed `ensures` under `--prefix-output`.
- Confirm the empty-string mutation fails verification.
- Verify identical C/asm output and resolve the `restricted_fast` cutpoint failure.
- If big-M is retained, fuzz `0`, `u32::MAX`, `2·u32::MAX`, and certificate-weight overflow.
