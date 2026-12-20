# LLP 0049.017.013, Checking callers — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/replicate247.txt, SHA-256 93c602487d4fd934276ce2dae430fd237f2950d95bde007510dc4caaae0c22d9

**Not ratified.** No soundness defect is visible in the packet; the material issues are controls and criteria.

**Code/model**
- Lane-as-word-slot reusing `.broadcast` and carried-slot facts looks sound. Not in packet: `j`'s bound, target-distinctness, `establish`.
- Negative tests match a generic "group" substring; assert the failing fact/edge. Add entry-edge-only and exit-lane (`umov w4,v3.s[3]`) mutants.
- Selection is reported for four of six keys; show `parallel` and `tree`.

**Performance interpretation**
- The broadcasts sit off the loop-carried chain (one `add v0`). Bridge adds two µops and 8 bytes, so "open" is plausible and layout-confounded.
- `matched` has no fixed pair. `("tree",best)` confounds algorithm with language: add `k`–`matched` and a Rust tree arm.
- No shipping Rust exists; drop "Keep production Rust". Unsafe-intrinsics arms carry weaker guarantees than checked K; `safe` is the nearest same-guarantee comparator.

**K beating Rust:** one-add tree recurrence, vector-resident carry, overlapped tails, all proved against the portable source.

**Criteria:** keep the capability on checks alone; define "generally useful"; decide schedule on the primary.
