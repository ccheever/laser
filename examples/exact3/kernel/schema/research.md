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

## Scope before independent review

The runtime reads an immutable indexed image. K validates and selects the schema data, parses strings, partitions and projects headers, emits ordered text and style values, and decides whether each output can be published. The filesystem, tool invocation, scratch capacities and quoting of the finished image belong to the build driver. No call back into an Exact3 library supplies a K answer. The local part of exact-num consists of CSS grammar and rejection in numbers.lsrk plus the vendored base decimal conversion used by fonts, detents, rotation and table numbers. No registry crate is needed to execute K.

The archive is the pinned oracle without .git. An attempted rev-parse returned "fatal: not a git repository". The gate checks the concatenated source fingerprint and the recorded vectors. The first edit of the pin stability guard contained a literal backslash-n and failed before running with "SyntaxError: unexpected character after line continuation character". The next invocation used a real newline. The pin is now checked again before publishing successful evidence.

The reader and schema audit run natively during generation. The runtime is separately verified on native64 and wasm32. The audit refused a missing scale document. Its positive input is the real pinned table. Tests do not cover every invalid JSON encoding, altered schema or rejection rule. The canonical emitter expects the pin's numeric spelling and refuses unescaped control bytes in retained scalar contents. It is not a general-purpose serializer. A new schema revision may require new wire IDs and ramp sizes. Indexed lookup can scan a full family and parse decimal text repeatedly. No memory or speed result for that path should be inferred from the alert workload.

The only Rust test cases in the assigned files are inside five source modules. Their literal and constructed inputs are enumerated in record.rs. Grouped replays compare exact values or absence, spelling, ordered lists, errors and offending spans. The input list is maintained manually. The original modules' test blocks are also compiled verbatim against the adapter. The integrated surface is narrower than the K source interface. Scene images uses the replacement hasher, so its suite gives little direct evidence for fonts or navigation. Code outside the adapter is checked by differential inputs or build verification. The mutation gate requires an ordinary false test result in Pilot and both native arms. A crash, build error or failed unrelated test does not count.

The initial arm failures, surviving safe-area change, Lean cutpoint failures and harness errors above were corrected. The standalone dynamic-needle reproducer still fails on dc92ac9. The final port uses byte comparison. No compiler, Rust reference or dependency checkout was edited.

## Pre-audit result

At dc92ac9 the original check regenerated 946 predicates and refused 30 of 30 seeded changes across 26 groups. The JSON reader passed 5 tests, the audit 9 and the joined runtime 134 in all three arms. Node ran 131 schema exports from Wasm, excluding the three base tests. Lean approved 328 of 551 sites in the reader, 1329 of 1825 in the audit and 2338 of 2958 at each runtime width. The residuals are 223, 496 and 620 per runtime target respectively. They remain runtime checks. The integrated suites passed 12 and 37 tests with the existing iOS cost case ignored. The repository check passed its 22 regressions.

I kept the build-only reader, audit, validation-bearing emitters, main build and module join at rung 1. Some produced values have stronger evidence than the entire file. Packed names reached rung 2. The seven rung 3 rows have at least one exercised adapter entry. This does not imply that the adapter covers every method in those files.

## Independent audit follow-up

The earlier seven-file rung 3 claim overstated the adapter's coverage. The current CSV keeps confirmation and font_features there. The dependent exercises the hasher only. Enums, metrics, nodes, symbols and font variations use replay for the rest of their interfaces and stay at rung 2. Build code that runs natively or has incomplete negative evidence stays at rung 1. AUDIT-RESPONSE.md maps findings, mutation IDs and actual calls.

[observed] Rust 1.100.1 yielded two positive-zero bit patterns for a default paragraph with negative-zero height and baseline. The first Rust vector failed with "FAIL test_sc_vector_688: pilot=Ok(0) arm1=`test_sc_vector_688 0 0` arm2=`test_sc_vector_688 0 0`". Keeping only strictly positive values in sc_nonnegative changed 134/135 to 135/135. Short symbol output first gave "FAIL test_sc_short_symbol" at 203/204. SC_SHORT now requests more space, SC_NONE means absence or invalid input, and the symbol adapter retries. All prior success cases remain.

[observed] The first expanded run printed "mutant 39 number NOT REFUSED" and exited 1. The filter looked for relative length units in two columns. The pinned rows put them elsewhere. Selecting across all six columns produced 438 number checks. Using length rows deliberately probes the release build's non-number refusal beyond its debug assertion. With m9 seeded again the focused result was "FAIL test_sc_mutation: pilot=Ok(0) arm1=`test_sc_mutation 0 0` arm2=`test_sc_mutation 0 0`". The exact m5 checked multiplication instead gave "Trap(Overflow" and native status 2 twice. That result is recorded separately from ordinary wrong answers.

[observed] Harness changes also exposed a failed Option unwrap when comparing addresses of separately materialized Rust constants. The recorder now uses metric names. Binding the backing byte string before projecting its tail avoided a generated C slice initializer error. The capacity cases use tail_mut to retain an editable suffix. The dynamic needle compiler issue documented above remains. All new equality checks on variable text use sc_eq.

[observed] The build driver used to quote the image. K now owns that step too. It emits a provisional module for validation and the final checked-in rom.lsrk. The full gate compares regeneration byte for byte. The library joins committed K alone. The Rust sources read for digest compatibility are opaque data to the build tool. An exported codec variant name gets a Rust replay for each of the 43 variants. Type paths and error spellings have weaker coverage. Regeneration remains specialized to this schema.

