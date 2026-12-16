# Core tools research

## Context

The scope is the seven Tools rows of the Core plan. LLP 0041 §Parallel
handoff and LLP 0041.004 §Conversions govern the join and fixed widths.
LLP 0037 §Results and decisions motivates checking both bytes and lengths.
The directory and layout graph examples separate reservation and publication.
Here the caller discards an unpublished pair on failure. No shared layout
change or language proposal so far.

## Clipping

The shared Data primitives and text provide UTF-8 validation and copy.
K computes the common boundary, backs up over continuation bytes, and
clips each side separately. The harness compares every byte with Rust,
including the 768-byte boundary and an unequal pair of four-byte scalars.
The Rust inputs come from content_difference, row presence diagnostics
and the shallow comparison, augmented by generated text. No save replay
claim at this checkpoint.

Measure a pair with a long common prefix, alternating the order of
optimized Rust and native K batches. Retain raw times and maximum RSS.
This baseline includes UTF-8 validation and making two owned results.
It cannot establish integrated parity.
