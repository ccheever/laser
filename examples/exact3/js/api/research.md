## Shared EngineConfig for Apple

The pinned Apple carrier takes EngineConfig by value in open and forwards it with the plan and bytecode to Ibex. The Mac entry uses the default. The carrier test overrides the timeout to 40 ms. The two files listed in [EXPORTS.md](EXPORTS.md) preserve the Rust field order. The optional seed occupies a presence bit and a u64, so zero remains a valid seed. Both host byte limits use u64 to preserve native values above the Wasm address range. Callers remain responsible for their own allocation limits.

The dispatcher imports the declaration-only file when built as a native owner. The compiler accepts only records and imports in siblings of a native owner, so the build joins executable helpers into that entry. A separate client really imports both unchanged siblings under laser test. It checks all seven words, the full u64 seed and invalid field indices. The combined owner test checks publication, rejection of duplicate configuration and retrieval of the same bytecode. The 40 ms example in EXPORTS.md was also checked in scratch on all three arms. No Apple files were changed and the 1,137 lines in its request do not count as JS coverage.

The first dispatcher sweep accepted removal of the length check in find. Looking up the prefix of a stored signature, including the empty prefix, now rejects that edit. The original fixture tried to store a nine-byte signature after six module bytes in an eight-byte limited arena. The unchanged control failed before mutation. The revised fixture uses the two remaining bytes and keeps the prefix assertion. The final sweeps refused all 40 shared default edits, all 40 fault edits and 39 of 40 owner edits with no timeout. The remaining edit changes the initial retired flag. Initialization replaces the entire state before any read of that flag. Neither declaration-only file exposed any candidate edits. Hash verification includes both shared files, the client and the owner fixture. Changing the presence flag width in a scratch copy failed that check.

The full API run on Linux x86-64 took 671 seconds starting with an empty Cargo target. Native64 and Wasm32 each had 313 Lean approvals and 211 residual sites. The plan path had 612 and 311. Both new three-arm cases passed alongside 90 portable cases, 89 plan cases, two native owner traces and three million generated comparisons. All 21 fixed edits were refused. The six API and 170 Ibex tests passed with one upstream ignore. The audit caught 78 skips, 144 changed answers and 78 stock substitutions. Both existing compiler restrictions reproduced unchanged. This check covers the JS side of the interface. Apple adoption remains untested.

## Ownership and cross-target replay

K owns the dispatcher. It requests a probe, a replacement, a bytes call or a drop and accepts only the expected completion. A malformed leading byte never calls the engine. A truncated list with tag 6 reaches the engine. The open JsEngine trait and caller-supplied factory remain host effects. The session stores configuration and module bytes at construction and reissues them for the factory and bytes call. Signature keys, argument order and optional result are held in K. The host can lend immutable Shape handles without exposing Arc storage. The typed Rust record view is reconstructed from the K log, including each source name, fault, counter, retirement flag and line. The bridge retains this view so it can return a borrowed Rust slice. Each module projection costs a copy per call. The native session test covers cross-session isolation, double initialization, invalid metadata, rejected completions, duplicate publication, invalid line lists and a retry. The small-budget variant forces partial writes during signature creation and publication.

The mode lookup uses a NUL-delimited name table and five bytes of policy per row. Explicit lengths reject embedded NUL. Extracting a comparison helper avoided a Lean cutpoint failure. Vectors query every row with all mode and actor combinations, enumerate both tables and try unknown names. Rust const evaluation of GlobalRule::access is unavailable across the ABI. At runtime this method calls K.

The unchanged Engine API, JS Value, plan and base snapshot 007 sources are in vendor. The native bridge projects the shared plan value decoder into a pre-order tape or two columns. The portable decoder uses the shared sticky reader directly. It dates from an earlier compiler with no Wasm arena support. Keeping it gives an independent replay on Wasm. Both replay 88 vectors on native O3, ASan/UBSan and Pilot. The portable version also runs on Wasm. A private portable case supplies invalid operation IDs, tags and text with ample output. A separate native case checks short and exact columns. The stateful session runs natively. Identity of pooled nodes is untested.

The Rust rule constants now come from the compiled K tables. The adapter exposes access at runtime, so the public const qualification is still missing. This makes execution_mode.rs partial. No local replacement for a missing Exact3 dependency is in use.

Earlier failures included an omitted base text dependency and an edit to the inactive decoder in a mutation trial. The latter is now tested against each decoder independently. After changing the signature ABI, Cargo discovered an old session example during a warm integration build. The driver now stages it before Cargo tests. A separate limited-budget invocation initially failed with KeyError for the limited selector. It now resolves the same JaSession reachability set as the owner mutation driver. The original dispatcher mutation escaped because each turn clears the initial retirement flag. A direct initial-state check now distinguishes it. Both decoders now test insufficient node space and the renderer tests exact and insufficient capacity. See mutation-survivors.tsv for equivalent changes.

## Generated comparisons and runtime checks

