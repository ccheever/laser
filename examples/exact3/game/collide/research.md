## Part identifiers

The 15 ordered cells from the Rust fixture, its two round-trip extras, 24 seeded pairs and three indices exercise the signed bias and inverse. Comparison to every Rust key implies the same ordering. The ABI carries signed coordinate bits in u32. No heap storage or persistent state is needed. Native and Wasm outputs match. See evidence.json for checks and oracle/bench.txt for alternating 100,000-cell release timings including the FFI boundary and combined process memory. No parity claim.

Cargo placed dependency artifacts under per-package build directories. Adding those directories to rustc resolved E0463. The default Apple SDK had an unknown TAPI target for ld64.lld. Selecting the installed 26.5 SDK resolved it without a compiler change.

The first overlay selected exact-game-bits because a loop variable shadowed the crate name. After correcting the harness, the collision suite passed. The first dependent run passed the four allocations tests and 57 of 58 suite tests. Its registration check stopped with `error: Bun 1.4.2 is older than the pinned Bun 1.4.5`. Installation is outside this lane. Use exact-game-rigid-source for integration. It directly uses Part for tile and heightfield cells.

## Narrow phase and placement

Each pair call borrows two 17-word geometry rows, a three-word motion and eight result slots. K owns validation, normalized placement, box and capsule bounds, padding for the spatial index, witness selection including triangle edges, minimum penetration axis, sweep progress, exactness and exhaustion. Face and edge order are observable at equal distances. The eight interval breaks for segment versus box stay on the stack. Both triangle/triangle entry paths return 318 before access. Nested floating rows stay in a fixed join. The original Rust facet trait, public types, ray postprocessing, world and source iteration still exist. No host callback inside geometric search.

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
sorting and deduplication, world mutation, source invocation, callback array
storage, query batching and debug work counters.
