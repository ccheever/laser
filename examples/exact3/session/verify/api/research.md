# Port study

## Development history

The evidence slice compares 600 walks including u64 boundaries against the pinned Rust crate. The two K tests passed all three arms. Lean approved 6 of 6 sites. Scalar classification allocates nothing. This early measurement covered only the scalar classifier.

K now owns JSON storage, validation, replay, verdicts and byte rendering. The first 809 cases passed on native64 and wasm32. The local json.lsrk and writer.lsrk are also used by the other two lane ports. Fixed-width cells and a preorder tree avoid recursive calls and heap support in freestanding Wasm. Pilot runs on large temporary arrays take far longer than the compiled comparison. This receipt study uses the first generated web receipt with deferred obligations for timing.

## Pre-audit differential checks

The initial slice grew to 73 distinct primary vectors, including the test fixtures, boundary cases and seeded inputs. All matched on native64 and wasm32. The three-arm suite passed 84 tests including ten K cases already written before the rule change and one private codec test. A further 810 vectors matched on native64 and Wasm, and 600 scalar walk decisions matched on native64. Those extra comparisons are outside the three-arm count. The first invocation mutation reported `AssertionError: survived: invocation`. Including the true pseudo-locale flag made that change observable. All 14 changes now fail the comparison. Lean approved 594 of 844 sites per target with 250 residual checks.

The original Pilot replay with oversized scratch arrays was interrupted before a verdict. Sizing the temporary cells per input brought the full run down to 41 to 49 seconds here. The first Rust bridge for Validation reported `error: lifetime may not live long enough`. The bridge now resolves a decoded name to a static member of the closed validator set. Rust retains generic field packaging and supplies equality for opaque types. K validates the replay and assembles the ordered result. The public K protocol covers concrete operations and JSON. It has no generic Rust serializer interface. No other workspace crate was needed. The local document store retains decoded nodes for random access. Compiler update 1 cannot pass the private writer or the counts record across function boundaries, so the build still joins the sources.

## Integration remains blocked

All 11 exact-session-verify-api tests passed through the adapter, including the compile-fail test. The complete exact-session-verify run passed 114, failed six and ignored 16. The same six names failed against the unmodified workspace when rerun individually by filter. Both invocations exited 101. The first stop-on-error run found only the two CLI cases. The evidence now uses the full suite with Cargo's no-fail-fast option.

The matching diagnostics below omit thread IDs, the large CLI envelope and backtrace hints. The paths are relative to session/verify/tests.

```text
seeded_lost_clear_replays_each_edit_and_reports_the_missing_patch
cli.rs:217:5
  left: String("incomplete (hostless): 9 held, 0 false, 1 unknown")
 right: "incomplete (hostless): 8 held, 0 false, 2 unknown"

seeded_notes_save_reports_the_wire_body_and_replays_the_two_inputs
cli.rs:189:60
called `Option::unwrap()` on a `None` value

closed_statics_and_thread_local_inventory_covers_five_crates
exact_state.rs:433:9
unlisted non-test statics in 5-crate runtime:
engine/core-link/src/development.rs:14: unlisted static `ACCOUNT_SOURCES`

q7_measurement_over_23_properties_on_in_tree_apps_triggers_certifier
footprints_and_certify.rs:308:52
property parses: CompileError { pass: "syntax", id: "syntax-legacy-boolean-op", message: "`or` was retired in Contract Slate v1 (LLP 1248): write `||`", span: Span { line: 2, col: 17, end_col: 19, source_id: 0 }, file: None, related: [] }

notes_dropped_save_guards_are_caught
id_and_enum.rs:544:5
expected save guard line in apps/notes

notes_reaches_each_route_and_names_each_control
verify.rs:110:5
  left: "incomplete (hostless): 9 held, 0 false, 1 unknown"
 right: "incomplete (hostless): 8 held, 0 false, 2 unknown"
```

The CLI searches for an action line ending immediately after save. The Notes fixture has a colon there. The lane left the fixture, inventory, syntax and all test expectations unchanged. The stock control covers the failures only. It does not certify the other dependent cases.

## First audit rerun

Before the fix, 24 direct requests disagreed with Rust. Nested replay errors were lost or masked by a later check on the inventory of facts. The receipt now checks claims and then properties in input order before counting facts. Rust's driver refuses out-of-range depths before constructing a walk. All 126 primary vectors and 810 additional comparisons matched on both targets. The native driver also checked 600 scalar walks. The 146 three-arm tests include ten earlier receipt tests and ten private tests. All 15 named mutations were refused. Lean approved 598 of 848 sites at each width, leaving 250 checked at run time.

The two Rust test files count as replayed. See the [audit response](AUDIT-RESPONSE.md) for mutation evidence and the [adapter inventory](README.md#integration-scope) for the remaining Rust methods in the integration experiment. During the portability rerun an overly long temporary path caused additional dependent failures with `path must be shorter than SUN_LEN`. Giving both runs the same short temporary directory removed those failures.

## Round 2

Six new inputs reproduced the width mismatch before the fix. A preorder scan now rejects an unrepresentable depth anywhere in a walk before a replay or inventory error can take precedence. It reuses the document store without extra allocation. The first run matched 140 Rust vectors on both targets and passed 160 three-arm tests. I stopped it during mutation testing to include a successful claim replay and an exact temporary buffer boundary after three seeds survived a fresh sweep. The [repeat sweep](oracle/mutation-followup.tsv) refused all 40 seeds.

The final run matched 141 primary vectors and 810 extended cases on both targets, plus 600 native walk classifications. The three-arm suite passed 162 tests, including 11 private tests and ten earlier receipt tests. All 18 named mutations were refused. Reversing replay order failed at vector 127, truncating state keys at 126 and omitting the early width check at 131. Lean approved 605 of 861 sites per target with 256 residual checks.

The run stopped after recording the mutation results. I checked the saved source and vector hashes, repeated the native and wasm comparisons, and resumed the integration stage of `oracle/check.py` with the same library. The six dependent failures are listed [above](#integration-remains-blocked).

## One workload

Changed-only web receipt with seven claims and two deferred obligations. The audit rerun of `./check.sh bench` on Linux measured the first vector with the pinned Rust toolchain. Both paths use the same release driver, input bytes and result checksum. After one warmup pair, each sample times 2,000 complete calls with decoding, encoding and checksum. Rust uses the stock API. K uses native64 release with Lean and reuses the workspace. Each sample runs in a fresh process. Peak RSS includes the process and lazily touched pages. It measures neither allocation traffic nor live K storage.

```text
first rust_ns rust_peak_KiB k_ns k_peak_KiB
rust 63540685 2692 35462064 2632
k 86650727 2660 33335893 2616
rust 85322503 2688 56114237 2592
K/Rust median, min, max 0.558 0.385 0.658
```

This favors repeated successful receipt construction. It omits CLI startup and verification of an app. An earlier development run on the first implementation predates the final three-pair script and is excluded here. The three pairs on a shared host describe this fixture only.

The width scan adds work to every request. I repeated the same workload with `python3 bench.py` in the final check's build directory while other checks ran. The Rust and K checksums agreed.

```text
first rust_ns rust_peak_KiB k_ns k_peak_KiB
rust 112152424 2688 160249900 2616
k 107395929 2688 60236221 2620
rust 137971762 2668 194077619 2644
K/Rust median, min, max 1.407 0.561 1.429
```

The median was slower than Rust in this sample. The ratios span both sides of parity and the shared host was busy. These measurements cannot isolate the cost of the width scan.
