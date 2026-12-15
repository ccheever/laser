# History group results

The closed physics example is fully ported. The three source files
have integrated control and diagnostic substitutions and separate
differential ownership tests. Both test files remain Rust. Coverage
counts use the six assigned paths and their 3,004 lines at the pin.
The [ledger](coverage.csv) distinguishes every path.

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
