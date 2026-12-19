# LLP 0049.015.001, Reusing checked extents across calls — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/boundcode191b.txt, SHA-256 8d0956831a324c86295195f00d1431fb537b04ca604ba7dc555861c8824e306e

**Recommendation — approve the proof-search design, pending final validation.**

- **Medium — diagnostics remain order-sensitive.** `bound_context` can fill all six slots with earlier inequalities sharing the goal’s sign and their supporting bounds, hiding the decisive offset again. Add a regression with three distracting pairs before the window relation. Prefer complete candidate explanations with the smallest bound shortfall. The current substring assertions could also match unrelated variables.

- **Medium — retained checks.** The three-residual assertion and named rejections establish the full mask for the emitted sites. Pin the expected 24-site total to catch disappearing obligations. Automate generated-guard and runtime rejection checks for `shorter` and `changed` in ordinary and forced builds. The preliminary C trial is encouraging.

- **Low — producer cost.** Direct-first search, multiplier reuse and checked RHS filtering address the earlier allocation concern. Each attempt can still scan 256 premises and repeatedly sum the substitution prefix. Measure adversarial misses and separate producer time from Lean replay.

**Soundness.** No new defect evident. Original premise indices, checked arithmetic, exact local verification and independent Lean replay preserve the trust boundary. The revised overflow test supplies the correct opposing bound. The reported approval gains resolve the motivating proof failure.

**Rust baseline.** Historical integrated medians remain 3.9–14% slower than Rust. Identical archives support an ergonomics improvement without establishing a runtime gain. Rerun all four window/import combinations against matched and shipping Rust, recording paired uncertainty and memory. Keep Rust in production.

Packet-only review. Final CLI results remain unverified.
