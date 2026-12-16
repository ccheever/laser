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

## Catalogue reassessment

[observed] The Rust selector returns one of 32 distinct byte pairs. Comparing
both strings for every input resolves a unique handle. The first replay
approved 3 of 3 production sites and rejected the admission substitution on
32 inputs. The selector is allocation-free. It adds a u32 lookup at the ABI.
Using one pair avoids returning two potentially inconsistent selections.
The scene providers own generation and the adapter only lends constants.
No change to the language is proposed for this section.

[observed] The first paired run (4096 passes over 64 flags per sample)
measured +135.8% for the K ABI relative to optimized
Rust. Combined peak RSS was 3866624 bytes. This loss
includes call and lookup costs. See benchmark.json for raw samples.

## Image hooks reassessment

[observed] The 221-case run includes the callback fixture, all 92 event
ordinals, kind collisions, style boundaries, the real application plans,
all callback emissions and both path sequences. The handler scan and
two-flag selection allocate nothing after projection. A short destination
preserves every byte. The 33-byte node and 12-byte binding layouts agree
with selection. The overlay projects these on each call, which can dominate
the work for a small plan. The first apple-images event trial measured
−61.4% against the Rust source with existing columns, excluding projection.
The Rust iterator uses dev-built dependencies. This cannot establish
integrated parity. The record and scalar handoff needed no language change.
