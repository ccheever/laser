# LLP 0049.019.002, Authored register widths — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/widthfinal154.txt, SHA-256 b61b764a518667713c24d895e5fd939fea991646852e86670fac83324c972e97

**Keep author-selected W/X widths as experimental opt-in.** The proof looks sound within the admitted instruction model. Projection covers arbitrary high inputs, nested operations, reads, decisions and writes. Exact operand agreement precedes erasure. The separate `fullZero` lemma establishes full X0 zero on every modeled exit, including W copies.

Ownership survives. Data writes destroy pointer authority, copies require data, and memory operations recheck authority. Exclusive edits and result-slot disjointness remain caller obligations at the raw ABI. Keep the immutable-store diagnostic and mixed-width transfer tests.

**One evidence discrepancy:** the supplied negative replay prints `actual = spec`, while the revised checker uses `actual.map Trace.erase = spec`. Capture a fresh rejection against the final model before freezing. Confirm prerequisite failures cannot silently skip the suite.

**Performance:** 7/7 and 14/14 live matches establish scheduling control. Identical instruction streams still show substantial timing differences, while inlined Rust wins decisively. Finish reversed layouts and paired controls, then prioritize verified integration that eliminates call and result-slot overhead. Measure whole-loop time and memory against optimized and shipping Rust. Keep Rust deployed pending demonstrated parity.
