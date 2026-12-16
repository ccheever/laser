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
the classifier bypass rejected. The 12 samples in the initial bench.json (2fa8fd0ea6) time 128
passes over these frames. Columns in nanoseconds are optimized Rust,
prepacked K, K including projection, then Rust control. The typed command
slices occupy 1,719,296 bytes and prepacked loans add 336,672 bytes.
Neither includes pointed-to descriptors or upload data. Timed projection
allocates a fresh loan per frame. The K classifier itself only edits the
borrowed result prefix. Even prepacked K was slower in every pair.
The Rust implementation can stop early. K scans all tags. No adoption.
[inferred] Slices with take_mut let one test buffer serve many sizes.
No syntax change is indicated. Check the full fixtures before optimizing.

## Whole frames and queue prefixes

[observed] All 4,096 campaign seeds plus the handle boundary passed device
validation with shader keys. All 37 cases passed as source and keyed frames.
The intermediate 73 batches at 8a36a55ece compare 6,124 distinct classifier inputs and 781 queue
inputs across three arms and wasm32. Native validation uses device's own
word storage and checks refusal text, index, rollback and commit. A retry
on storage exhaustion lends a larger buffer. The peak loan was 64 MiB.
Projection keeps repeated writes intact via run-length coding. The K
replay expands them before calling commands. Synthetic status sequences
reach hold, error, retry, retirement and repeated publication attempts.
[observed] A first combined run captured queue rows that the earlier
classifier-only reader rejected. The reader now distinguishes the two queue
calls and compares every word. Adding the ring fixture initially failed
with E0463. Cargo JSON provided the path for the transitive fixture import.
[inferred] Most of the first run was test I/O. Formatting each integer
straight to a file costs many writes. Buffering the rows coincided with a
drop from 377 s to 80 s despite more tests. The inputs also changed, so this
is not a paired speed comparison. No K language change follows.

## Follow-up measurement rule

[inferred] Keep the same frame set and checks. Add an arm that refills
one preallocated maximum-size buffer each call. This isolates the cost of
fresh allocations without changing the classifier or skipping conversion.
Rotate forward and reverse order over twelve pairs. Divide each K time by
the first Rust time in that pair. Report median and full range, including
the Rust repeat ratio. The loan size excludes allocator bookkeeping.

## Shader keys and combined results

[observed] The K manifest provider hashed 26 distinct inputs, including
empty text. Its 32-byte answers matched Rust. The expanded run checked
the source and rewritten forms of every generated sequence, preserving
each wire footer and Rust validation result. The queue adapter fed K's
ordered prefixes into corpus::Order. The complete results and negative
controls are in evidence.json and oracle/mutations.json. Rust owns the
generators, simulated observations, expected answers and host memory.
No result implies a working shader bake or an executing Vulkan queue.

[observed] The four-column baseline remains in commit 2fa8fd0ea6.
In the five-column follow-up at bcfb4fad0e the median time ratios to
Rust were 2.34 prepacked, 3.96 with a new loan and 3.52 with reuse.
The observed ranges were 0.38–4.98, 0.98–5.58 and 1.55–7.00. Even
the Rust repeat ranged from 0.15 to 1.29. Reuse needed one 2,672-byte
buffer. Prepacking all 447 frames required 336,672 additional bytes.
These are slice payload sizes. The resident process also contains the
Rust frames, descriptors and upload data. No standalone equivalence to
typed Rust or full-device parity follows from the projection times.

[inferred] Keep the typed Rust path. Profile traversal and packing together
once queue integration is available. Keep K unchanged. Hash provider
staging required only its status constants and the write helper, with the
existing fixed-width slice ABI. No sub-RFC is proposed. This is the
author's assessment. The brief barred reviewers and remote calls. Astra
6.3, Fable and Neon seats remained open.

## Reproducibility

[observed] With RUST_TREE unset, ./check.sh replay
rebuilt the same K module under Lean. It read the two compressed files and
passed 130 tests per arm and 130 wasm32 tests. The full runner regenerates
both input streams before replaying the saved records. The fixed-vector
mutation key includes the two archives, owner text, generated tests,
checker source and compiler pin. Reused mutation answers do not imply a
rerun of other groups' production sweeps.

[inferred] Synchronous edit loans work for these decisions. A separate
frame reader with access to immutable command rows could eliminate the
second representation needed by the classifier. That is a provider
request already identified in the Vulkan plan. It requires no change to
the language here.

## Pre-audit comparison, 2026-12-16

[observed] The latest [twelve pairs](bench.json) cover the same 447
frames and 128 passes. Each arm consumes all four answers with checked
conversion. Prepacked K took 2.38 times the optimized Rust time at the
median (range 0.89–4.59). Including a fresh conversion took 4.35 times
(1.65–8.88), and reuse took 3.72 times (1.01–8.90). The second Rust
measurement ranged from 0.39 to 2.44 times the first. The typed
commands occupied 1,719,296 bytes. Prepacking added 336,672 bytes,
and one reusable buffer required 2,672 bytes. No device executed.

[observed] The first helper sweep accepted a return of true on a
classifier error. Every packed loan had a length of four plus three
times the command count. A separate comparison function now receives
short and misaligned loans too. Their zero words would match the
supplied zero answers if the function ignored the refusal. All 40
mutants failed, including that return change.

[inferred] Keep shipping Rust. The high variability prevents attributing
a precise cost to the ABI, and the conversion results leave a substantial
gap. No integrated claim is possible until submit, poll and the physical
adapter are available. These test changes need no new language feature.
