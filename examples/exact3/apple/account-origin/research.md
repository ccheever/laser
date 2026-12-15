# Apple account origin

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Interop, Exact3
**Author:** Codex
**Date:** 2026-12-15

## Deadlines

[observed] The lifecycle idle law uses the maximum u64 for no pump.
With two time samples, K can make the past, equality and absence choices
using a guarded difference. See [wait.lsrk](wait.lsrk) and the
[oracle](oracle/vectors.rs). The host supplies both directions of the
difference since Rust Instant has no common epoch. Nanoseconds wrap
like the original u128 to u64 cast on a future delay. The K function
has no allocation, and the ABI returns a status independently of the
idle sentinel. See LLP 0041.004, Conversions.

[inferred] Retain portable widths and existing syntax. An ordinary
inlined Rust call may cost less than an ABI crossing and two clock
conversions. Compare at the public API including the conversion.
The repeat control estimates timing variation, without isolating
compiler cost. No language change proposed.

## Review

The assignment prohibits independent reviewers and remote commands.
Astra 6.3, Fable and Neon remain open. All assessments here are the
author's. Shipping Rust stays in place.

[observed] [Initial pairs](oracle/baseline.json), measured on macOS
arm64 with the pins in evidence.json, give 2.35 ns per call for Rust,
8.05 for the adapter and K, 2.30 for Rust repeated. The median paired
ratio is 3.283 (95% percentile bootstrap 2.813–3.491, 10,000 resamples
with seed 417). Control 0.982 (0.932–1.026). Peak RSS 6,586,368 bytes
covers the entire process. Neither wait function allocates. This tests
the shipping function with optimization level 3 in a dev workspace,
without release LTO. The results preclude adoption. No inference about
end-to-end lifecycle time follows. To recompute, capture both streams
of check.sh bench and pass that file to oracle/measure.py.
