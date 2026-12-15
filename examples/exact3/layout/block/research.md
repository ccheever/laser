# Block port findings

## Free interval projection

The private index in layout/block/src/bands.rs cannot be called directly
from an external Rust harness. The harness links exact-layout-block, compiles
the pinned module alongside it with the two parent aliases, and shadows the
fixture's receiver with a recorder. All fixture assertions still run. The
oracle calls the original implementation for the answers. See
[the vectors](oracle/vectors.txt) and [evidence](evidence.json).
The six stock sequences contribute 315 queries. Five additional sequences
include invalid areas, saturation, duplicate bottoms, reversed intervals,
two directions and random signed words from seed 0x36781234.

The initial projection consumed Rust edges. All 865 results matched on three
arms and all four point mutations failed. Native64 and wasm32 builds each
approved 69/70 sites including the vendored unit implementation. This tested
no index allocation, promotion or query work. K allocates no memory for the
scalar projection. Timing will cover the complete index.

Direct dependencies are the frozen La and Te schemas, available API core
and the current unit types and arithmetic. Only unit is needed in this slice.
No local stand-in. The stock full workspace command failed offline with
`can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)`.
The workspace projection follows layout/shapes, preserving the release
profile and registry versions, checksums and paths in the selected closure.
The system ar rejected deterministic mode with `ar rcsD failed (exit status: 1)`.
The runner selects the installed llvm-ar inside scratch.

## Measurement rule

Use the named workload **band-index sweep** for the section baseline.
Parse the 11 sessions in oracle/vectors.txt once. Start the timer after
input decoding. Repeat all sessions 64 times, creating fresh indexes,
adding every rectangle, calling edges, free and next_bottom, checking all
answers and releasing each index. Include the generated owner binding
and the return vector on the K side. Run optimized native builds on the
same machine, one warmup per implementation, nine alternating pairs and
three Rust/Rust control pairs. Keep raw elapsed nanoseconds, peak process
RSS and the validated result checksum. Report medians and the range of
paired changes. This is a baseline only. No shipping or parity decision.

## Rectangle index and ownership

The native LbBands owner keeps up to 16 valid projections in a K arena.
At 17 it populates an unpublished sparse segment tree and switches only
after success. Each insertion reserves space for at most one root and
four nodes per split for 32 splits. An explicit 33-entry stack replaces
recursion. At a split only nodes containing a boundary need further
subdivision. The min_bottom and ends_here fields index strict successors
in the same nodes, using (start, end] for bottoms and [start, end) for
coverage. This replaces the Rust BTreeSet. The original layout_graph
and directory examples informed reservation and rollback. No graph,
directory or dependency body was transcribed into the crate.

A band instance owns its two arenas. The generated native session supplies
their lifetime. The adapter converts signed endpoints to options and packs
the free answer in a one-element Rust Vec. It mirrors the promotion flag
only for the untouched Rust unit test. The graph and frame stack are still
Rust. No block scheduling or text claim follows from a passing integration.
The tests simulate storage refusal through small arenas. They check failed
promotion, retry, prior contents after failed growth, invalid tags and owner
isolation. Native and Pilot growth thresholds can differ. The tests require
the same retained answers, without imposing a common allocator threshold.

## Evidence and limits

The recorder wraps the stock private type in a separate workspace. It saves
ordered operations at drop, with empty indexes that performed no operations
omitted. The [binary trace](oracle/stock.bin.xz) is a sequence of little-endian
u32 lengths and sessions. A one-byte operation tag precedes signed 32-bit
fields in [recorder](oracle/trace.rs) order. Regeneration requires identical
bytes. All 10,090 sessions ran, including repeats. The 73,992 operations
comprise 17,215 adds, 44,932 free, 4,837 edges and 7,008 next-bottom calls.
The [extended trace](oracle/vectors.txt) adds the independently harvested
fixture and seeded cases, 250 adds and 865 combined queries. No unique-case
count is inferred by summing these overlapping suites.

All 40 K tests passed under optimized native, forced ASan/UBSan and Pilot.
All 18 seeded mutants compiled and failed tests. Native owner Lean approved
106/127 sites, leaving 21 checked at runtime. Two native consumers imported
LbBandEdges from the same schema. The separate three-module build approved
67/68 sites. Native record-valued calls, owner export and Wasm still need
a join. See [LLP 0040.001.000](../../../../llp/0040.001.000-native-record-imports.rfc.md#schema-only-revision).

The direct Wasm arena build failed with `unknown type name 'LaserArena'`.
An editable i64 slice failed with `read-only variable is not assignable`.
The portable build lends unsigned word buffers, including 8,192 node slots,
to the same K traversal. [Storage specialization](oracle/wasm.py) replaces
the arena operations and passes state explicitly. K handles capacity,
slot assignment and refusal. Binding the loop limit to a local resolved
`portable.function 49 failed Lean cutpoint check`. The first specialization
also rewrote its own capacity check and the first add failed. Now the
rewrite applies only to the native traversal. Release and forced Wasm
each replayed both traces and rejected a short store. Lean approved
173/270 sites on that harness. No growable Wasm owner is claimed.

The integrated adapter replaced the whole bands implementation in scratch.
An early Rust link failed with `E0463: can't find crate for exact_layout_block`
until the generated binding was also on the dependency search path. A first
parity workspace omitted kernel/tables/scale-measured.md. The current copy
includes those tables. Separated target directories avoid artifact reuse.
The default unfiltered native suites passed 192 block, 161 parity, 17 columns
and 66 flex tests, with 21, 39, 5 and 2 ignored respectively. Block made
56,777 query calls, parity 2,883. Neither columns nor flex exercised a
query, so parity supplies the dependent evidence. These are debug Rust
tests linked to the optimized K library. Ignored cases have no credit.

## Additional failure

The extra layout-corpus run reported `320 passed; 2 failed; 128 ignored`
plus two ignored removal tests, with 546,747 adapter queries. The first
comparison build reused the recording workspace's Rust index and produced
the same counts. A clean, isolated rerun of the paragraph module confirmed
the same two failures and identical eight-row diffs with stock Rust and with
the K adapter. Neither failing case called a band query. They are
`paragraph_edges_match_the_browser` and `seeded_block_rule_paragraph_edges`
in controls::paragraph_edges. See [failure output](oracle/corpus-failure.txt).
The expectations are unchanged. This suite provides no passing rung.

## Baseline result

[Samples](oracle/baseline.csv) on Apple arm64 give median 8.247 ms in Rust
and 13.823 ms through K. K took 72.0% longer by the median paired ratio
(range +60.4% to +79.3%). The three Rust control changes ranged from
+0.9% to +14.8%. Median process peak RSS was 2,834,432 bytes for Rust
and 2,818,048 for K. Process RSS includes the driver and allocator. It
cannot isolate arena capacity or establish a memory advantage. Every
answer was checked. An initial XOR checksum cancelled over 64 repetitions,
so the retained run uses a multiplicative accumulator as a second check.
The timing includes boundary conversion, storage and cleanup. The shared
host and small sample preclude attributing the difference to one operation.
There is no integrated performance claim. Keep shipping Rust.
