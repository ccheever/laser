# LLP 0036.002 private calls, revised trial — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the grapheme research, RFCs, comparison and source excerpts. Dispositions are in LLP 0036.002.
**Input:** Laser-Private.Zey2z5/panel/selection.txt, SHA-256 b8a1be2166ff01e2a94f5cd75d0a7bb67b6034e698bbc8e310dff154ca706ce6

**Verdict:** run it, but only as a compiler diagnostic. It cannot reach the Rust gate, and the RFC should say so up front.

**Blockers before running**
1. **Selector is unevaluated.** The survey's `record` row is the old textual pattern (SHA-256 1,912→2,608, +36%). Run the real selector over all 16 modules, predeclare the expected selections and set a growth limit for unrelated programs. If it picks only `decode` and `advance`, admit it is `@inline` spelled as a heuristic.
2. **Size evidence doesn't reconcile.** The text says 3,088→3,152; the table shows 3,340 for `inline` (+8.2%, near the 10% limit) and 3,112 for `record`. Name the build the gate measures.
3. **Thresholds were set after the result.** The ≥5% bar follows an observed 13–20%, so the timing is only confirmatory. Make the primary acceptance that compiler output matches `final-inline.s`, with the 21 checks and signatures unchanged.

**Highest-value changes**
- **Make `k/abi` the primary metric.** `abi/one` is within 3%, so the ABI is not the cost. Hinted K is still 9–16% slower than the same algorithm in Rust on non-ASCII offsets. The residual is generated code, probably the status-plus-`out_ret` convention and in-loop checks. Add a non-shipping run with those checks removed to bound the ceiling.
- **Fix the Rust control.** Fused Rust is 44% slower than shipping on ASCII offsets because it inherits K's count-then-zero-fill output. Add an unconstrained fused Rust control.
- **ASCII is untouched.** Hinted versus plain K is −0.3%, so substitution fails regardless.

**How K can win:** not on `&str`, where Rust gets validity free. K already beats two-pass validating Rust by 4–7%, so its niche is unvalidated bytes. To tie on `&str`:
- Discharge the hot-loop checks by proof; safe Rust still keeps the second table bound.
- Replace the `breaks` branch chain with a generated 24×19 transition table, checked exhaustively against `advance`.

**Correctness and ownership:** inlining changes neither, and I found no kernel defect by reading. Keep the failure-after-write test.

**Ergonomics:** a nine-clause selector is harder to explain than a hint; acceptable only while off by default.
