# LLP 0048.002, Frozen machine authors — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rowscode101.txt, SHA-256 91cea5664af07892bc690400fa214536c2981d527962f86092736ff429fedfc5

## Independent review

**Two blockers for interpreting the comparison.**

1. **The capped Rust control includes an additional admission calculation.** `adjacent_pairs.rs::alternate` calls `price(&g, limit, 2).0`. Despite discarding the cost, Rust must evaluate the final `u128` charge and assertion. K’s `affordable` selects a cap, then the adapter checks the actual body’s demand. These are different admission mechanisms. The historical Rust assertion can also reject otherwise admissible workloads. Separate cap selection from charge verification, inspect optimized code, and retain the uncapped control.

2. **Real-prefix coverage omits the incumbent rescan.** `authored_pairs.rs::verify` exercises `call::<0>` through `call::<5>`, but none invokes `rescan_compact`. That route runs only on replay fixtures. Add it to every real prefix and full-result check. Verify observed route identities for both rescans as well as both direct entries. Otherwise equal outputs can conceal incorrect routing.

## Additional concerns

- `replay_rust` handles malformed column lengths by asserting the expected refusal and returning. This checks fixture consistency without executing a Rust refusal implementation. Report the distinction and exercise the actual adapter.
- The placement checks added in `alternatives.py` cover incumbent machine symbols. Establish that the optimized Rust hot loops also move meaningfully between orders. Changed absolute addresses alone can preserve identical alignment.
- `live_original` measures a rebuild. Establish shipping performance separately using the actual release configuration, optimization settings, allocator and native result boundary. Include allocation counts and peak memory. The prepared scratch allocations occur before memory recording.

## How K could win

The main opportunity is avoiding work on stable linear runs. The new K body still loads definitions and uses and writes both columns on every visited row. Rust already skips unchanged fallthrough rows.

For a subsequent experiment, classify the row before loading side columns. Carry whether the successor’s **incoming** changed. Skip an adjacent, single-successor, handler-free row when that flag is clear. Compute incoming change as `(new_after XOR old_after) AND NOT uses`, while independently retaining after-change for convergence and committing changed after values. Preserve general gathers for exceptional and self-edges.

Specialize the first pass using verified clean scratch to eliminate old-after loads and XORs. Recheck every prefix, dirty refusal, ownership, linked words and body-specific credits.

I found no definite arithmetic error in the supplied K loop or tuned Rust recurrence. This is a static packet review. No timings, admission results or shipping parity are established.
