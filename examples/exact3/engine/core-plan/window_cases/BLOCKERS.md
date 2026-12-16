# Window cases blockers

## Pinned census

The unchanged test app_and_declared_fixture_plans fails in both the
stock workspace and the K adapter. Reproduce in the pinned workspace
with `cargo test --locked --offline -p exact-core-plan --test census`.
Set EXACT_CORE_PLAN_CENSUS_OUTPUT to a fresh scratch path to keep the
observed table. Both suites exited 101 with the following output
(thread ids omitted).

```text
thread '<unnamed>' panicked at engine/core-plan/tests/census.rs:344:9:
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
thread 'app_and_declared_fixture_plans' panicked at engine/core-plan/tests/census.rs:355:10:
called `Result::unwrap()` on an `Err` value: Any { .. }
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
```

The pinned table starts at 81 apps and 101 plans. Both runs emitted
83 apps and 103 plans. The two outputs have identical bytes with SHA-256
`7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904`.
Rung 3 requires a passing crate suite. Updating the ledger or skipping
the test would change the reference. The check can pass at rung 2
when the exact stock failure is reproduced. Both exits remain in
evidence.json.

## Inputs still served by Rust

The five partial modules exercise real K calls. Full replay needs the
production owners shared by the following cases.

| Module | Blocked inputs |
|---|---|
| revealed_tests | K computes leads and edge feedback. Rust stages measurements, updates retained typed windows and settles layout and event dispatch. |
| work_tests | K checks row charges including overflow. Host measurements, typed payloads, reader identity and slot publication still need shared loans. |
| ordered_turns_tests | K selects the turn route. Session still needs typed row and nested render loans for publication and rollback. |
| page_tests | K selects delivery and suffix paths. The Rust book and graph keep the ticket and typed answer through retry and publication. Five cases have no geometry or plan query. |
| streaming_tests | K chooses selective invalidation. Rust applies graph subscriptions and row revivals, renders dirty rows and settles scroll follow. |

The lead's plan reserves these bodies for their implementing groups.
See NOTES.md for the requested entry points. Replacing them here with
test-only K logic would leave the production calls untested.

## Friction

No unresolved compiler limitation. The K replay calls
`cp_index_message` with mutable arenas for nodes, key bytes, undo and
ranges plus the saved index, even on a read. I used local empty arenas
and a ten-word buffer. A test constructor reusing the native owner's
initializers and a narrower window method would simplify this code.

Most repeated attempts concerned the harness. A Python module named
bench shadowed the parent's benchmark, so the module is now
window_bench. A default working directory captured before entering
the timing subdirectory sent the linker to the wrong place. The
runner now resolves it at the call. Rust inferred signed elements
for the generated segment arrays and rejected a slice cast with
E0605. An explicit tuple type now supplies the unsigned slice context.

During the audit repair, linking the windows and index libraries
initially failed with `duplicate symbol: laser_base_scalar` and
`duplicate symbol: laser_base_validate`. The two bindings now have
distinct prefixes. The data and rows archives also have separate
prefixes. The combined page tests then passed. A new overflow self-test
initially failed (22/23) because incremental tree updates did not
validate the root. The fixture checks the final root after the edits.
Both incremental and full-rebuild overflow controls now pass.

The first combined check exited 1. Its replay loop mixed tree edits,
key installation and query decoding and failed Lean verification.

```text
windows.cp_window_cases_replay (function 99), declared on K line 1777: Lean cutpoint check failed.
RuntimeError: $LASER verify windows.lsrk --lean
```

The compact equivalent is the mixed traversal in WORKAROUNDS 49.
I moved setup and query traversal into K functions with mutable arena
loans. I would prefer an accepted combined loop or a diagnostic
identifying the rejected back edge. The new function boundaries
verify with 466 sites certified.

The same trial's full native logs contained two additional failures
with the experimental rows batch and payload adapter installed.

```text
engine/core-plan/src/state/list/work_tests.rs:356:5
100 one-cell: [1, 1, 3, 131, 33582] exceeds [4, 1, 8, 512, 32768]
engine/core-cost/tests/phases.rs:158:5
170256 bytes at one row
```

The session retains its typed row storage. K still selects the turn
and append paths. This avoids separate stores per retained row.
Boundary markers go straight to stderr like the event recorder so
test output buffers do not grow inside an allocation sample. Targeted
reruns measured 32,190 bytes for the one-cell edit and 154,848 bytes
held for one row. The original limits are 32,768 and 155,000 bytes.

## Limits of this evidence

The Linux host cannot establish native macOS behavior. The parent
K index bounds physical capacity at 2^30 rows. The Rust limit is
larger on a 64-bit host. The largest positive test here has 1,001,000
rows. This group owns only the test projection. No production index,
CSS parser or table limit is claimed as a port here.

The sampled fixture sweep exited 1 with 38 refused, no timeouts and
two surviving edits. See mutation-survivors.tsv for each reason.
