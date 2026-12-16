# Paragraph preparation study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Verification
**Author:** Codex
**Date:** 2026-12-15

## Measurement plan

Use filter switches over a shared core and the complete prepared footprint
corpus as workloads. Compare optimized Rust with the integrated K path.
Alternate order, keep raw pairs and a Rust repeat as noise control.
Report median paired time ratios with 95% bootstrap intervals. Require
an upper bound below one on both and no memory or correctness regression
before proposing replacement. Preserve shipping Rust in this experiment.

## Checked offset and view changes

[observed] The first slice passed 324 Rust vectors, five tests in each
arm and Wasm, 15 seeded faults, the 81 engine and three balance cases.
The default suites never called set_filter. A supplemental matched trace
now compares the same 166 API cases through the binding. The u64
offset check precedes narrowing. A value beyond u32 signals refusal
and the host recreates the original panic. This makes the error visible
without a K trap.

[observed] See first-bench.json. The 21 pairs gave a median switch
ratio of 1.514 (1.496–1.535). The corpus ratio of 0.693 (0.521–0.968)
also had a low Rust repeat ratio of 0.807. Scheduling noise on this
shared machine rules out a speed claim. Both paths held 2,457,061
Rust heap bytes for 271 paragraphs in the final sample. Switching
retained no additional bytes. The kernels use stack arguments.
