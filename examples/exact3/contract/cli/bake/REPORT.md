# Contract CLI bake group

Work is blocked short of rung 3. The group has 21 K writers in 18
implementation files. The Rust pin is fa6a2bcc and the compiler is
91ed8193. The full commits and commands are in evidence.json.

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

* 1,455 harvested Rust vectors and 74 K guards passed the three
  arms of laser test, 1,529 in total. WebAssembly passed the same
  1,455 answers plus malformed input and storage checks. Each
  optimized build recorded 878 Lean approvals and 668 residual sites.
* The generated run compared 25,000,000 native results in 1,000,000
  seeded rounds. All 21 adapter bypasses and 31 named K faults failed
  the required comparisons. Counts cover calls including repeated inputs.
* On compiler 91ed8193, kmutate tried 40 changes in each of 18 files.
  The tests rejected 689 immediately, 22 on Wasm recheck and one
  in a native sparse-memory test. The eight equivalent changes are
  explained in mutation-survivors.tsv. [The response](AUDIT-RESPONSE.md)
  maps the audit findings to regressions and links to the raw logs.
* The full run used an archive of d105bf59d. The expanded Wasm guards
  and native size checks added during the run passed separately on
  the final files. All K implementation files, Rust vectors and
  adapters are identical between these revisions.
* The MIDI shape baseline on 100,000 calls had medians of 5.07 ms
  Rust and 52.92 ms K. The Rust allocator recorded zero bytes during
  both timed loops. K borrowed 441 input and 256 output bytes. The
  hot path uses no dynamic K storage. The baseline excludes packing.
  The new nine-pair run measured 7.96 ms Rust and 105.75 ms K.
* The repository check passed all four stages, including 22 caps tests.

## Integration

The full check exited 1. Both stock and adapted contract runs passed
2,275, failed 116 and ignored four. No failure was added or removed.
Both runs passed 19/19 exact-agent-mcp tests. The 10 ms Forma CPU
budget at tests/it/forma_rows_check.rs:478 failed in both runs,
at 13.233505 ms stock and 11.749919 ms adapted.
See [evidence.json](evidence.json) for the failure lists.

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