Both decoders consumed the same million generated lists and damaged byte streams. The generator covers all tag bytes, the 64-level nesting boundary, invalid UTF-8, count limits and nonfinite numbers. Rust rejects NaNs and infinities, so there is no NaN result to compare. For each accepted list the comparison reconstructs canonical bytes from the K tape, including the sign of zero. It checks BadArguments text on failure. A second million lookups includes known names, embedded NULs and unknown globals. The separate entry example exercises all 13 adapter bodies, including runtime access on a supplied row, fault formatting and the borrowed record view. Module, line and record lengths cross a checked ABI. The first bridge reserved twice the byte length in words and refused that product above i32::MAX. K now counts nodes before allocation. The million inputs also check the count and separate tag and payload outputs. Each slice must still fit a u32. Host memory exhaustion and inputs near 4 GiB are untested.

The live trace must change when any of 13 adapter entries is bypassed or when any of 24 K answers is altered after the call. The latter caught the audit's ignored-result pattern. See AUDIT-RESPONSE.md for the changed ownership and checks. Across seven implementation files kmutate sampled 240 changes. Tests refused 238. The two equivalent changes are listed separately in mutation-survivors.tsv.

The third audit identified unchecked binding errors. The adapter now validates lengths, spans, tags, actions, handles and records before using them. Eight injected invalid K results cover the render length, decoder projection, dispatcher action and record metadata. The tests require the adapter to finish without panic and the public output to change. The additional refusal check alters the message for an invalid list. These controls run on six traces. No binding error was observed with real K in these runs. Infallible methods have conservative defaults on an ABI fault. These are recovery paths, outside the verified results.

Long message composition uses a short K template for the two opaque fields. The adapter sends each field through K in UTF-8 fragments and copies it into the indicated places. Embedded control bytes are only placeholders inside the template. The trace compares long UnknownExport display and call failure results. The const alternative with core::intrinsics::const_eval_select failed with E0658 on stable Rust. No adapter derives a serializer. Replacement count overflow would require a distinct retained call record for every replacement, beyond the address space of the Rust Vec.

## Verification after the Darwin audit

On Linux x86-64, compiler 3214567e and rustc 1.100.1, all 88 vector tests and 1 extra ABI case passed on native O3, native ASan/UBSan, Pilot and Wasm. Native64 and Wasm32 each had 305 approved sites and 211 residual runtime checks. The shared native plan join passed 89 tests with 604 approved and 311 residual sites. Both owner session traces passed. Six crate tests and 170 Ibex tests passed, with one upstream ignore. See evidence.json for the commands, digests and counts.

Across 6 public traces the check rejected 78 early returns, observed 144 changed K answers and detected 78 substitutions of stock Rust answers. The audit executable selects one method per process. These are sample paths. The original Rust tests run before any instrumentation.

The full check from a Git archive took 554 seconds with a cold Cargo target. Each check compiles isolated changed functions and their callers together and requires the designated failing witnesses. Private K inputs and logs for the separate kmutate sweeps are identified in mutation-pins.tsv. The timings apply to this shared Linux machine. We could not repeat the Darwin load.

## Five-column transfer on 3214567e

K now projects policy words into the declaration-order columns for the two constant tables and packs caller-supplied columns for runtime access. Rust maps enum values to and from ABI tags. The remaining limitation is the public const qualification. See repro/const_access.lsrk and the generated wrapper call in repro/const_access.rs. The ABI is callable only at runtime on rustc 1.100.1.

The 25,000-case development pass enumerated all 3,125 policy rows with four modes and both actor contexts. The full check compared a million such calls, a million name lookups and a million decodes (545,805 accepted). The decoder cycles through both infinities, NaN, both zeros, the smallest positive normal and both signs of the least subnormal. Exact output bytes include the floating-point representation. Success and refusal are compared with the pinned Rust decoder.

The Linux run took 104 seconds after a 345-second cold control. All 88 vectors and two additional ABI cases passed on the three arms and Wasm. Each portable build had 311 approved and 211 residual sites. The plan path had 610 approved, 311 residual and 89 passing cases. The check refused 21 seeded edits, ran two owner traces, passed six API and 170 Ibex tests with one upstream ignore, and detected 78 skips, 144 changed answers and 78 stock substitutions. The fast mode replay refused all 40 sampled edits. The other six files retain their historical logs and compiler pins.

## Measurements after the ownership changes

The seven alternating release pairs from `./check.sh bench` on Linux x86-64 gave a median of 1,155,514 ns for Rust and 14,258,069 ns for K. The combined process peak in wait4 was 23,808 KiB. This may include launcher memory and cannot attribute peak usage to either side. Shared load varied between samples. Times below are in nanoseconds, Rust then K.

~~~text
1123606,14008443
1125048,14474893
1165990,13810266
4265902,10387409
1155514,16256337
1091498,14258069
7046395,17103980
~~~

## Earlier measurements

Seven alternating optimized pairs from `./check.sh bench` on a shared host. Median Rust time was 1,650,878 ns and median K time was 15,213,268 ns. The process checks agreement. A direct run under GNU time peaked at 2,304 KiB for the combined binary. The wait4 value below can include the launcher before exec. Neither separates the two implementations.

~~~text
global_access 50000, Rust ns, K ns
1585531,26737878
1610658,15213268
2837149,13076490
1650878,12463380
1679141,12547887
4600586,15591876
1636317,24790314

peak RSS KiB 23808
~~~
