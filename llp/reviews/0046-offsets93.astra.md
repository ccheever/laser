# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/offsets93.txt, SHA-256 1ff0a6092b742864e7e8e5d95a1c2d73c36278fcd50bb02879a09a80fd6af795

**One material change before the trial.** The supplied expander still recognizes `reverse_blocks` and emits the counted, zero-anchored loop. Update the recognizer, lowering, diagnostics and references together. Test that `reverse_blocks` loses its special treatment and that `blocks_from_end(10,4)` actually yields 6,2.

The revised anchoring is clear. Specify cursor initialization explicitly (zero forward, captured end descending), and require the invariant to be established before evaluating the forward subtraction guard. Update the fuel specification to cover the generated while loop, invariant and binding, including early returns.

**Verification.** Restoring 95 eliminated and 48 retained checks is encouraging. Compare individual proof obligations and retained check locations. Equal totals can conceal a regression inside the hot loop. Verify both directions independently, including the reader’s validation pass.

**Rust comparison.** Benchmark optimized Rust using `chunks_exact` and `rchunks_exact`, alongside equivalent explicit cursor loops and unchanged shipping Rust. Match validation, remainder handling, failure results and allocation guarantees. Measure paired isolated and integrated timings, uncertainty and memory costs.

K could beat Rust by carrying verified alignment and bounds facts from the reader’s validation pass into its accumulation pass, eliminating repeated checks while preserving rejection behavior and loan guarantees. Inspect generated code to establish whether Rust already achieves this.
