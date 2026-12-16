# LLP 0043, Keeping K simple at application scale — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/hostlink417.txt, SHA-256 e764125c593e510867c3314e17fee3fd841af12cc19b12b6ac21fc9f97916b17

**Second review — not ratified.**

**Blocking**
1. **Demand vs. risk.** Zero `extern fn` in 1,723 files, eight eligible closures, one reproducer, and a local `Row` already builds on both targets. Yet .001 threads width and a root-only provider through `elaborate_sources` and `elaborate_one`, which every ordinary build uses. Require identical corpus IR hashes before and after, not a 5% threshold.
2. **Gate unmet.** Research demands original sibling data plus a real service; .003 uses an annotation-stripped copy and a scripted provider, with the real engine native-only.
3. **No withdrawal rule.** .003 offers investigation thresholds only; 0043.016 had one.
4. **.003 state.** A scalar-only entry cannot carry `read` across calls, but shipping's reader persists. Specify where it lives.

.000/.002: no new blocker. Add a sibling containing `extern fn`, and assert instruction equality on the `--host` pair.

**Rust comparisons**
- With a scripted provider, K loses to shipping Rust (inlined polls) and nearly ties the opaque no-LTO control by construction. Only the real engine discriminates.
- Normalise per line, not per call including setup.

**Faster K, same guarantees**
- Emit no spills around `may_gc` host calls when no managed value is live; driver state is all `u32`.
- Scalar-replace the local `TypesetParagraph` and inline `typeset_reply`; the POLL check folds and `budget` stores die.
