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
