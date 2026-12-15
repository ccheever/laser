# Schema experiment

[observed] The alert classifier matched 4,096 tuples. Pilot and both native arms passed the seven Rust assertions. Lean approved 7/7 sites at each width and the Wasm test returned true. K owns the predicate. No string construction enters this measurement.

The first link failed with `ld64.lld: error: could not load TAPI file ... libSystem.tbd: malformed file` and `error: unknown target arm64e.x1-macos`. Apple ar reported `illegal option -- D`. env.sh selects Apple ld via clang and llvm-ar in scratch. No sanitizer or verification flag changes. Initial oracle builds hit E0514 (different directory toolchains) and E0463 (Cargo's per-package output directories). Use the Rust workspace compiler and exact-num output directory.

Baseline plan before measuring: alternate optimized Rust and native K on the same seeded batch of alert decisions, compare every checksum, report paired wall times, process peak RSS and zero-work control. No parity claim for the integrated kernel.

[observed] The two Rust confirmation tests now pass in all three arms and Wasm. The first version retained a shared read of the result through a later write (LSR1003). A lexical block ends the read before reusing the buffer. Title and message lengths encode absence separately. No heap crosses the interface.

[observed] Control, gradient, paint order and safe-area checks passed on the seed in oracle/main.rs. The first control test failed in all arms (6/7 tests passed). A dynamic eq_at needle compiled to zero bytes, so “other” matched “range”. See the lane BLOCKERS.md. The explicit byte loop also compares empty slices. Paint decisions use a single forward scan with no heap or callbacks. Inputs include signed z limits and random float payloads, with NaNs compared by class.

[observed] Local decimal.lsrk copies and namespaces examples/decimal's binary32 and binary64 reader. numbers.lsrk adds the exact-num CSS grammar. The rotation and detent runs compare accepted values, unchanged storage, error variant and offending offsets. All 5,000 generated inputs passed. Detent validation defers the order error until word and fit errors are ruled out. No vector is needed. The first Rust harness assumed Debug for Error (E0277), corrected to explicit matching.

[observed] A local JSON reader builds 270,453 indexed bytes from 244,025 source bytes. The first Lean run failed at sc_compile and its test (function 39 and 40 failed Lean cutpoint check). Explicit fuel loops over the input and reference stack passed. The audit orders object keys, strips prose, hosts and refused names, trims codec tests and computes SHA-256 in K with the round constants copied from std/sha256.lsr. The first eight bytes match SCHEMA_DIGEST. The emitter preserves number spelling, sufficient for this pinned table. The indexed form keeps more source data than optimized Rust lookup tables. The oracle checks 1,117 rows and their debug names, sparse IDs, style fields and mask algebra.

[observed] After the coordinated merge the pin was unchanged. vendor/base/SNAPSHOT identifies the available base revision (no numbered tag supplied). Its unchanged number and text modules replace the initial local decimal reader, UTF-8 boundary and byte comparison. JSON indexing and SHA-256 remain local. The Rust recorder emits executable predicates in TSV before any K comparison. Existing embedded classification checks predate the revised rules.

[observed] The initial 374-vector replay passed 62 tests, including vendor tests, with 1,346/1,774 Lean approvals. The default-edge mutation survived (16/16 passed on the focused mutant): keyboard alone hides the container. Added the bare container case to the Rust recorder and retained the same mutation. The font ports keep ordered tag/value pairs in caller storage, compare exact Rust errors and use shared binary64 Display for widened axes. Icon spans borrow the input until copied. No filesystem I/O occurs in the runtime.

[observed] All 16 seeded changes failed on the updated 378 vectors. Adapter tests compile the original test modules verbatim. The dependent links a replacement schema rlib with K-backed IdHasher. The first scene compile reported E0464 for two serde candidates. Select Cargo's release target artifacts and the host proc macro separately. The corrected unmodified scene suite passed 37 tests with one existing ignored iOS cost test. This surface covers the calls those two suites make, not the whole API.

[observed] The 598-case gate at dc92ac9 refused 22 mutations. It adds text trimming and ascent, CSS enums, logical scroll edges and header walks including a stable Back partition and a pressable title. Preorder subtree ends let the K walk skip subtrees without recursion. A malformed tree or short result is rejected before projection.

[observed] Compiler update 1 imports public records of fixed integers. There was no duplicated declaration to remove. Returning a span across modules, and the nested, boolean and float fields of text styles, still require the ordered join. The first packed-table implementation passed all 90 tests but Lean reported "schema.function 237 failed Lean cutpoint check". Extracting the ASCII guard alone still failed at function 238. Explicit fuel loops passed. The reserved bindings project and out gave LSR0002. Renaming them to filtered and result resolved this.

[observed] One check.sh bench invocation on the lane Mac, compiler dc92ac9, seeded alert classifier. Same optimized process image for both arms, 4096 triples repeated 512 times. Times are inner-loop nanoseconds, RSS is maximum resident bytes for the entire process reported by /usr/bin/time -l.

| Arm | ns | checksum | RSS |
|---|---:|---:|---:|
| empty control | 2545333 | 0 | 2179072 |
| Rust | 2435917 | 403968 | 2179072 |
| K | 3025042 | 403968 | 2179072 |
| K | 3300750 | 403968 | 2179072 |
| Rust | 2265375 | 403968 | 2179072 |

K took longer in both pairs. The control costs about as much as a Rust loop, so these raw samples cannot isolate predicate cost. Equal RSS does not measure the independent footprint of the two libraries.
