# LLP 0048.002, Frozen machine authors — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rowscheck101.txt, SHA-256 08d8d444e53baf1949738b7fc8bd46eb5de48954f72eb4544b5c62147533c620

**No new solver correctness blocker found in the supplied code.** The sparse skip preserves the reverse-pass invariant. After a skipped row, the carried value can be stale, but another linear row also skips, and every irregular row reloads its successors. The first pass never skips.

### Measurement blockers

- **Sparse results lack attribution.** Both experiments emit identical comparison names. In `adjacent_skip`, `rows_old` changes from the original incumbent to the dense adjacent solver. Bind each CSV and memory report to its candidate and control image hashes, compiler revision, and build flags. The supplied timing table alone cannot establish which experiment ran.
- **Optimized Rust remains the decisive comparison.** The reported prepared ratios are 1.317–1.336 against capped tuned Rust and 1.366–1.392 against uncapped Rust. Full calls lose 13.4–14.7% against specialized Rust. The gain over `original` establishes no shipping advantage without a shipping-configuration measurement.
- **Placement coverage is limited.** `expert` moves exactly `0xd000`, preserving its low 12 address bits. The two orders therefore leave its instruction alignment unchanged. Report both linked K addresses and test an additional alignment perturbation before attributing a narrow win to scheduling.

### Coverage blocker

`replay_rust` returns early on malformed columns after asserting the expected refusal and unchanged fixture outputs. It never executes the rejecting adapter there. `malformed_columns` covers short whole rows directly, but leaves oversized and non-row-sized columns untested through that adapter. Exercise the actual shared refusal path with both kinds of malformed input.

### How K could beat tuned Rust

Specialize the first pass. The existing clean scan already accumulates all uses. With zero scratch, that reduction exactly determines whether the first pass changes anything. Eliminate first-pass old-after loads and XOR reductions.

On subsequent passes, retain after-delta for convergence, but propagate `(new_after XOR old_after) AND NOT uses` for successor dirtiness. This can terminate propagation earlier than tuned Rust while preserving both columns and every prefix. Suppress unchanged stores, then recheck actual step charges and benchmark both boundaries independently.
