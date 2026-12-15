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

The original contract pin passed 2,275 tests, failed 116 and ignored
four. The dependent exact-agent-mcp passed all 19. The adapter run is
in progress. The three assigned Rust test files and core_runner.rs
in the adapted tree compare byte for byte with the pin.

The stock release test at line 134 retains the replaced record.
In refreshes.rs the overlay shows 0 instead of 1 at line 194, the
request repeats at 215, forced replacement fails at 242 and 310,
and line 291 reports ReplyRefused. See BLOCKERS.md for missing
providers and unreplayed paths.
