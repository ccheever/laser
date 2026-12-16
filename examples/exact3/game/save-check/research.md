# Kept-save verification

Seven calls in harness and migrations exercise save-check. The other cases directly invoke game core. The harness keeps the typed builders, captures bytes, ordered report data, hashes and identity completions and checks terminal statuses against the original. The overlay supplies the same Rust types over a K request loop. Belfry fails its report assertion before invoking check. No rung 3 credit.

## Completion contract

The identity words use game core's frozen GcIdentity. The merged head.lsrk reads both original and resaved identities. The replay compares each at-most-28-byte prefix with the Rust result. The host converts decode tags to the game error type for Display. Game data text handles hex and UTF-8. Snapshot 007 supplies byte comparison. The first call lends 5 + 2n words for n fixtures. Only K writes them. Effects 1 and 2 enumerate identities and registration. Effects 3 through 8 load and compare the ordinary and reported worlds. Effects 9 through 14 invoke the drive and check the new hash, target, save and second load. The caller must complete each effect once. The request names the live fixture, so the game retains its callback and all typed Sim values. There is no cancellation API. The adapter drops its loans and handles at exit.

LoadReport is a pair of ordered vectors of unsigned fields with derived Debug and Eq. The bridge passes Debug bytes for both reports, preserving order, all counters and the development-only visited field. K compares those bytes, chooses the first failure and renders the outer diagnostic. This representation depends on the pinned Debug implementation. K inspects the migrated counters after reloading. The differential generator records the maximum counter because a single nonzero value triggers refusal. Private tests inject a later nonzero counter, a pre-drive hash mismatch and a reload hash mismatch.

The 29 traces include seven calls from the original fixtures, an empty registration, ten generated successes or short saves and eleven continuation cases. The new cases include two different saves that each match one field, high bits beyond u32 and the exact older identity first or last. A second capture pass drives typed game operations on the same fixtures, with terminal text and status taken from the unmodified crate. A non-repeatable drive would need instrumentation. A further 35 Rust identity comparisons cover prefixes at seven lengths for save versions 2 through 6. The stock and overlay Belfry runs each failed kept_second_bell_reaches_the_pinned_summit on an extra field change, id 7553442256161566905. Both include the smoke tests with --no-fail-fast.

## Individual core cases

A separate scratch build combines save-check with the checked-in core/saves, core/schema and data/slots providers. It uses their actual Rust adapters for the save protocol, registration layout checks and default-field cursor. It checks each original test file against the reference bytes before running every case separately, including the ignored guide case. See core_cases in evidence.json for each successful K entry and the entry whose forced absence failed each case. The combined run exercises specific K operations inside the typed game. It does not establish a full K implementation of Sim, the game callbacks or the derived codecs.

Of 47 cases, 46 both completed a K call and failed when an entry was skipped. The remaining registration test passes a panic closure directly to the Rust refusal harness. The closure never invokes a game operation. The additional test-helper replay below exercises the caught panic through K.

## Additional refusal tests

Private diagnostics use lengths 159, 160 and 161 to separate fixed overhead from detail bytes. The exact loan, invalid UTF-8 detail and unrecognized error code are checked independently. The two OR operators on the capacity line are mutated separately in the full check.

## Baseline

The workload is 1,000 full runs of one plain fixture, counting successful checks including typed game calls. Six release pairs with alternating execution order in [oracle/bench.csv](oracle/bench.csv) have equal checksums. The timer covers the workload. Peak RSS covers the whole process including host initialization. Cargo release and optimized rustc are compared with Clang -O3 and contraction disabled. Shared-machine timings are descriptive.

| Engine | Median ms | Range ms | Peak RSS range KiB |
|---|---:|---:|---:|
| Rust | 63.99 | 51.10–72.57 | 10752–10752 |
| K | 68.13 | 53.62–72.69 | 10752–10752 |

## Recorded checks

[Evidence](evidence.json) records 156 Rust comparisons in 3 groups. Optimized native, forced sanitizer checks and Pilot agreed. Node passed all 3 WebAssembly groups. The suite rejected 25 source mutations. Lean approved 146 sites with 78 residual sites on each target, including the joined providers. Residual sites retain runtime checks. The original suite passed 46 tests and ignored one. Both stock and overlay Belfry passed five and failed one. The error appears before the public check call.

## Generated comparisons

The seeded run compared 4,000,000 results across four comparisons. Inputs are shared across related operations. [The fixture generator](oracle/generated.rs) and [the registration generator](oracle/registration.rs) define the input grammars and seeds. [The run log](evidence.json) lists per-operation totals, the entries reached by the original integration suites and the test binary used to reject each of 3 skipped calls.

## Registration outcomes

The unchanged test binaries still show zero game calls for the seeded panic. The test-specific replay in oracle/registration.rs catches each closure once and lends the same outcome to the original refusal helper and gsc_registration. It resumes the unwind for that helper if the callback panicked. The game dependency exposes the Fragment’s stored text through Display. K decides whether the result is an initial-content error, checks E0138 and the six arguments, and searches the message for both required words. No exception handler or test predicate is included in the shipped K module list.

The replay covers the five refusal test functions, including both calls in the chain test. A separate original case tests direct migrations through the save provider. The checker requires the seeded panic to produce a panic tag and false, records stock answers for fixed examples and compares one million generated typed errors. Skipping the K predicate must fail every participating test. The additional replay leaves the original Rust suite and the independent zero-call assertion intact.

The [registration sweep](oracle/kmutate-registration.tsv) on 3214567e rejected 29 of 30 changes. Removing the outcome guard is equivalent on callback inputs. Only the InitialContent variant has a code field and every other tag fails the next guard. The renewed check.lsrk sweep on 3214567e rejected all 40 faults in the fast stage.

## Combined provider versions

The first combined run after the merge stopped on duplicate base_find, base_scalar and base_validate definitions and a missing GDReader.absolute field. The core join now supplies those three text functions. The additional replay imports just the complete base_compare function from snapshot 007 and uses the GDReader declaration from game/data/types.lsrk alongside the matching codec and slots. This keeps the absolute position as u64. The 7,409-line join checked without diagnostics. Neither the core nor the data checkout is modified.


## Adapter result controls

The unmodified tests and generated comparisons run first. An additional scratch binary builds the original Rust body and the adapter together. For each binding, [the control](oracle/answers.py) observes the successful call, changes one scalar or output buffer and requires a different public result or a failed reference assertion. A second run catches the changed operation and returns the original Rust scenario result. The control must reject this fallback even though the completed K call was observed. Each process selects exactly one binding from the same instrumented build.

This proves dependence on the selected output for the exercised inputs. It does not show that every individual output field is consumed. The original workspace checks integer overflow in both development and release. The standalone Rust comparisons also enable overflow checks. Timing results omit the trace and fault hooks.
