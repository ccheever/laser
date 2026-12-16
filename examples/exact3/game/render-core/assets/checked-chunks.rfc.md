# Checked chunks for index packing

**Type:** RFC
**Status:** Draft
**Systems:** Language, Verification, Exact3
**Author:** Codex
**Date:** 2026-12-16

[observed] In [the paired packing trial](research.md#paired-measurements-at-3214567e)
the specialized Rust loop selected the stride once and wrote checked
chunks. Its median time was 0.239 ms against 5.317 ms for the K loop.
Code generation, binding and loop structure all differ. These times
alone cannot identify how much each range check costs.

## Experiment

[inferred] Try specialization in ordinary K first. Split the stride
before the loop and inspect the remaining checks. Then try a mutable
chunk iterator over an exclusive byte slice with a constant positive
width. Check the requested count against length divided by width
before the first write. Return refusal on insufficient capacity.
Lend exactly one chunk at a time and keep the tail untouched. No
escaping a chunk, concurrent loan of the same root or assumption
about pointer alignment. Preserve little-endian stores and validate
the maximum index before narrowing.

Compare the original, the split K loops, checked chunks and both
Rust controls with the same digests. Exercise empty, odd offset,
partial tail, exact capacity, 65535, 65536 and widening. Reject a
duplicate edit loan and a saved chunk. Check Pilot, native, Wasm
and residual sites. Repeat paired kernel and full frame measurements.
Prefer ordinary K if specialization alone closes the gap. Keep Rust
until each workload independently clears the adoption rule.
