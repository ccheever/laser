# LLP 0050.001.008, One contract through linking — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/layoutcode184.txt, SHA-256 8e5a81e05737a2f5dbd3c32074a3a62d89f48a06e8d5c275416355e47262c1d0

**Findings**

- **High — Dormant proof obligations can disappear.** `Plan::obligations` discards every alternative’s `Effects`, including `needs_scalar_proof`. With symbolic analysis enabled, an alternative requiring subsequent scalar replay can pass inspection without that replay. Either reject unresolved alternatives or explicitly report their outstanding obligations. Keep implementation evidence exclusive to the actual selection.
- **Medium — Misspelled `else` silently changes execution.** `suites` treats `esle:` as an omitted else. `prepare` then accepts it as an ordinary label and emits its indented instructions unconditionally. A misplaced pointer adjustment can consequently survive both frame checks. Diagnose suspicious labels at conditional indentation and add a regression.
- **Medium — The eight-variant test is circular.** JSON computes `1 << choices.len()` independently of completed checks. The test would still pass if inspection stopped after four variants. Construct a failure reachable exclusively under mask seven. Also test a dormant expansion exceeding 4,096 words through alignment.
- **Test discrepancy.** The supplied machine places the guard on line 19, whereas the pair regression expects lines 7 and 9. Verify the actual fixture and ensure `ready()` did not skip coverage.

**Performance**

No timing establishes Rust parity. Experiment with two fixed-offset stores and one cursor increment per pair, preserving validation before each store and partial-failure behavior. Measure paired timings, memory, and integrated consumption against equivalent optimized Rust. Keep production Rust unchanged.
