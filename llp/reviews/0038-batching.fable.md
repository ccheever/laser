# LLP 0038, Batching short sequences — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Batching.VdUY0a/panel/batching.txt, SHA-256 7d264e94f0baf338ba758900523ff3c61c3a13d2075bca2efc0c5cb9aaa522a4

**Disposition: revise. Keep it as an experiment, keep shipping Rust, no adoption.** Per-workload parity fails on `short`, and the evidence does not yet isolate what batching itself buys.

**Rust versus K**
- I traced W1–I2 and the credit arithmetic against the shipping resolver by reading. I found no reachable output or credit difference for valid plans.
- "Rejects the whole job" is an `assert!` panic. At that point the plan, `types` and `implicit` are untouched, so falling back would be safe; choose one and document it.
- K masks rather than rejects stray bits (non-header bits 8–28, header bits 26–28 and 30 up), and an empty slice returns 1. `invalid.rs` covers neither.

**Measurements**
- **`short`:** it is slower than ship in both layouts (section +32.8/+28.9) and +5–6% against prior on the default link in three stages (open after relink). Single-run paragraphs are gated out by `ends.len() > 1` with no stated reason, though `short` would drop from four calls to one. Measure without the gate.
- **Attribution:** most of the gain is not batching. On `overrides` section, K is −70.4% against prior but −14.3% against single, so one sequence per call already gives about −65%. Scheduled is 0/12 against single. Missing arms are prior with scratch reuse only, and a Rust-native short path with no pack or copy.
- **Aligned and abi:** all-open cannot establish parity. Gather, pack and decode are identical across arms and may dominate. Add a kernel-only benchmark on captured buffers.
- **Ship:** its deltas are cumulative. `deep` full is −42.6% while this stage is about 9 of 172 µs and prior is open. Ship also allocates per sequence, so it is a weak baseline. The 2,048 versus 1,056-byte future is unexplained.

**Consequential gaps**
- **Almost-eligible input:** every bracket-bearing benchmark is single-run, so none exercises a failed batch. Isolates containing brackets, or multi-run sequences just over 64 cells, pack up to 64 cells per attempt (23 scheduled), then repack in the fallback, uncharged. Poll equality cannot see this, and tail floors of 5–333% cannot either. Add those inputs and a deterministic per-poll operation count.
- **Scheduled calls:** `calls.csv` is synchronous only. Scheduled batch sizes and call counts are unreported.
- **Tests not shown:** restarts outside L/R/AL followed by batching, and a pin that every bracket character is ON, which eligibility depends on.

**Faster K, same guarantees**
- Pass the credit budget in; K stops at the last sequence that fits and returns count and paid. That needs only linear comparisons and replaces the ×11 reservation. By my count 10 per cell already suffices, since extras are at most length plus one.
- Add a singleton fast path (96 of 97 sequences in `chain`).
- Reuse the packed scratch in the general path, removing the repack and the remaining per-sequence allocation.
- Carry a bracket bit from grouping so ineligible sequences are refused before packing.

**Authoring**
- The zero sentinel forces the "one plus" offset and `BATCH_LIMIT`. A status-and-count record would read better, and `c|256` and `c|512` should be named.
- Roughly ten hand-written `i>=cells.len` guards sit inside loops already bounded by `end<=cells.len`. They exist in both builds, so neither the forced arm nor the 354 figure measures them. Use this as the checker reproducer.
- Moving the 6n charge to the host leaves it unproved. State what the 15 postconditions cover, and ideally export output-class and delta bounds so the host asserts become redundant.
- I agree no new syntax is needed.
