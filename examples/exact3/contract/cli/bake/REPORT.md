# Contract CLI bake group

Work is blocked short of rung 3. The group has 19 K writers in 16
implementation files. The Rust pin is fa6a2bcc and the compiler is
9d7587d8. The full commits and commands are in evidence.json.

| Highest rung | Rust files | Scoped lines | Status |
|---|---:|---:|---|
| 0 | 3 | 795 | Test files with incomplete replay |
| 1 | 0 | 0 | |
| 2 | 7 | 3,121 | Four complete files (650 lines) and three partial files (2,471 lines) |
| 3 | 0 | 0 | |
| 4 | 0 | 0 | |

Each row counts whole Rust files. The partial lines include the code
that still runs in Rust. See coverage.csv for details.

## Checks

* 1,116 Rust vectors and 73 guards passed all three arms of laser
  test, 1,189 in total. WebAssembly passed the same 1,116 answers and
  additional invalid input and storage checks. Each build recorded
  846 Lean approvals and 656 residual checks.
* The generated run compared 21,000,000 native results in 1,000,000
  seeded rounds. All 19 adapter bypasses and 22 named K faults failed
  the required comparisons. Counts cover individual calls including
  repeated inputs.
* The mutation audit rejected 627 of 640 changes immediately and
  five more after adding boundary tests. All eight equivalent
  changes are explained in mutation-survivors.tsv.
* The MIDI shape baseline on 100,000 calls had medians of 5.07 ms
  Rust and 52.92 ms K. The Rust allocator recorded zero bytes during
  both timed loops. K borrowed 441 input and 256 output bytes. The
  hot path uses no dynamic K storage. The baseline excludes packing.
  The new nine-pair run measured 12.16 ms Rust and 149.94 ms K.
* The repository check passed all four stages, including 22 caps tests.

## Integration

The full check exited 1. Stock contract passed 2,276 and failed 115.
The adapter passed 2,275 and failed 116. Both ignored four tests.
Both runs passed 19/19 exact-agent-mcp tests. All stock failures
remained. The extra failure was the 10 ms Forma CPU budget at
tests/it/forma_rows_check.rs:478, which measured 12.514296 ms.
The previous stock run failed that test as well. Ten isolated
repeats per binary produced eight stock and ten adapted failures.
The difference remains unexplained. See research.md for commands.

The scoped failure lists and all six panic messages match after
normalizing thread IDs and test ordering. All three assigned test
files, core_runner.rs and the inline bake test module match the pin.

| Scoped tests | Passes per run | Failures per run |
|---|---:|---:|
| bake module | 4 | 0 |
| MIDI | 5 | 0 |
| Baked release | 2 | 1 |
| Refreshes | 2 | 5 |

The stock release test at line 134 retains the replaced record.
In refreshes.rs the overlay shows 0 instead of 1 at line 194, the
request repeats at 215, forced replacement fails at 242 and 310,
and line 291 reports ReplyRefused. See BLOCKERS.md for missing
providers and unreplayed paths.

## Remaining ownership

Rust still executes the session and its callbacks, materializes
component frames and style operations, shapes text and drives layout.
The missing theme, style tree and text measurement providers block the
remaining three source files. CLI command compilation, grants, test JSON and
live runner dependencies prevent full K replay of the three test
files. The scoped methods, state owners and check recipes are in
README.md. No shared schema change is requested.
