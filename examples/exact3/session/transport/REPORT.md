# Session transport at the Exact3 pin

All seven assigned files reached rung 2. The integrated comparison
ran through the adapter. The unfiltered package failed on both builds,
so no file gets rung 3.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 0 | 0 | |
| 1 | 0 | 0 | |
| 2 | 7 | 1,953 | 2 partial source files with 252 lines and 5 replayed test files with 1,701 lines |
| 3 | 0 | 0 | Blocked by stock failures |
| 4 | 0 | 0 | Reserved for the coordinator |

K derives Unix socket and directory names, walks prefixes, issues file
and stream operations, orders client calls, publishes checkpoints and
records refusals. Rust still manages storage growth and OS resources,
performs the canonical-root short circuit and bridges typed Engine and
session API calls. The aggregate refusal buffer is limited to u32
indices. See the interface table in README.md.

## Evidence

- Native64 and wasm32 each passed Lean verification with 77 approved
  sites and 50 residuals. The eight-group scratch assembly verified on
  both targets with 3,436 of 5,740 sites approved.
- The 101 portable checks plus 443 observed client calls passed on
  optimized native, sanitized native, Pilot and wasm32. The frozen
  544 also passed with an absent Rust source path. The optimized path
  comparison passed 23 filesystem cases and one million seeded pairs
  for each of three operations. Cargo matched 51 line and 31 path rows.
- All 30 targeted mutations and 22 binding faults were rejected. The
  default sweeps rejected 39 of 40 client edits and 38 of 40 directory
  edits. The three equivalent comparisons are in mutation-survivors.tsv.
- Each Cargo build passed 35 enabled cases across the five targets
  and one explicitly selected browser case. A separate K registry run
  repeated all four lease cases. The registry-only cases have no client
  calls. The dependent exact-session-host-engine passed 14 of 14 on
  each build.
- Both unfiltered exact-session builds passed 432, failed 11 and
  ignored 73. Both returned 101. Neither side added a failing case.
  The package comparison returned 1. See BLOCKERS.md and the stock
  and rung3 failure output in evidence.json.
- The nine paired samples of 8,192 socket lookups gave a median paired
  difference of +10.58% for K. Each process peaked at 1,572,864 bytes.
  The quartiles span zero and the Rust control varied considerably.

Repository checks passed all 22 budget tests, issue formatting and
2,290 references across 337 LLP documents. The five linked test files
matched the pinned originals byte for byte. Git's whitespace check
flags a trailing blank line in vendor/host/vendor/diag/sha.lsrk.
The vendor copy preserves the host source unchanged.

The measurements in bench.json and the evidence were collected in
separate stages. The full check runs them serially except that the
benchmark and kmutate sweeps have their own entry points. Build
products and original Cargo logs remain in scratch. The checkout
contains the vectors, harness and failing output.

The next integration step is to rerun the unchanged suite after the
out-of-scope fixture and application failures are addressed at a new
pin. The lead can include the renderer as described in NOTES.md.
