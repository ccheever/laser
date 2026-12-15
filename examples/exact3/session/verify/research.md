# Session verification experiment

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Interop, Verification
**Author:** Codex
**Date:** 2026-12-15

Local companion to LLP 0042. The lane permits no reviewers or remote commands.
Astra 6.3, Fable and Neon have open seats.

## Canonical projection

The primary section workload is appending a present 33-byte provider key and
hashing a 4096-byte core, 4096 projections per batch. Include input allocation,
adapter and output disposal on both sides. Compare optimized shipping Rust
with release K, alternating order after warmup for 21 pairs. A second Rust run
estimates noise. Report the median paired percentage change and a distribution
free interval from order statistics 6 and 16. Keep Rust on any unresolved
result and until a full walk also clears the performance gate.

[observed] The initial median time difference was +53.9% on this shared
machine (interval +34.0 to +69.8%). The repeated Rust control moved −2.0%.
This is section evidence only. Both sides start with a 4096-byte vector and
grow to a capacity of 8192 for 4138 useful bytes. K initializes the entire
suffix loan and uses stack storage in the shared digest. Rust may select
hardware SHA instructions. Neither CPU dispatch nor an isolated adapter cost
has been established. Measure them before attributing the difference.

[observed] A mutation writing seven length bytes survived zero-filled loans.
Initializing the loan with a nonzero sentinel before copying the core made
the missing high byte visible. All 44 projection mutations were then refused
(oracle/canonical.tsv). K needs an explicit width conversion for the
little-endian shifts. No syntax change is warranted for that conversion.
