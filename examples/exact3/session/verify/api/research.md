# Port study

## Development history

The evidence slice compares 600 walks including u64 boundaries against the pinned Rust crate. The two K tests passed all three arms. Lean approved 6 of 6 sites. Scalar classification allocates nothing. This early measurement covered only the scalar classifier.

K now owns JSON storage, validation, replay, verdicts and byte rendering. The first 809 cases passed on native64 and wasm32. The local json.lsrk and writer.lsrk are also used by the other two lane ports. Fixed-width cells and a preorder tree avoid recursive calls and heap support in freestanding Wasm. Pilot runs on large temporary arrays take far longer than the compiled comparison. This receipt study uses the first generated web receipt with deferred obligations for timing.

## Final differential checks

The initial slice grew to 73 distinct primary vectors, including the test fixtures, boundary cases and seeded inputs. All matched on native64 and wasm32. The three-arm suite passed 84 tests including ten K cases already written before the rule change and one private codec test. A further 810 vectors matched on native64 and Wasm, and 600 scalar walk decisions matched on native64. Those extra comparisons are outside the three-arm count. The first invocation mutation reported `AssertionError: survived: invocation`. Including the true pseudo-locale flag made that change observable. All 14 changes now fail the comparison. Lean approved 594 of 844 sites per target with 250 residual checks.

The original Pilot replay with oversized scratch arrays was interrupted before a verdict. Sizing the temporary cells per input brought the full run down to 41 to 49 seconds here. The first Rust bridge for Validation reported `error: lifetime may not live long enough`. The bridge now resolves a decoded name to a static member of the closed validator set. Rust retains generic field packaging and supplies equality for opaque types. K validates the replay and assembles the ordered result. The public K protocol covers concrete operations and JSON. It has no generic Rust serializer interface. No other workspace crate was needed. No numbered Base snapshot in the merged tree contains the needed JSON store. Compiler update 1 cannot pass the private writer or the counts record across function boundaries, so the build still joins the sources.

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

## One workload

Changed-only web receipt with seven claims and two deferred obligations. One invocation of `./check.sh bench` on Linux measured the first vector. Both paths use the same release driver, input bytes and result checksum. After one warmup pair, each sample times 2,000 complete calls with decoding, encoding and checksum. Rust uses the stock API. K uses native64 release with Lean and reuses the workspace. Each sample runs in a fresh process. Peak RSS includes the process and lazily touched pages. It measures neither allocation traffic nor live K storage.

```text
first rust_ns rust_peak_KiB k_ns k_peak_KiB
rust 52057043 2680 32092711 2576
k 51837033 2692 31743778 2596
rust 52818875 2604 31848324 2600
K/Rust median, min, max 0.612 0.603 0.616
```

This favors repeated successful receipt construction. It omits CLI startup and verification of an app. An earlier development run on the first implementation predates the final three-pair script and is excluded here. The three pairs on a shared host describe this fixture only.
