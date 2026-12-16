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
the test would change the reference.

## Inputs still served by Rust

The five partial modules exercise real K calls. Full replay needs the
production owners shared by the following cases.

| Module | Blocked inputs |
|---|---|
| revealed_tests | Slot exchange, measured feedback, seek and quiet intervals need the mounted windows owner. |
| work_tests | Row charge limits including overflow, reader work and slot reuse need the row and window producers. |
| ordered_turns_tests | Ordered publication, rollback and cancellation need the row and window transactions in session. |
| page_tests | Ticket disposition, cursor, suffix and committed answers need the data and page operations. Five cases do not issue a geometry or plan query. |
| streaming_tests | Dirty row subscriptions, render counts, invalidation and scroll follow need the live graph and mounted window operations. |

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

## Archive rerun

The full command reached the comparisons and exited 1 with the message

```text
Integration failed. See evidence.json and the complete logs in $CARGO_TARGET_DIR/window_cases.
```

All default and AppKit comparisons matched. The Linux host cannot
establish native macOS behavior. The five survivors of the supplemental
test-driver sweep are described individually in mutation-survivors.tsv.
The sweep exited 1 with 35 refused and five surviving edits. The
previously surviving skipped rebuild now fails the overflow check.
