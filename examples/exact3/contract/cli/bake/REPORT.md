# Contract CLI bake group

Work is blocked short of rung 3. The group has 15 K writers in 12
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

* 632 Rust vectors passed native optimized, ASan/UBSan, Pilot and
  Wasm. All 18 named faults failed a three-way replay assertion.
  Both builds recorded 766 Lean approvals and 629 residual checks.
* Of 480 kmutate faults, 455 were refused in the retained campaigns
  and another 18 on retest. Seven output-equivalent changes are
  explained in mutation-survivors.tsv.
* The MIDI shape baseline on 100,000 calls had medians of 5.07 ms
  Rust and 52.92 ms K. The Rust allocator recorded zero bytes during
  both timed loops. K borrowed 441 input and 256 output bytes. The
  hot path uses no dynamic K storage. The baseline excludes packing.
* The repository check passed all four stages, including 22 caps tests.

## Integration

The full check exited 1. Both stock and adapted contract runs passed
2,275 tests, failed 116 and ignored four. The failure lists were
identical. The six failures in scope also matched by location and
panic text after ignoring thread IDs and test ordering. Both runs
passed all 19 tests in the exact-agent-mcp dependent. The assigned
test files and tests/support/core_runner.rs in the adapted tree
compared byte for byte with the pin.

| Scoped tests | Passed in each run | Failed in each run |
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
The missing style-tree, patch and layout integrations block the
remaining three source files. The compiler, grants, test JSON and
live runner dependencies prevent full K replay of the three test
files. The scoped methods, state owners and check recipes are in
README.md. No shared schema change is requested.
