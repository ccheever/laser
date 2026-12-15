# LLP 0038, Ordering bidirectional lines — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the port, LLP 0038 addition, draft 0038.005 and initial paired results. Subsequent corrections and measurements are in LLP 0038.
**Input:** Laser-Order.s0KUqf/panel/order.txt, SHA-256 661a1b889992d283286ce8d7c1eb86bf38fdb40dffc62d4e98040d224f732e79

**Verdict: revise.** Keep the port as an experiment, not a replacement. Narrow 0038.005 to its diagnostic step.

**Material defects**

1. **`one` isn't one-credit for K.** `coverage.csv` is identical for `layout` and `one` (rtl: 24 calls, 489 credits), and K beats `single` on `one` by 5–15%, impossible if both ran budget 1. Only `single` shows the latency: 7–9 ns per K call against 2–4 ns per shipping step, so one-credit K is 1.5–3.7× slower than ship on section. *Test:* log budgets per op; add a true one-step arm against ship.
2. **Refusal panics.** `advance` asserts `paid >= 1`, so nothing discards a job, and refusal can follow partial writes. K's `no_trap` becomes a host panic behind two dozen refusal sites not shown unreachable. *Test:* inject a mid-line refusal, rebuild through the retained `VisualOrder`, compare output.
3. **No parity.** Against ship, layout/one/full are slower on 6/6/4 inputs (+5…+16%), and public `hyphen` is +17.5% (4-cell lines, a third allocation). Against prior everything is open: the section saving is at most about 2% of layout, below the 3% floor. *Test:* instruction counts and long-line workloads.
4. **Thin equivalence.** Arms are cross-checked only by line count. Every input has inline boxes, `compact_hyphens` is 0, six inputs share one body, and no call nears 128 steps. *Test:* diff `dump` output across arms, widths and budgets; add boxless paragraphs.
5. **Shared-oracle blind spot.** The `lowest_odd = 126` sentinel is a reachable even level under UAX #9, so an all-126 line is reversed once by both implementations. Generated levels stop at 8.

**Comparisons**

- **Attribution:** the data already answer the [inferred] question. Against `aligned`, K is never faster and is +30–36% on the three identity-only inputs. The −20…−77% against ship is batching and packing, which Rust can have.
- **`abi` control:** it isn't clean. `matched.rs` indexes with panics and its shim skips the overlap check K's entry performs, yet K wins 4–7% on identity lines containing no logic. Disassemble before citing.

**Faster K, same guarantees**

- Compute identity lines in the host; there is no slice to prove.
- Merge `reset_order` and `order_line`. Lines take 2–3 calls of 7–20 credits, and the split exists to satisfy the prover.
- Let K read levels and classes through views instead of Rust staging them, update state in place, recycle `words` across lines, and fill public vectors directly.

**0038.005**

- **Diagnosis:** the evidence fits positional sharing (`simple` passes with two same-shape continues). If so, certificates from other paths fail symmetrically; add an arm that extracts against hypotheses common to all continue paths.
- **Evidence:** name all four failing sites and inline the sources instead of citing a temp packet.
- **Timing:** a time-boxed diagnostic is worth doing now. `paid=tick+1` with `continue` is the budget idiom, and the prover-driven split already costs a crossing per line. Don't gate the port on it.
