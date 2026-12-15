# Walking and trigger pairs

## Results

All 87 differential vectors and 33 private checks passed on optimized native, combined ASan/UBSan, Pilot and Node Wasm. The harness rejected 44 manually seeded mutations. A separate kmutate run rejected 431 of 442 changes, sampling up to 40 per implementation file. Build failures count as rejections. The 11 equivalent changes are explained in `mutation-survivors.tsv`. See `oracle/kmutate.tsv` for every sampled change.

Lean verification passed with 1028/1510 approved and 482 residual sites on native64 and 1028/1510 approved and 482 residual sites on wasm32 for the production unit in `modules`. The standalone build passed with RUST_TREE unset.

The reference and integrated physics-kinematic suites each passed 116 tests. The integrated suite recorded 115 named test threads and 85 distinct observed K functions. The physics-core suite passed 37 tests with 1 named K caller. The per-test contract requires 2,858 distinct test and entry pairs. The deliberate return-value corruptions are recorded separately. Neither tracing nor seeded mutations establish exhaustive branch coverage.

## State and execution

K constructs the stable order of hit indices. The host supplies distance or depth bits, entity, optional part and the original sequence. The generated comparison checks a million permutations against Hit::order and the Rust penetration comparator. It also checks one million cases each for constructor fields, representable steps, slope tests, movement thresholds and rounding. Of 111 local exports, 85 were observed directly in the original crate tests. Supplemental cases and examples exercise all remaining exports. The traces are recorded separately.

K computes the walk, including recovery from overlap, slide creases, step and snap, moving bodies, support, platform carry and anchor writes. Body and Riding values cross as raw words. A signaling NaN must survive refusal formatting, so K consumes bits before any floating operation. The numeric Debug implementation comes from exact3/num. E0320 through E0327 include nested plane arguments. Rust raises the typed panic and provides schema metadata. The zero-pair const assertion also stays at the Rust generic boundary for the compile-fail case.

The contact update represents an entity by two unsigned 32-bit halves. K orders and deduplicates indices with base snapshot 006, then heap-sorts full pairs because each key needs two u64 values. K selects changed versus full queries, source slots by owner and rank, delta order, capacity refusals and page operations. The derived high index is updated after the saved map. Core provides opaque revisions, checkpoint handles, page leases, change marks and storage. The adapter enumerates typed component and range iterators, invokes Collide, spatial and open-ended Source and Changes implementations, and applies the requested changes. These external APIs still require the mixed workspace. Move keys and sorted indices add reusable host scratch.

The native script and native module export both yield 11507865375826531226. Node runs the K Wasm export with the two recorded script observations. It does not simulate the entire World in Wasm. The benchmark example executed 9,000 requests on a 64,000-tile world in debug mode. Its wall time is unsuitable for a release comparison.

The three-arm cases include script outputs, movement, component and refusal bytes, committed poses and ordered contact transitions. Private checks also exercise page sequencing, duplicate owner slots and failed overlap queries. The allocation, persistence, fork, trigger and dynamic-source suites cover more scenarios through native bindings. The 116 tests include a compile-fail doctest, two placement unit tests and 113 integration cases. The extra Tiles suite passed 57 cases and failed the registration guard because Bun 1.3.14 is older than 1.4.5. Physics Core is the selected dependent.

The math shader expansion is checked in. Its reproduction tool is optional. Scalar and vector math and their data definitions are unchanged vendor code. World, spatial and Collide snapshots are present for comparison. They do not expose the full typed service surface the Rust tests require.

The replay checks missing character, invalid character, nonfinite motion, parent and missing transform in their original precedence order. The binding checks change counts and source ranks before conversion. The benchmark observer counts actual raycast, sweep and walk requests.

## Audit boundaries

K builds the tile world, drives the three workloads and selects the median. Rust calls Instant, formats the labels and timing, and prints the results. K makes movement, slide, step, carry and refusal decisions and stably orders sweep and penetration hits. Rust derives Data for Character, gathers World change marks, invokes collision callbacks and moves opaque hits in the returned order. K controls seeds, revision and restore flags, registration requests and Body/Riding encoding. Rust derives Body/Riding decode, skip, shape and about via component_schema, enforces the const bound and owns Core migration and handles. K orders pairs, checks map order, emits pair bytes and selects deltas and publication requests. Rust derives Data for Pair and Touching, reads the Pairs count, calls Pair::decode, writes the length, describes shape, collects Core change marks and owns PagedMap storage.

See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for failure reproductions and their regression checks.

## Reproduction limits

The original dependency copies came from integration d45a2a5d. Base files were compared with snapshot 006 at 49a000de2. Only selected definitions are joined. The portable build needs record arguments, nested values or floats beyond the integer-only import surface. The source audit checks the actual joins for duplicate and unresolved declarations, dynamic byte comparisons, i64 slices and large fixed locals. The Wasm linker reserves a 1 MiB stack. This check cannot bound all transitive stack use. The native host supplies storage and typed services. A portable build does not run the entire host stack.

## Paired baseline

In 11 paired runs of 100,000 Pair::of calls, Rust took a median 109,500 ns and K including the ABI took 176,500 ns (1.61 times Rust). Every checksum matched. Maximum resident size was 1,949,696 bytes for the shared process. This scalar measurement cannot isolate each arm’s memory cost or predict end-to-end throughput. See oracle/bench.txt for raw samples.
