# Walking and trigger pairs

## Results

All 93 differential vectors and 40 private checks passed on optimized native, combined ASan/UBSan, Pilot and Node Wasm. The version 2 test report must include exactly the expected suite and cases with their individual statuses. The harness rejected 53 manually seeded mutations. The per-file kmutate runs rejected 501 of 520 changes (238 on `3214567e`, 282 on `9d7587d8`). See `oracle/kmutate.tsv` for the compiler on each row and `mutation-survivors.tsv` for the 19 survivors, including any contract changes outside valid caller inputs.

Lean approved 1045/1533 sites on each of native64 and wasm32. The remaining 488 retain runtime checks. Both production targets built with RUST_TREE and KPORT unset.

The reference and integrated physics-kinematic suites each passed 116 tests. The integrated suite recorded 115 named test threads and 86 distinct K functions. The physics-core suite passed 37 tests with 1 named K caller. There were 9,000,000 generated comparisons across 9 families. The checked run used Laser `3214567e`.

The round 2 walk checks compare exact E0320 development text and typed delivery panics from both libraries. The delivery probe checks the outer mask, every scalar and the separate E0326 and E0327 argument lists.

## State and execution

K sorts complete hit records with raw ordering keys. It applies the stable motion permutation in place, gathers contact candidates, writes the pair count and keeps a KinMark through restore. The host owns the World and resource handles. K drives all 9,000 timed queries and emits the three timing lines. The benchmark uses a host clock and stdout.

The example control executes all 64,001 setup requests and 300 distinct queries from the untouched Rust setup and closures with capture functions. These compare positions, shape sizes, directions, motion and distance limits by bits before any service call. The external Grid and Limits bindings require compile-time values. Their three constants come from `bench_constants.lsrk` and are checked against the pinned declarations.

A generated list at case 315 exposed a difference in total ordering when two NaNs were converted through f32. Distance and depth now travel as raw u32 keys. The generated test compares complete payloads and stable permutations. The timing test extracts the pinned Rust sort and print statements, captures the line and compares both the selected f64 bits and formatted bytes. Cases include signed zeros, infinities, NaNs, subnormals, rounding ties and extreme finite values.

K computes the walk, including recovery from overlap, slide creases, step and snap, moving bodies, support, platform carry and anchor writes. Body and Riding values cross as raw words. A signaling NaN must survive refusal formatting, so K consumes bits before any floating operation. The numeric Debug implementation comes from exact3/num. E0320 through E0327 include nested plane arguments. Rust raises the typed panic and provides schema metadata. The zero-pair const assertion also stays at the Rust generic boundary for the compile-fail case.

The contact update represents an entity by two unsigned 32-bit halves. K orders and deduplicates indices with base snapshot 007, then heap-sorts full pairs because each key needs two u64 values. K selects changed versus full queries, source slots by owner and rank, delta order, capacity refusals and page operations. The derived high index is updated after the saved map. Core provides opaque revisions, checkpoint handles, page leases, change marks and storage. The adapter enumerates typed component and range iterators, invokes Collide, spatial and open-ended Source and Changes implementations, and applies the requested changes. These external APIs still require the mixed workspace. Move keys and sorted indices add reusable host scratch.

The native script and native module export both yield 11507865375826531226. Node runs the K Wasm export with the two recorded script observations. It does not simulate the entire World in Wasm. The benchmark example executed 9,000 requests on a 64,000-tile world in debug mode. Its wall time is unsuitable for a release comparison.

The three-arm cases include script outputs, movement, component and refusal bytes, committed poses and ordered contact transitions. Private checks also exercise page sequencing, duplicate owner slots and failed overlap queries. The allocation, persistence, fork, trigger and dynamic-source suites cover more scenarios through native bindings. The 116 tests include a compile-fail doctest, two placement unit tests and 113 integration cases. The extra Tiles suite passed 57 cases and failed the registration guard because Bun 1.3.14 is older than 1.4.5. Physics Core is the selected dependent.

The math shader expansion is checked in. Its reproduction tool is optional. Scalar and vector math and their data definitions are unchanged vendor code. World, spatial and Collide snapshots are present for comparison. They do not expose the full typed service surface the Rust tests require.

The replay checks missing character, invalid character, nonfinite motion, parent and missing transform in their original precedence order. The binding checks change counts and source ranks before conversion. The benchmark observer counts actual raycast, sweep and walk requests.

## Audit boundaries

- `src/character.rs` — K sorts complete hit rows and moves motion payloads stably in place. Rust lends initialized row storage, derives Data for Character, reads World change marks and dispatches open Collide and Source callbacks.
- `src/lib.rs` — K owns KinMark through save and restore, configuration, seeds, counters, revision flags and Body/Riding encoding. Rust retains Core map and Any handles, component_schema decode and migration, and the Limits const bound.
- `src/touching.rs` — K gathers sorted unique candidates, encodes pair counts and keys and directs deltas and publication. Core still owns PagedMap, changes, Rc source snapshots, key decode and the Data schema for Pair and Touching.

See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for earlier failure reproductions and regression checks.

## Reproduction limits

The original dependency copies came from integration d45a2a5d. Base files were compared with snapshot 007. Only selected definitions are joined. The portable build needs record arguments, nested values or floats beyond the integer-only import surface. The source audit checks the actual joins for duplicate and unresolved declarations, dynamic byte comparisons, i64 slices and large fixed locals. The Wasm linker reserves a 1 MiB stack. This check cannot bound all transitive stack use. The native host supplies storage and typed services. A portable build does not run the entire host stack.

## Paired baseline

In 11 paired runs of 100,000 `kin_pair_of` calls, the Rust median was 109,833 ns. K including the ABI took 186,666 ns (1.70 times Rust). Every checksum matched. Maximum resident size was 1,949,696 bytes for the combined process. The samples are in `oracle/bench.txt`. The machine was shared, so small timing differences are inconclusive.
