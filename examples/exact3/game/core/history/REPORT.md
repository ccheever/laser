# History group results

The closed physics example is fully ported. The three source files
have integrated control and diagnostic substitutions and separate
differential ownership tests. Both test files remain Rust. Coverage
counts use the six assigned paths and their 3,004 lines at the pin.
The [ledger](coverage.csv) distinguishes every path.

## Evidence

| Highest rung | Paths | Rust lines represented |
|---|---:|---:|
| 3 complete | 1 | 18 |
| 3 partial | 3 | 1,341 |
| 2 or 1 only | 0 | 0 |
| 0 | 2 | 1,645 |

Only the complete row counts as a whole-file replacement. For the
partial rows rung 3 covers the calls substituted by oracle/adapter.
The private owner transitions reached rung 2. Although all 24 edges
and 14 poison cases passed with the substitutions, their inputs do
not all have independent K replays.

- Both native64 and wasm32 verified and built with Lean. Each
  production join has 306 approved sites and 120 residual sites.
- All 122 Rust observations and 13 private checks passed on native,
  ASan/UBSan, Pilot and Wasm. All 21 fixed mutations were rejected
  by test failures. Both production Wasm and native adapter calls
  matched Rust on the 26 Scene inputs.
- The unmodified exact-game-core suite passed 887 with 19 ignored.
  Its real dependent exact-game-drift passed 16 with none ignored.
  The development profile enables the seeded tests.
- See [evidence.json](evidence.json) for pins and commands. The
  extended differential run used byte-identical production artifacts
  to the integration run. The default check now runs both stages.
- The lead's combined build joined 143 sources and passed native64
  and wasm32 with 4,982 of 9,105 Lean sites approved on each.
  These counts cover the full join. Repository checks passed,
  including 22 budget tests and the LLP reference scan.

## Limits

| File | Work that prevents full credit |
|---|---|
| src/checkpoints.rs | K retains and installs handles. World, Resources, Store, content, queued arguments and capability providers must bind their actual shared payloads to those handles. Host destructors and arbitrary game checkpoints still run in Rust. |
| src/sim.rs | Specialized empty steps and provider completions cannot dispatch every game's typed registration, argument codec, setup, propagation and tick. Frames still needs full scope transactions and retry. Provider counters and debug faults are incomplete. |
| src/sim/types.rs | The K value layouts and formatter depend on provider shapes, column stats, error payloads and derive implementations for complete structural equality, clone, debug and Data behavior. |
| tests/edges.rs | The actual Drift and Bell components, save decoding, differences, migrations, graphics and their seeded faults are outside the replayed projections. |
| tests/poison.rs | Actual unwinding out of component clone, drop and equality, store interrupts and view recovery still depend on Rust fixtures. K replays interruptions as failed completions. |

The full implementation of a general Game needs per-game specialization
and the remaining provider owners. See [NOTES.md](NOTES.md) for the
join protocol. The lane blocker log contains reduced compiler probes.
No compiler, shared type, provider or shipping Rust change is included.

## Failure history

The following are failed checks and diagnostic probes during development.
The first two still describe general language limitations.

```text
[LSR0005] expected type; found `fn`
[LSR0102] unknown K function `catch_unwind`
history.gc_physics_baseline failed certify no_trap
wasm32 clang failed (exit status: 1)
wasm-ld-18: error: undefined symbol: memmove
AssertionError: [LSR0102] unknown K function `gc_events_pending_reserved`
[LSR0102] unknown identifier `GC_QUEUE_INVALID`
error: environment variable `CARGO_PKG_NAME` not defined at compile time
error[E0308]: mismatched types, expected `()`, found `bool`
test every_test_file_is_registered ... FAILED
error: Bun 1.3.14 is older than the pinned Bun 1.4.5
test result: FAILED. 558 passed; 1 failed; 17 ignored; 0 measured; 0 filtered out
```

Whole-word hashing recovered the proof. Large nested capture copies
produced five missing memmove references. Size optimization failed too.
Field construction fixed the freestanding build. The mutation driver
now reads the same provider declarations as positive replay. The
fixture recorder gives components! the actual package name and returns
unit after despawn. The adapter selects the installed pinned Bun.
The registration test passed unchanged. The earlier poison count
parser also needed to match Cargo's actual suite output.

```text
SURVIVED checkpoints.lsrk:89  or -> and
SURVIVED sim.lsrk:59  or -> and
SURVIVED sim.lsrk:59  false -> true
SURVIVED delivery.lsrk:21  s.fork -> true
SURVIVED delivery.lsrk:24  true -> false
```

All five findings acquired tests. On the final seed-1 samples, kmutate
reported 5 refused, 0 timed out and 0 survived in each of six files.
This is a sample of 30 faults. See [research.md](research.md) for the
private state tests and the nine paired baseline samples.

An initial ledger consistency check raised `AssertionError` when it
added one to each newline total per PLAN. The six BRIEF counts agree
with the actual newline counts. The group uses 3,004 and the aggregate
counts an additional terminal empty line per file, giving 3,010.
