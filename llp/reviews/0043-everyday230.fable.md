# LLP 0043, Keeping K simple at application scale — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/everyday230.txt, SHA-256 90aab0a09a76f0569fbdf17ac3b7252534c2b9516bfeaea3ccebd3d7223e8540

**Verdict: revise before splitting proposals. This is not ratification.** The framing is only partly accurate: it merges proof acceptance, authoring friction and runtime cost, with runtime evidence for only one.

**Missing or misleading evidence**
- **The arena loan has no failing baseline.** The table says the `Arena[i64]` loan "still fails", but the control shows `push` refused under the one-byte budget. The loan's result at eight bytes is never reported.
- **The signed owner is not isolated.** Renaming a file tests the filename. `Depth` changes an i64 field, an input slice and an `edit` slice together, with no diagnostic quoted.
- **The layout failure confounds compiler and target.** No triple is given for Clang 22.1.8 or Apple Clang.
- **Proof failures have no demonstrated runtime cost.** Nothing shows the optimizer keeps the checks Lean rejects in `add` or `read`. The sites behind 0/1, 1/3 and 4/7 are unnamed, and 1671 has no failing count.
- **Bases are mixed.** Rows lack per-row commits, though the port differs on owner arrays and value order.

**Rust comparisons**
- The 8.4% and 17.1% figures lack a baseline (split locals or Rust), variance, flags, and whether the restoring precondition was present. Attribution is admittedly uncertain, yet they "rule out" production.
- Guarantees are unmatched: release Rust wraps on overflow by default, while K traps. An overflow-checked Rust arm is needed.
- 1000100 matching products show agreement, not parity. Rust likely uses one widening multiply against K's four limb products or a library call.
- "Performance holds" has no tolerance, so it cannot fail.

**Where guarantee-preserving speed may hide (measure first)**
- Executed check counts in append and resize.
- Owner field reloads.
- Facts dropped at method calls.
- Cross-language calls in the mixed solver.
- Wide-multiply lowering.

**Falsifiers**
- Emitted `add` and `read` are already check-free: item 1 is acceptance only.
- The loan passes at eight bytes: the arena half of item 2 dissolves.
- An all-K owner versus split-locals run shows no gap: the deficit is boundary cost.

**Blockers**
- The link retry keys build behavior to a linker failure, not the target.
- State whether new arithmetic rules are proved in Lean or trusted.
- State whether a failed `certify` rejects the build or retains checks.
