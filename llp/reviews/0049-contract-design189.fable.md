# LLP 0049.010.000, Check a guarantee through a K call — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/design189.txt, SHA-256 e1625c9731a4a94ea0a14b7f97ca180a1e0b16e323628f5a8dcae67220eab6e3

**Recommendation: revise, then keep as an opt-in trial.** Single-body resolution is the right mechanism, but three things block it as written.

**Comparison**
- **Separate proof plus remapping:** this proposal wins. The proved body is the emitted body, so there is no two-sites-to-one mapping and no binding to a separately compiled provider object. The cost is duplicated code and re-proof per consumer.
- **Explicit-only grouping:** adopt its trigger. Auto-resolving "eligible" imports changes every consumer's hash and object. Trigger syntactically (caller `certify` demand plus provider `ensures`), never on proof outcome.

**Blockers**
1. **Order:** "append" places callees after callers. `positions()` reorders only under `closed_calls`; otherwise Lean sees the callee uncertified. The trial prepended and renumbered instead. This fails closed, but pin it.
2. **Linkage:** the clone must drop `export_abi`, or it gets external linkage, duplicate symbols and entry checks. `imported_parameters` requires `export_abi`, so resolve on the original graph.
3. **Diagnostics:** `check_replay` and the vacuity audit report through the consumer's name and source map. A failing cloned clause names the wrong file and line.

**Simplification:** make closure all-or-nothing. A partially opaque clone needs imports the consumer never declared (`direct_deps`). Also require matching module modes (`closed_calls`, `pointer_width`).

**Additional tests**
- Consumer `.lsri` and unrelated modules' C stay byte-identical.
- A private-body edit misses the warm object.
- A provider's private helper is cloned.
- Same-named functions in two providers resolve separately.
- `force_all_checks` restores every guard.
- A clone failure cites the provider's line.

**Rust:** the 10–59 ms deltas sit inside baseline spread and support no claim. Compare residual checks and code size against Rust with and without cross-crate inlining, under the same check policy.
