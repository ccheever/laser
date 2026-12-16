# LLP 0036 and 0036.006, scheduled graphemes — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0036.006.
**Input:** Laser-Steps.5iDB7M/panel/schedule.txt, SHA-256 b6079b5e49c0cf564208b4406bcaac3ca41301cca07f3301702cfbdb72527e66

**Continue both experiments. Keep production Rust and defer compiler adoption.**

### Correctness and ownership

- **Public equality regression.** `GraphemeState` now derives equality over `History.boundary`. After `"a"` and `"\u{600}a"`, Rust reaches identical states, while K retains different last boundary decisions. Separate the transition result from persistent history or implement equivalent equality. Add differential equality tests.
- The carry arithmetic looks sound for valid inputs. Cancellation tests establish residual budgets, but cannot detect processing the crossing scalar before suspension. Instrument consumed positions at every checkpoint and verify cancellation releases storage.
- The exclusive synchronous loan is convincing. Clarify that refusal can dirty output and that success validates only the consumed prefix. Test malformed input immediately beyond quota, retry after refusal and overflow after partial writes.
- The large-input fallback now reenters K through `boundary_steps`. Document this change and measure the potentially substantial byte-sized reservation when the scalar hint is zero.

### Ergonomics and performance

Rename `next` to `bytes_consumed`. Consider letting Rust append the terminal endpoint once after exhaustion. That removes lookahead, simplifies empty input and permits exact quota-sized output loans. No scheduling syntax is warranted.

Prioritize a checked ASCII chunk writer with range fills and one carried CR bit. Preserve precharging and validate each chunk before publication. Then measure checked spare-capacity publication separately from decoding and transition costs.

The validating Rust control is useful, but add fused Rust using `char_indices` and a matched batched Rust implementation. Measure scalar API throughput, all four consumers, cancellation latency and peak retained capacity. Fifteen overlapping rounds cannot establish parity.

### 0036.006

The revised syntax-free experiment is reasonable. The three-or-four-root rule fits this example unusually closely and moves the performance cliff to the fifth caller. Compare a total expansion budget and loop-site-only hints. Count non-loop edges explicitly and test repeated callers, near misses and unrelated qualifying kernels. Retain the earlier quantitative gates, full reachable stack accounting, independent relinks and four-way ablation. Require repeatable integrated gains before generalizing the selector.
