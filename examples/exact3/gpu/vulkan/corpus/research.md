# Vulkan corpus replay

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Interop, Verification
**Author:** Codex
**Date:** 2026-12-15

## Comparison plan

[observed] The starting harness drives only native classification on seeds
0 through 127. The source of the work decision is encode.rs and the borrowed
refusal comes from ffi/borrowed.rs. PLAN.md assigns both to commands.

[inferred] Measure classification of whole generated frames, separately
from conversion of the typed command stream. Compare the same four outputs
on identical frames. Alternate paired runs of optimized Rust and K with
Rust repeats for noise. Report median and range of paired ratios and storage
bytes. Require a consistent win beyond control variation and integrated
device evidence before considering adoption. Keep shipping Rust throughout.

## Initial slice

[observed] Four batches passed on all three arms for 447 frames, with
the classifier bypass rejected. The 12 samples in bench.json time 128
passes over these frames. Columns in nanoseconds are optimized Rust,
prepacked K, K including projection, then Rust control. The typed command
slices occupy 1,719,296 bytes and prepacked loans add 336,672 bytes.
Neither includes pointed-to descriptors or upload data. Timed projection
allocates a fresh loan per frame. The K classifier itself only edits the
borrowed result prefix. Even prepacked K was slower in every pair.
The Rust implementation can stop early. K scans all tags. No adoption.
[inferred] Slices with take_mut let one test buffer serve many sizes.
No syntax change is indicated. Check the full fixtures before optimizing.
