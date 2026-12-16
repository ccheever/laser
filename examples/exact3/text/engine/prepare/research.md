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

## Scheduled calls and sharing

[observed] The poll slice passed 454 vectors, nine tests per arm and
Wasm, 17 mutations and the two default Cargo suites. The release
iterator yields an extra final step only for more than eight pages.
The published shared modules supply the FIFO, shape wait and core
holds for the K lifetime experiment. Their arenas stay inside a call.
The adapter still relies on Items::drop to enqueue actual typed values.
The 21-pair repeat in poll-bench.json gives a 0.971 corpus ratio
(0.858–1.208) and a 1.506 switch ratio (1.501–1.517). These are
synchronous paths. Neither measures scheduled shaper latency.

## Prefix eligibility and rare data

[observed] The K checks separate soft and emergency safety. The vector
harness substitutes field reads in the pinned private expressions to
vary each header condition. The adapter test restores the original
method under each named bypass. The 22 bypasses produced the stock
digest and missed the selected native witness. The first sweep found
11 survivors in 240 faults. New tests cover withdrawal after a full
page, invalid holds and tickets, trim guards, duplicate completion and
unknown events. The final sweep supersedes these exploratory counts.

[observed] In analysis-bench.json the filter workload now includes
both an offer read and a width write through the ABI. The median ratio
rose to 2.240 (2.227–2.255). Corpus preparation measured 0.864
(0.773–0.984) with wide Rust repeat variation (0.909–1.147).
[inferred] The scalar boundary is a likely cost. Profile the joined K
caller separately. This experiment cannot support adoption.

## Run projection

[observed] The previous Rust loops kept a running cell index for
the next run and a separate glyph index that moved left for RTL.
The K cursor counts leading bytes before the requested offset on
the already validated Flow loan. It can move either way and never
stores the loan. A failed lookup leaves the pen and advances alone.
Shape input validation stays upstream. No libm calls are introduced.

[observed] The 192 projection vectors include interior byte positions.
The generated test compares 1,048,576 span requests and as many glyph
updates with Flow::index across 4,096 seeded paragraphs. The stock
and adapted traces agree, including the saturated byte estimate and
header flags for the footprint corpus. In bench.json the corpus
K/Rust ratio is 0.977 (0.797–1.111). Switches cost 2.267 times Rust
(2.259–2.281). Median times include the Rust runtime bridge.
