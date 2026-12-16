# Forma server lane

**Partial port. Keep shipping Rust.** The native adapter and stock
have the same failures. The integrated replacement remains blocked.

| Highest rung | Files | Assigned Rust lines |
| --- | ---: | ---: |
| 0 | 0 files | 0 |
| 1 | 7 replayed tests | 3,946 |
| 2 | 2 partial sources | 1,949 |
| 3 or 4 | 0 | 0 |
| Total | 9 | 5,895 |

No source file is complete. Counts describe the assignment. Coverage
is in examples/exact3/contract/cli/forma_server/coverage.csv in Laser.
The neighboring README and NOTES describe ownership by file.

## Verification

- Compiler 3214567e and base snapshot 007. Release K and Lean approved
  1,048 of 1,617 sites in the server, 73 of 98 in the history owner and
  643 of 1,207 in the parser and formatter. The slot selection
  library approved 61 of 91. The two Wasm replays
  approved 2,360 of 2,935 and 208 of 233. Residual checks remain enabled.
- All 230 checks passed on optimized native, ASan/UBSan, Pilot and
  Wasm. These include the original 173 Rust vectors and 43 private
  tests, five history tests and nine presentation and diagnostic tests.
  A separate last-ID test passed all three native test arms.
- Each of eight server operations, twelve command operations and
  three syntax operations passed one million seeded comparisons.
  All 38 binding bypasses and 38 right-answer replacements were
  detected. The staged Rust callers and parser conversion are pinned.
- Nine samples of 40 faults each gave 343 initial refusals. Follow-up
  tests caught 15 more. Two edits are equivalent. One initial value
  is overwritten. The other tests zero on a path that returns a
  positive count or -1. The first server run reported "Mutation
  survivors require review. See oracle/mutations/." The last-ID test
  rejects both possible operator positions for its missed edit.
  The diagnostics follow-up ran 21 variants, including all 19
  potentially slow checks. It requires a test result from Wasm.
  No timeout is counted as a rejection. See oracle/diagnostics_review.json.
- The unmodified selection passed 79 of 79 on stock and on the
  expanded adapter. Of those, 73 enter the adapted binary. Six
  separate native replays cover the library-only cases. The base
  test passes three K-parsed designs to Rust check_design.
  K selects the chains in both timing tests. In three import cases
  it supplies six starting designs to Rust importers and parses six
  edited designs for comparison. Rust retains the CSS and JSON import,
  edit and compile steps. An additional test matches Rust's selected
  refusals for six touched-name sets. See assigned_replay for the split.
- Both full Cargo runs exited 101. Contract passed 2,274, failed 117,
  ignored two and aborted one. The dependent exact-agent-mcp passed
  19 of 19 in each. Retrying all 517 unreported cases isolated the
  same stack overflow. No failures were added or removed. The exact
  names, commands and error excerpts are in evidence.json. Both runs
  reported

      fatal runtime error: stack overflow, aborting
      error: test failed, to rerun pass `-p contract --test it`

  The isolated case is stack_depth::deep_whens_fit_a_small_stack.
  The earlier gate returned "Rung 3 failed. See evidence.json for
  stock and adapted results." The full ./check.sh run passed the regression
  comparison by name and recorded integrated=false.
- The alternating reader sample used eleven pairs after warmup.
  Median K plus adapter time was 1.99 times shipping Rust, with a
  paired range of 1.50 to 4.47. The second Rust arm ranged from
  0.54 to 1.01 times Rust. For a 101-byte line Rust retained 101
  bytes and K retained 102 plus 12 cursor bytes. This is a regression.
  No integrated speed or memory parity claim is made.
- Across 11 pairs after warmup, K history took 2.10 times the
  extracted Rust code (range 1.61 to 2.90). Rust control ratios
  ranged from 0.47 to 1.78. Peak process RSS for the 4,096-issue
  sample was 7,503,872 bytes for K and 3,899,392 bytes for Rust.
  See history-baseline.json. Keep shipping Rust.
- The path sample took 1.27 times Rust at the median across 11 pairs,
  range 0.91 to 2.12. The second Rust arm ranged from 0.79 to 1.12.
  Peak process RSS was 3,145,728 bytes for K and 2,736,128 bytes
  for Rust. See path-baseline.json.
- An earlier program startup stall cleared on retry. See
  oracle/interruptions.json for the interrupted adapter, mutation and
  unit checks and the early sweep misses. Three npm runs passed caps,
  22 tests and issue format, then reported
  "LLP references and metadata: spawnSync python3 ETIMEDOUT".
  The 60-second gate took 60.16, 60.02 and 60.01 seconds. The standalone
  reference check passed 337 LLP documents and 2,373 references.
  A fresh npm run on the merged tree passed budgets, 22 of 22 tests
  and issue formatting, then hit the same timeout at 60.01 seconds.
  Running python3 -B ref-check separately passed 337 LLP documents
  and 2,477 references in 74,549 files with no errors or unchecked
  references.
  git diff --check against origin flags "new blank line at EOF" at
  vendor/forma_emit/arguments.lsrk:63. It is a verified unchanged copy.

The Rust tree is a source snapshot. An extra git rev-parse HEAD
probe there returned "fatal: not a git repository". Pin verification
uses EXACT3_PIN from the lane environment. All seven unmodified test
paths were compared by content. The reference executable was built
with rustc 1.100.1 and Cargo offline and locked.

## Changes by file

| Assignment | Evidence after the change |
| --- | --- |
| forma_serve.rs | Partial at rung 2. K retains the client, name prefix, counter, sorted receipt records and inverse payloads. Rust lends a selected entry to the editor. |
| forma_serve_base.rs | Raised from 0 to 1. The K grammar supplies the direct checker input. All five cases enter K. |
| forma.rs | Partial at rung 2. K parses and formats local designs, orders Unix paths, selects errors and IR sections and writes check summaries and eval lines. |
| forma_serve_slots.rs | Raised from 0 to 1. K indexes and selects reachable chains in both timing cases. All twelve cases enter K. |
| forma_cli.rs | Raised from 0 to 1. K parses starting and edited designs in three direct import cases. All ten cases enter K. |

The four other test files remain replayed at rung 1. The two source
rows are held by distinct producer gaps. The 1,436-line server
needs cli_recheck to tie a checked snapshot to its retained walk.
The 513-line CLI needs cli_params_of_in for its app and package graph.
See repro/server.lsrk and repro/params.lsrk. These counts are file
sizes, including the portions already exercised in K.

## Remaining work

The CLI still needs the app params loader, full emitter, compiler and
overlay providers. The server needs the watcher, checker, views,
editor and loaded graph. The Rust stand-ins also supply locks, startup
validation, journal decoding, snapshots, method JSON and replies.
Rust still serializes IR and supplies CSS values. Segmentation over
u32 packet sizes and counter exhaustion still need work. See BLOCKERS.md and repro/.

Once the producers can join, repeat the full comparison with the Rust
bodies removed. The dependent currently tests the library only. The stock failures and stack overflow need
resolution before rung 3. Profile the integrated subsystem separately.
The lane disallows reviewers, leaving Astra, Fable and Neon seats open.
