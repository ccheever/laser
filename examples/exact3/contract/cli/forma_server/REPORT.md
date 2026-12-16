# Forma server lane

**Partial port. Keep shipping Rust.** The native adapter and stock
have the same failures. The integrated replacement remains blocked.

| Highest rung | Files | Assigned Rust lines |
| --- | ---: | ---: |
| 0 | 3 partial tests | 1,214 |
| 1 | 4 replayed tests | 2,732 |
| 2 | 2 partial sources | 1,949 |
| 3 or 4 | 0 | 0 |
| Total | 9 | 5,895 |

No source file is complete. Counts describe the assignment. Coverage
is in examples/exact3/contract/cli/forma_server/coverage.csv in Laser.
The neighboring README and NOTES describe ownership by file.

## Verification

- Release K and Lean passed. Native approval was 982 of 1,518 sites,
  with 536 checks retained. The wasm32 replay approved 2,155 of
  2,696, with 541 retained. Compiler 3214567e and base snapshot 007.
- All 173 Rust vectors and 43 private tests passed under optimized
  native, ASan/UBSan, Pilot and Wasm. All 19 default-return binding
  controls were detected. They establish that each binding affects a
  result, without certifying the entire Rust adapter.
- Forty seeded changes per K file gave 227 initial refusals, 12 more
  caught by follow-up tests and one equivalent initialization. No
  timeouts. See oracle/mutations, oracle/reviewed.json and
  mutation-survivors.tsv.
- The unmodified selection passed 79 of 79 on stock and on the
  expanded adapter. Of those, 73 enter K. All 52 cases in four files
  do so. Only the native adapter ran these full tests. Three CLI
  import cases, one standalone check and two slot timings call library
  APIs directly.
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
validation, journal decoding, snapshots, inverse payloads, method JSON
and replies. Unusual Unix path spellings, segmentation over u32 packet
sizes and full adapter substitution controls remain unverified.

Once the producers can join, repeat the library-only cases and the
full comparison with the Rust bodies removed. The dependent currently
tests the library only. The stock failures and stack overflow need
resolution before rung 3. Profile the integrated subsystem separately.
The lane disallows reviewers, leaving Astra, Fable and Neon seats open.
