# Hourly replay experiment

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Verification
**Author:** Codex
**Date:** 2026-12-15

[observed] The lane brief confines writing to this group and prohibits
reviewers. Astra 6.3, Fable and Neon seats remain open. See LLP 0042
(scope), LLP 0041 (parallel handoff), LLP 0041.004 (conversions) and
LLP 0037 (writer results). The experiment keeps Rust in place.

## Measurement plan

Compare a 64-row serial prerequisite chain from replay_tests, plus the
same call including marshalling. Compare identical ordered runs, elapsed
seconds and charged probes. Use alternating optimized pairs and Rust
against itself, record raw nanoseconds, memory and the range of paired
ratios. A noisy tie or missing integrated comparison leaves parity open.
