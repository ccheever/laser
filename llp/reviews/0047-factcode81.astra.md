# LLP 0047, Compiler alternatives — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/factcode81.txt, SHA-256 d5ca8d16270ac4898767cc1644faef9a75b79c5051f210b82f991f11672ab261

## Blockers for interpreting results

1. **Prepared timing includes initialization.** `prepared_rows` times `g.clear(s)`, including two fills and length assertions. This dilutes the validation fraction used for the 5% decision. Measure clearing separately and report solver-only, prepared-with-clear and integrated costs. The promised separate prelude measurement is absent from the supplied harness.

2. **The matched Rust control has different resource semantics.** K applies `affordable`, entry admission and a static step bound. Rust passes the original limit directly to `wide`. Establish equivalent effective limits and admission outcomes for every measured graph. Report the cost of enforcing equivalent resource guarantees separately from the native optimized Rust comparison.

3. **Shipping baseline equivalence is unverified here.** `verify()` checks `finish`, `fused` and `full` against `isolated`, but the timed `original` path has no visible corresponding assertion. Verify the actual rebuilt shipping path’s outputs and map on every function. Confirm that the optimized Rust and shipping hot bodies both move between link orders. The current placement assertions omit the new Rust `solve` specializations and shipping traversal.

## Follow-ups

- `Fresh` provides credible single-use ownership within the Rust boundary. The rewritten ABI still depends on manually matching `checked` and `quick`. Assert generated signatures and calling conventions agree before substitution. Retain the explicit limitation on K enforcement.
- Replay malformed representable graphs through `Built::import` beyond the two handpicked failures, especially partition gaps, invalid handler targets and mismatched columns.
- Keep earlier percentage savings distinct from this experiment. Report paired uncertainty, memory and both link orders before drawing conclusions.

## How K could beat optimized Rust

Eliminate the remaining uses scan by accumulating first-pass `carry` into the change reduction. With zeroed `after`, its OR equals the existing uses seed combined with first-pass bits. Preserve zero-limit behavior, later-pass XOR, bounds and fuel accounting. Give optimized Rust the identical transformation and compare against its existing forward-order specialization and shipping Rust.
