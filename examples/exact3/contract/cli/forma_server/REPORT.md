# Forma server lane

**Partial port. Keep shipping Rust.** The native adapter and stock
have the same failures. The integrated replacement remains blocked.

| Highest rung | Files | Assigned Rust lines |
| --- | ---: | ---: |
| 0 | 1 partial test | 314 |
| 1 | 6 replayed tests | 3,632 |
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
  expanded adapter. Of those, 73 enter the adapted
  binary. A separate native replay of the original direct check
  passed three K-parsed designs to Rust check_design. The result
  plus the two direct timing tests covers 76 cases and all 69 in
  six files. An additional test matches Rust's selected refusals for
  six touched-name sets. Three import cases still run only in Rust.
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
  stock and adapted results." The final check.sh collect passed the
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
  git diff --check against origin flags "new blank line at EOF" at
  vendor/forma_emit/arguments.lsrk:63. It is a verified unchanged copy.

The Rust tree is a source snapshot. An extra git rev-parse HEAD
probe there returned "fatal: not a git repository". Pin verification
uses EXACT3_PIN from the lane environment. All seven unmodified test
paths were compared by content. The reference executable was built
with rustc 1.100.1 and Cargo offline and locked.

## Remaining work

The CLI still needs the app params loader, full emitter, compiler and
overlay providers. The server needs the watcher, checker, views,
editor and loaded graph. The Rust stand-ins also supply locks, startup
validation, journal decoding, snapshots, method JSON and replies.
The history owner now retains the client, counter, issued directory
and inverse payloads. Rust converts a selected entry to editor input.
The CLI now uses K for local parse, format, path keys, eval lines,
the check summary, diagnostic filtering and IR section selection.
Rust still serializes IR and supplies CSS values. Segmentation over
u32 packet sizes and counter exhaustion still need work. See BLOCKERS.md and repro/.

Once the producers can join, repeat the full comparison with the Rust bodies removed. The dependent currently
tests the library only. The stock failures and stack overflow need
resolution before rung 3. Profile the integrated subsystem separately.
The lane disallows reviewers, leaving Astra, Fable and Neon seats open.