[observed] The relocated benchmark ran on macOS with wait4 after removing the Darwin-only time invocation. Each arm used 2,097,152 decisions. The control took 3,591,292 ns. Rust then K took 3,293,209 and 3,938,625 ns. K then Rust took 3,995,542 and 4,374,583 ns. Every non-control checksum was 403,968 and all processes reported 2,179,072 bytes peak RSS. The order changed which arm finished sooner. Process-level RSS and the large control cost limit interpretation. Linux conversion from KiB has not been exercised here.

## Verified follow-up result

[observed] A fresh archive of 5803f482 in a path containing spaces ran ./check.sh with the lane variables removed and rustc 1.100.1 (20ddd0171). The run matched 1,793 Rust predicates in 47 groups, passed 6 reader, 9 audit and 246 runtime tests on three arms, and ran 243 schema exports on Wasm. All 67 seeded wrong answers were refused. The separate checked hash probe observed overflow on all three arms. The integrated counts were 12 passed and 37 passed with one existing ignored iOS cost test. The trace in AUDIT-RESPONSE.md is a separate reachability measurement.

| Module | Lean approved | Residual |
|---|---:|---:|
| Reader and source emitter, native | 348 of 576 | 228 |
| Schema audit, native | 1,331 of 1,827 | 496 |
| Standalone library, each width | 1,280 of 1,869 | 589 |
| Runtime with replay, each width | 3,313 of 3,967 | 654 |

Residual sites retain runtime checks. A minimal projection of a literal byte string returned false on both native arms and a Pilot operand mismatch. Binding the literal first passed 1/1. The lane blocker log contains both forms.

[observed] The first repository check after committing the generated image reported "rom.lsrk:1: malformed LLP target". It parsed an Exact3 reference inside schema prose as a Laser reference. The K emitter now escapes byte 64, with a direct assertion in test_sc_source. The only change to the generated module was the spelling of 339 at signs. The 270,453 indexed bytes, canonical digest and reader Lean counts were unchanged. The next npm run check passed 22/22 regressions and 1,185 reference checks.

[observed] The complete gate passed again from a clean archive of 05688014 after escaping the image. The generated native C, Wasm binary and evidence.json matched the first successful audit follow-up byte for byte. All executable inputs and the coverage manifest matched the handoff tree.

## Round 2 audit follow-up

[observed] The second review confirmed all 24 coverage rows. It found five accepted guard edits, 19 functions exercised only through the optimized native oracle, stale compiler evidence and an invalid C header. Including the old header under C11 produced the diagnostic "'bool' cannot be signed or unsigned" at the signed parameter of base_integer and base_digits. Both vendored modules now match snapshot 002 byte for byte. The three tests removed from the snapshot remain in the replay and generator. Both header checks now pass. Rust library paths come from Cargo compiler-artifact records.

[observed] I ran the bounded kmutate sweep described in README.md against the pre-expansion implementation. The unchanged copies passed. Across 34 files there were 424 attempts, 275 initial refusals, 148 survivors and one timeout. That first refusal count can include compilation failures. The UTF-8 cursor edit at vendor/base/text.lsrk line 78 timed out. A valid ASCII probe now rejects the same edit before malformed strings are tried.

[observed] Some first attempts still accepted edits. A missing closing backtick after a single digit hit a length guard before the missing terminator check. Two digits now reach that check. Leading zeros with exponent 37 or 307 stayed within range after moving the decimal cursor. Exponents 38 and 308 expose the erroneous overflow. Factoring the capacity guard out of sc_copy lets the tests reach the reserved u32 positions without allocating a four-gigabyte buffer. A preliminary build of the added scale test failed with "contract clauses belong before the first statement". Moving its fuel clause above the first assertion restored the unchanged probe. The failed compilation was discarded and the edits were retested.

[observed] The revised native probe passes 527 exported tests and regenerates the committed image. It combines runtime and build files in one executable, so shared tests run once. The clean full gate runs the reader, audit and runtime separately. The final replay uses 3,878 predicates in 63 groups. The additional comparisons include all 240 metrics across six columns, a sample for each named kind and length combination, each SVG length keyword and one missing index per specification. The remaining formerly native-only functions are sampled, including sc_style_enum through sc_style_name. No whole-file integration claim changed.

[observed] On macOS arm64 the repeated alert baseline used 4,096 seeded triples and 512 iterations. The control took 2,330,834 ns. In execution order Rust took 2,555,250 ns, K 3,343,208 ns, K 3,379,000 ns and Rust 2,427,833 ns. Each measured implementation returned 403,968 and each process peaked at 2,179,072 bytes RSS. K was slower in both pairs. This is one run of one classifier on a shared host.

| Module from clean export 095075ed9 | Lean approved | Residual |
|---|---:|---:|
| Standalone K library, each width | 1,262 of 1,855 | 593 |
| Reader | 365 of 594 | 229 |
| Build audit | 1,384 of 1,889 | 505 |
| Replay, each width | 5,536 of 6,207 | 671 |

[observed] The reader, build audit and replay passed 9/9, 14/14 and 517/517 on optimized native, forced-check sanitizer native and Pilot. The Wasm runner passed all 514 schema exports. Its name filter omits the three base tests. The index remains 270,453 bytes and the digest is 0x53d84c4c883593c1. Both regenerated files matched. Residual Lean sites keep runtime checks. Invalid schema cases remain sampled and the build targets the pinned schema.

[observed] All 74 focused wrong-answer mutations returned false on all three arms. The checked hash and axis mutants produced Overflow and the mismatched-slice mutant produced Bounds on all three. The integrated run passed 12 schema tests and 37 scene/images tests. The existing core_ios_fallback_reads_follow_the_change test remained ignored. The repository check passed 22 regressions and validated 1,497 references. The compiler and Rust versions in evidence.json come from the clean run.
