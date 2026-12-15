# Port study

Primary microbenchmark uses the same seeded scalar inputs and checksums across optimized implementations. Alternate order and retain elapsed nanoseconds and process peak RSS. No adoption claim.

First slice covered Pair low endpoint only. See oracle/bench.txt for eleven pairs of 100000 calls and combined process memory. These scalar paths allocate no heap. Boundary overhead is included. The differential harness follows game/collide with separate regenerated vectors per crate.

## Walking and triggers

Walks, slides and steps use separate value records. Each path requests the next sweep, ray or checked move. K projects the motion, saves crease planes, chooses the next leg and controls snapping and landing. The host still holds the world, collision and body lists, support probes, and saved attachment publication. The vendor math library needs shader expansion even for a vector-only use. Joining the unexpanded library failed the no_alloc gate on lerp and four callers. The vendored K expander rebuilds the definitions before verification.

Trigger updates use pairs of canonical u64 entity words in the existing scratch buffer. K heap-sorts and compacts that loan, computes phases and checks net growth before publication. Rust still drives engine mark enumeration, collision calls, PagedMap mutation and Rc source leases. The rollback, paging, warmed allocation, seed and digest checks passed on this mixed path. K has no function pointer parameter for the Changes and Source traits. The producer must hand each operation a fresh loan. Source identities cannot be fabricated from owner IDs because one owner may provide multiple sources.

The sensor and walking setups come from the original tests. The flat replay supplies a simple floor completion. The digest vector only checks the final two-word reduction, while the native integration suite runs all 600 ticks including restoration. The benchmark motion generator does not include a simulated world. Neither the Wasm run nor the scalar timing establishes end-to-end portability or parity.

The initial Tiles dependent attempt passed 57 tests in suite and failed every_test_file_is_registered with ENOENT for overlay/package.json. The repository pins Bun 1.4.5 and this environment has older versions. Physics Core exercises the same public sibling capability in tests/siblings.rs and passed as the required dependent.
