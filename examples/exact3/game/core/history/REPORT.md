# History group results

The closed Scene example is complete. Three source paths have runtime
substitutions and the two Rust test paths have partial replays.
The six rows cover 3,004 Rust lines at the pin. Only 18 lines belong
to a completely replaced file.

| Highest rung | Paths | Rust lines in those paths |
|---|---:|---:|
| 3 complete | 1 | 18 |
| 3 partial | 3 | 1,341 |
| 2 partial | 2 | 1,645 |
| 1 or 0 | 0 | 0 |

K now schedules installation and retirement during open and restore.
It selects setup, tick, edit and rebuild phases, computes pause backlog
and publishes clocks. It also issues and compares lifetime stamps and
renders the typed argument errors. The isolated K owner retains roots
and replays interruption and recovery. The canonical Identity codec
and private owner earned differential evidence only. The mixed Rust
suites cannot establish whole-file replacement of these paths.

## Checks

- The default check passed on Linux with compiler
  2f0700f0 and rustc 1.100.1 (20ddd0171 2026-11-25). It compared
  148 primary observations and 17 private checks plus
  13 supplemental edge cases on optimized native, forced ASan/UBSan,
  Pilot and freestanding Wasm. All 30 targeted mutations failed a test.
- The production Wasm and native example each matched 26 Rust hashes.
  All 19 native bypasses were rejected. Skipping any of the 18 source
  bindings either changed output or failed the scenario. Replacing the
  exported example with a zero return changed the hash.
- Unmodified exact-game-core passed 887 and ignored 19, including
  24 passing edge tests and 14 passing poison tests. The dependent
  exact-game-drift passed 16 and ignored 0. Both suites used the
  original generated bindings with no audit controls.
- The group built with Lean on native64 and wasm32. Each target has
  415 approved and 191 residual sites. An independent build without
  a Rust tree or existing cache produced the same joined K.
- The generated comparison ran one million inputs each through
  Identity read, Identity write and diagnostic rendering. The first
  caught error is retained as a vector.
- kmutate tried all 49 possible mutations of physics.lsrk and refused
  49 with no timeouts. Its per-copy harness joined the shared base
  and replayed the frozen Rust hashes. The earlier six-file sample
  and the targeted suite overlap with this pass.
- The combined core build joined 144 sources. Lean approved 5,055 of
  9,207 sites per target with 4,152 residual. Repository checks passed,
  including 22 budget tests, issue formatting and the LLP reference
  scan. These are Linux results. macOS was not exercised here.

The empty Scene benchmark measured 128 runs per batch. Nine batches
had medians of 1,103,326 ns for generic Rust and 4,207 ns for specialized
K. Rust allocated 1,005,056 bytes per batch. The Rust allocator saw no
traffic on the K path. This measures a closed empty game only.

## Remaining work

The estimates below count the inclusive regions affected by a blocker.
They include some operations already ported. They are separate from
the whole-file coverage totals.

| Path | Estimated lines affected | Capability still required |
|---|---:|---|
| src/checkpoints.rs | 189/292 (65%) | Restore the typed payload behind any registered checkpoint slot. Rust still holds the store pages, resources, arguments, content and capability values and executes their destructors. |
| src/sim.rs | 616/868 (71%) | Supply each registered game's implementation. Schema construction, typed callbacks, world effects, frame transactions and counters still need concrete providers. |
| src/sim/types.rs | 81/181 (45%) | Materialize provider metadata with the original derived traits. Rust still supplies live shapes, column stats, fragments and schema evolution. |
| tests/edges.rs | 912/1,017 (90%) | Provide the remaining registered fixture worlds and their custom migrations. Signed and Uneven cover emission and refusal. Rust still loads the save. |
| tests/poison.rs | 628/628 (100%) | Execute actual unwinds from fixture code. K compares failed completions, drop prefixes and recovery. Rust still unwinds through clone, drop, equality and presentation. |

The next integration step needs closed game implementations and payload
providers for the same retained roots. The lane blocker log includes
the line ranges and compiler diagnostics. The five negative K examples
in repro isolate the unavailable direct forms. No compiler, lead,
provider or shipping Rust files were edited. The lead ledger still
contains six duplicate planning rows. The request to remove those is
in NOTES.md.

The group files are under laser/examples/exact3/game/core/history
relative to the lane root. See coverage.csv, evidence.json,
research.md, oracle/update3.csv and the reproduction steps in README.md.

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

## Update 3 failures

```text
SyntaxError: unmatched ')'
assertion `left == right` failed: display 89 17 16051330573011412420 5427337570942515215 [93, 125, 102, 111, 111] 768
  left: None
 right: Some(...)
error[E0502]: cannot borrow `sim` as mutable because it is also borrowed as immutable
error[E0425]: cannot find value `SKIP` in this scope
error[E0593]: closure is expected to take 2 arguments, but it takes 1 argument
error[E0599]: no method named `inject_unsound` found for struct `exact_game_core::Sim` in the current scope
```

The Python driver had an extra parenthesis. Display applied a tag-width
guard to the unused second word of Reshaped. The correction narrows
the guard to the three tagged variants. The scenario clones its initial
lifetime before mutating the simulation. The generated nested module
imports its audit state explicitly. The frame observer now takes both
arguments. The standalone probe needed the same release flags as the
reference library when compiling the fixture.

```text
hier::reads::every_free_function_of_the_crate_that_takes_a_world_takes_a_key ... FAILED
hier::reads::seeded_a_free_function_that_reads_a_world_with_no_key_is_refused ... FAILED
core/src/history.rs: No such file or directory (os error 2)
test result: FAILED. 557 passed; 2 failed; 17 ignored; 0 measured; 0 filtered out
```

The first full run exposed a public audit-only re-export in the scratch
crate. The API tests followed it to an inline module. The adapter now
limits those exports to the probe build and restores the private module
and original generated ABI for the unmodified suites. Both tests retain
their original source.
