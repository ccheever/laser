## Part identifiers

The 15 ordered cells from the Rust fixture, its two round-trip extras, 24 seeded pairs and three indices exercise the signed bias and inverse. Comparison to every Rust key implies the same ordering. The ABI carries signed coordinate bits in u32. No heap storage or persistent state is needed. Native and Wasm outputs match. See evidence.json for checks and oracle/bench.txt for alternating 100,000-cell release timings including the FFI boundary and combined process memory. No parity claim.

Cargo placed dependency artifacts under per-package build directories. Adding those directories to rustc resolved E0463. The default Apple SDK had an unknown TAPI target for ld64.lld. Selecting the installed 26.5 SDK resolved it without a compiler change.

The first overlay selected exact-game-bits because a loop variable shadowed the crate name. After correcting the harness, the collision suite passed. The first dependent run passed the four allocations tests and 57 of 58 suite tests. Its registration check stopped with `error: Bun 1.4.2 is older than the pinned Bun 1.4.5`. Installation is outside this lane. Use exact-game-rigid-source for integration. It directly uses Part for tile and heightfield cells.
