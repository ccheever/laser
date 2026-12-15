## Part identifiers

The 15 ordered cells from the Rust fixture, its two round-trip extras, 24 seeded pairs and three indices exercise the signed bias and inverse. Comparison to every Rust key implies the same ordering. The ABI carries signed coordinate bits in u32. No heap storage or persistent state is needed. Native and Wasm outputs match. See evidence.json for checks and oracle/bench.txt for alternating 100,000-cell release timings including the FFI boundary and combined process memory. No parity claim.

Cargo placed dependency artifacts under per-package build directories. Adding those directories to rustc resolved E0463. The default Apple SDK had an unknown TAPI target for ld64.lld. Selecting the installed 26.5 SDK resolved it without a compiler change.

The first overlay selected exact-game-bits because a loop variable shadowed the crate name. After correcting the harness, the collision suite passed. The first dependent run passed the four allocations tests and 57 of 58 suite tests. Its registration check stopped with `error: Bun 1.4.2 is older than the pinned Bun 1.4.5`. Installation is outside this lane. Use exact-game-rigid-source for integration. It directly uses Part for tile and heightfield cells.

## Narrow phase and placement

Each pair call borrows two 17-word geometry rows, a three-word motion and eight result slots. K owns validation, normalized placement, box and capsule bounds, padding for the spatial index, witness selection including triangle edges, minimum penetration axis, sweep progress, exactness and exhaustion. Face and edge order are observable at equal distances. The eight interval breaks for segment versus box stay on the stack. Both triangle/triangle entry paths return 318 before access. Nested floating rows stay in a fixed join. At this checkpoint the Rust facet trait and ray postprocessing were still present. The later ray pass removes both. No host callback inside geometric search.

The original 89-vector suite missed a seeded negative next-up rounding fault. The private above and below functions are now extracted verbatim from wide.rs for sixteen independent checks. All 105 vectors pass on three arms and Wasm and all eight mutations fail. The unchanged collision and Rigid Source suites pass with the adapter. These results do not imply independent vector coverage of all the randomized worlds.

## Order and failures

Filter and hit cases cover sensors, exclusions, unlayered entries, signed
zero, NaN and ties. The first part-order mutation survived because only
Some versus None was exercised. Both directions are now retained. K sorts
contact words stably by insertion and validates the stored order, using an
extra transport allocation and quadratic time versus shared_sort_by.
The first delivery build stopped at E0277 in delivery_refusals.rs:200.
The erased dyn Facets made Placed fail RefUnwindSafe. The overlay now
uses the only actual marker, Triangles, since K dispatches all pair tests.
No test bytes or catch_unwind bounds changed. Both opt-in tests also run.

## Heightfields and revisions

K uses closed intervals before saturating to i32 and returns the requested
cell range. Four ordered callback results yield each pair of triangles.
The audit stores the last ordinal instead of a 2^64 count. It sends at most
4096 coordinate requests at a time, digests canonical sample bits through
the game/data Sip implementation and returns a window slot and next index.
The original one-window, extreme grid, zero/NaN and opt-in runs passed.
The release harness exercises the source's real callback order and changes
API. Debug-only audit traces are integrated, with the Sip digest separately
compared to Hasher. The 170 vectors include a real World spawn, mask change,
repeat and removal. The Rust overlay still owns leases, mark collection,
world mutation, source invocation, callback array
storage, query batching and debug work counters.


## Ray and facet integration

The current overlay removes the old near implementations, keeping the
constructor tags in Rust. K supplies facet equality and Debug bytes. K now handles ray validation, the
zero-distance inside override, swept bounds and narrowing to Touch.
The first removal also lost the path attribute registering triangles.rs.
That run passed only 90 default tests. Restoring the original registration
and checking the original pass and ignore counts recovered 91. The three
quaternion-only fallback fixture values are now harvested for direct replay.

## Delivery bytes

The oracle extracts every literal Refusal fixture, the original encoder,
zeroing helper and wire verdict from delivery_refusals.rs. It flattens
typed argument records in preorder while preserving float bits. K writes
the wire representation with the game/data refusal and codec helpers.
The K vectors include expected receipts, absent and zeroed receipts, and a
nested shape fragment. The host still raises and catches the actual Rust
panic. The oracle classifies Any in Rust and replays absent, shared and wrong-type tags with the receipt bytes in K.
The receipt writer itself has rung 2 evidence. The file's integrated
rung covers the K decisions reached by the four steering or five collision
delivery tests. There is no cross-language unwind claim.

## Final integration

The closed triangle marker uses a tag. The wide ABI covers all vector operations, including nonfinite extrema and all-NaN normalization. The private bounded lists specialize to eight scalar cuts or streamed axes. K requests the four ordered samples, computes source hit outcomes, handles version checks, sorts dirty indices and builds stable hit permutations. Rust supplies callbacks, Reader migration, typed debug operands, World and spatial access, work cells and retained result buffers. No replacement World is simulated.

The mixed tests passed 91 local, 116 Rigid Source, two opt-in runs and five delivery tests. The two default local ignores are the runs exercised separately.

The checks scan joined declarations and calls, literal byte comparisons, integer slices and fixed local arrays. Floating-point arithmetic was reviewed separately. Both K targets also built with the Rust source path absent. The shared input is provider revision ff3c572c6. The module list names the exact files used. Snapshot 002 and the provider files are copied unchanged where used. There is no local game engine substitute.

## Compiler and mutation audit

The new private Rust oracle calls the original wide and near modules. Comparing the full witness bits exposed four signed-zero mismatches in an early 314-test run. K now selects the appropriate zero sign on min and max ties. New cases cover both operand orders, endpoint cuts, parallel edges, box interiors, triangle regions, cast normals and exact tolerance boundaries. K assembles 18 refusal and fragment templates from host-formatted values. The reference checks both argument order and Debug versus Display on distinct sentinels. Direct source and triangle panics and the typed panic payload remain with Rust.

## Checkout audit

The check ran from a Git archive on macOS arm64 using Laser 378c10b8 and rustc 1.100.1 (20ddd0171 2026-11-25). Scratch contains the overlay and all generated outputs. The native and Wasm builds used the same joined K inputs with the Rust tree unset. Linux x86-64 was unavailable for execution. A separate native run with entry counters added to a scratch copy of the generated C reached all 121 package implementation functions through the vector and private test suite. Entry counts show reachability only.

The [sample log](oracle/kmutate.tsv) covers 40 seeded faults in each of 10 implementation files. Of 400 changes, the initial replay refused 315. Follow-up cases caught 77 more, including 7 with a runtime refusal or trap in the changed program. The other 8 have [equivalence arguments](mutation-survivors.tsv). For follow-up verification we ran separate Wasm entry points for the affected private tests with each changed function and its callers isolated by renaming. Each of the 77 changes was also rejected individually by the full Wasm replay in a fresh package copy. The fixed mutation suite runs independently in the ordinary check.

## Final measurements

All 344 Rust vectors and 24 private tests passed on optimized native, sanitizer, Pilot and Wasm. All 53 fixed mutations were detected. Lean approved 1059 of 1449 sites per target under entry assumptions. The other 390 sites retain runtime checks.

For part_cell_100000, 11 paired release samples had matching checksums. Rust took a median 57,958 ns and K including the ABI took 97,458 ns. Joint peak RSS was 2,113,536 bytes. These samples cannot isolate per-language memory or predict frame times. See [raw samples](oracle/bench.txt).
