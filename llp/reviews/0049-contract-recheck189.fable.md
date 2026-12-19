# LLP 0049.010.000, Check a guarantee through a K call — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/recheck189.txt, SHA-256 a59929f5f0cc890cae45b3dc42d6aa839938473d7bb2ac51a70e4308eef0bc72

**Keep as a bounded trial.** I found no remaining soundness blocker in the current code (reviewed by reading only; nothing was run). Clones are rebuilt node by node with fresh sites, closure is all-or-nothing, `closed_calls` gates proof order, and budgets are per root. Prior objections from both rounds are addressed.

**Narrow fixes before merge**
1. `interfaces()` now fails with "missing K source". Positions are diagnostics-only by its own comment; a module without a map (bundled/std?) should get empty `lines`.
2. Private linkage still rests on caller convention. Make emission error if a `ZkContract` clone would get non-`static` linkage; otherwise two consumers bind by link order.
3. Rollback is untested: every tested failure aborts before the first push, so `drain(mark..)` is always empty. Add a provider calling an admissible helper, then a ROM helper, after a successful root; assert function count and site IDs match baseline.
4. Confirm error selection follows module order, not first finisher; the false clause fails the clone too.

**Rust**
Identical bytes across original, local and split builds mean this change contributes nothing to 0.90–0.93x; drop that ratio here. Report what changed: +680 archive bytes (12%), replay time, and a hand-written guard (`u8<<1` solver gap) Rust never needs.
