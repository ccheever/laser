# Borrowed schedules

## Paired depth scan

The release benchmark times 262,144 selections from 243 five-pass
schedules. It rotates three arms, drops three warmups, keeps 21
triples and compares every digest. K was 4.81% faster (paired median,
bootstrap 95% interval 3.59 to 7.84% faster) than the source expression
on minimal schedule records. It was 18.58% slower (10.99 to 19.62%
slower) than optimized Rust given the same byte flags. This is a
kernel comparison. Packing the flags and resolving names are outside
the timed loop. The original loop needs no temporary array, the two
flat versions read five additional bytes per schedule, and none of
the measured loops allocate. The integration has 32 bytes of stack
scratch and falls back to a heap vector for larger schedules. Retain
shipping Rust.

## RFC candidate for bounded integer expressions

The portable verifier rejected indexing by i % 2 and adding two
zero-extended u32 values. An explicit guard and a documented
wrapping addition resolve these cases. The guard is unreachable.
Track modulo ranges for nonzero constants and widened operands
through expressions. Verify both targets keep the bounds proof,
reject a zero divisor and preserve wrapping only where requested.
The next comparison should also test two cursors over the same
attachment table, with no copied flags or escaped borrows. Astra
6.3, Fable and Neon remain open under the lane rules.

## Linux baseline and exact placements

For the same scan on compiler 3214567e, [paired.csv](paired.csv) gives
a median 8.84% cost over Rust (bootstrap interval 6.25% to 10.99%) and
27.39% over flat Rust (26.19% to 29.04%). No heap work in the timed
loops. The earlier macOS [evidence](oracle/prior.json) predates the
new placement operations. No cross-host speed conclusion follows.

A seeded set of 25 real Placed values includes both signs of zero,
noncanonical NaNs, signed extremes and arbitrary packed colour channels.
Each checks construction and two intermediate edits. Using the raw words
through the ABI avoids a float conversion changing a payload. K now owns
those row values, while the result vector and dynamic placements still
belong to Rust. The rectangle stores edges even where the shared fields
are named width and height. The old three-configuration and wasm replay
grew to 31 tests and all 28 seeded faults failed on wasm.

## Colour history

The private Rust check is compiled from frame/plan.rs with small pass
and batch loans. 384 deterministic five-pass schedules exercise an
absent target, a declared but unwritten colour, a clear or a primitive,
overwriting the same name and reading multiple names in order. K and
Rust agreed on the pass and index of the first refused read. K owns
the arena and drops it on every exit. A one-byte budget exercises a
refused allocation without publishing the failing pass. Three tests
also exercise binding, pipeline and clear decisions and malformed
loans. This brings replay to 38 three-arm and wasm tests. The row
transport and name intern table add allocations outside the earlier
depth benchmark. No full-frame timing improvement is inferred.

## Report cursor

A four-word continuation holds producer, scope, pass and request. The
adapter answers a store query, counts a requested pass or lends the
producer its projection sink. K selects the next request, charges the
completed count once, and publishes only the resulting totals. The
unpublished report is local to the call, so unwinding a callback drops
the candidate. Rust still owns the variable-size output vectors.

The scope loop extracted from Rust supplies order and totals for 256
two-producer inputs, varying two scopes, empty notifications, zero
through three passes and a clear-only pass. The 42 replays agree on
all three configurations and wasm. Private tests check malformed
requests, stale positions and overflow. Cost outside the depth benchmark
includes an ABI crossing per requested pass and 16 bytes of cursor.

## Admission and device bytes

The renderer now supplies the lifetime comparison and selected seat
fields. K decides refusal order, including multiple simultaneous errors.
256 combinations cover stale worlds, unread views, absent cameras and
empty surfaces. The frame uses the shared writer in one-command windows
and the actual checked batch range for each plan. An independent native
library in scratch uses the lead's writer and pass contracts. Shared
dependencies come from the production join and its vendored sources.
There is no new external crate or local math substitute.

K writes all 336 base bytes, preserving matrix payloads and zeroing
unused slots. The 20 comparisons vary matrix count, the two-matrix
fault, sizes and raw words. There are up to 64 additional u32 words
of through-matrix scratch. The release [rerun](paired-final.csv)
of the depth loop had matching digests in all 21 triples. K took
4.75% longer than the source expression (95% interval 3.13 to 5.17%)
and 27.57% longer than flat Rust (27.03 to 28.37%). Shared CPU load
and staging costs limit this comparison.

The private expression tests compile extracts of pinned Rust with
small stand-ins for loans. The generated inputs supplement the direct
crate calls. They cannot establish equality of entire frames or callback
effects. The unchanged native tests supply the real scenes and observe
the exported calls. See [the report](REPORT.md) for missing readbacks.

## Whole-process baseline

Build the stock executable from the pinned game workspace with
`cargo test --offline --locked --release -p exact-game-render-core --test measure --no-run`.
After the group check, use the executable named in its release
measure.log for the other arm. Run `python3 oracle/baseline.py STOCK JOINED`
with those two executable paths. Each fresh process runs both ignored
workloads once, one test thread at a time, in stock, joined, joined,
stock order. The joined arm includes all groups and ABI tracing support.
GNU time reports the peak resident set of the process in KiB.

| Executable | Peak KiB | Wall seconds | 64k key cell, steady frame µs |
|---|---|---|---|
| Rust | 338296, 339188 | 4.57, 4.71 | 24.908, 26.840 |
| Joined | 348184, 348576 | 4.09, 4.07 | 79.119, 66.290 |

[Raw output](oracle/memory.json) includes the other cells and binary
hashes. The joined arm used more memory and took longer in this cell.
Both missed the 17.5 µs target. Two runs per arm on a loaded host
cannot establish a whole-process speedup. The total includes setup,
other cells and variable sampling. The dynamic adapter stages name,
batch and colour vectors and copies fields at ABI boundaries. An
owner that lends checked ranges directly would remove some staging.
No cost can be attributed solely to the frame changes here.

## Mutation findings

The maximum u32 pass count exposed a real gap in the first sweep.
The new boundary replay starts the last pass directly and rejects
the off-by-one limit. The current sweep covers nine files with
at most 40 changes each. All three survivors are equivalent under
the adjacent guards, as detailed in mutation-survivors.tsv. The
verification step checks compiler, source, shared schema, input,
driver and result hashes. A bounded sweep leaves untried mutations.
