# Sources in the Apple tool

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Interop, Verification
**Author:** Codex
**Date:** 2026-12-15

## Study design

The foundation is LLP 0011.000. Current work follows LLP 0042#how-the-work-is-organized,
LLP 0041#parallel-handoff and LLP 0041.004#one-decision-before-verification.
Use u32 handles for the pinned static headers. Check both strings, since a
correct tag alone cannot detect a swapped catalogue entry.

Primary microbenchmarks are selection over the 64 six-flag combinations,
image event selection over projected plan rows and vector recipe generation
for both targets. Alternate order on identical inputs, keep outputs observable,
retain raw pairs and measure a repeated Rust control. Use the median paired
relative cost and a bootstrap interval. Require an upper 95% bound at or
below zero on each primary workload and an integrated comparison before
considering adoption. Record output storage and process peak memory separately.
Keep shipping Rust while parity is unresolved. This lane excludes independent
reviews. Astra, Fable and Neon seats remain open.
