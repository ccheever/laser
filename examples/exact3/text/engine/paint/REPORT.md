# Text engine paint handoff

No row was raised. The adapter now calls the published shared K
implementations for all 13 interfaces listed for paint. Four files
still depend on host storage or operations. Keep shipping Rust.
The local branch is lane/text-engine-g-paint.

| Highest rung and status | Files | Physical lines |
|---|---:|---:|
| 3 complete, paint/ends.rs | 1 | 336 |
| 3 partial, paint.rs, paint/fast.rs, paint/alignment.rs, pieces.rs | 4 | 2,642 |
| 3 replayed, paint/tests.rs | 1 | 316 |
| 0, 1, 2 or 4 | 0 | 0 |
| Total | 6 | 3,294 |

Rung 3 covers the operations identified in coverage.csv. The common
inventory accepts the six physical line counts. Compiler
3214567e49a7c269f30b969994aa3e2fde1541a2, Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f and rustc 1.100.1
were used. The group files and evidence live under
laser/examples/exact3/text/engine/paint in this lane.

## Changes and blockers by row

1. **paint.rs, 1,276 lines.** K retains glyph chains, windowed cells,
   sources, levels, break and discretionary lookups, trim, wait state,
   leases and placement IDs. The lease protects the projection only.
   Rust still owns typed slots, prepared payloads, shaper effects and
   final line buffers. The lead needs a shared prepared loan, typed
   reply and cancellation hooks, and a transfer of the output payloads.
2. **paint/fast.rs, 619 lines.** K selects clusters, checks visited
   runs and safety words, keeps the first span inline and emits glyphs.
   Rust lends prepared glyphs, backs extra spans and projections and
   constructs an isolated shape on a cache miss. Persistent prepared
   range loans and the shaping constructor remain unavailable.
3. **paint/alignment.rs, 381 lines.** K requests rows, maintains the
   box stack and group index and resolves shifts. Rust still lends
   group storage and resolves authored percentages and Calc. The
   vendored layout API lacks resolve_length and its table.
4. **pieces.rs, 366 lines.** K owns the piece and descendant maps,
   interval logic, ordering and rectangles. Rust supplies growable
   member, part and run blocks and transfers retirement lists. The
   layout queue lacks an owned transfer and acknowledgement operation.
5. **paint/ends.rs, 336 lines.** The cursor requests one row at a time.
   K publishes the completed fit, places and hyphen through the shared
   trim once. Suppressing a step or returning zero cost fails the stock
   bounded-read test. The existing complete row retains its status.
6. **paint/tests.rs, 316 lines.** All four cases run unchanged through
   the adapter. They are included in the eight paint tests.

See NOTES.md under “For the lead” for exact interface requests,
BLOCKERS.md for diagnostics and repro/ for four minimal examples.
The portable count fell from 462 approved to 461 on different sites.
The native owner is verified separately.

## Checks

* Ten probes yielded 1,062 stock vectors. Each of native O3,
  ASan/UBSan, Pilot and Wasm ran 33 replay tests, three session
  tests and 13 owner and guard tests. Lean approved 461 sites with
  211 residual in the portable unit and 685 with 219 residual in
  the session unit on each target. TeInkBank had 209 approved and
  54 residual. The 90 floor comparisons with libm 0.2.16 matched.
* Five streams matched one million generated cases each. All 46
  targeted faults were refused. The edited files each received 40
  sampled mutations. Of those 200, 194 were refused after the added
  witnesses. Six equivalent cases are explained in mutation-survivors.tsv.
  Reusing only the 20 unchanged end and session samples gives 214 of
  220 refused in the full ledger.
* The stock and adapted runs each passed 81 active exact-text tests,
  three exact-text-balance tests and three ignored release cases.
  The joined run added 12 exact-text-typeset cases for 99 per build.
  The joined program has 1,689 symbols, 2,568 approvals and 1,335
  residual sites on each target. All 81 expected paint calls returned
  in both the individual and joined runs.
* For each of 57 portable and 24 owner entries the original witness
  failed on a skipped call and separately on an error after success.
  All 81 stock test substitutions passed the Rust witness and failed
  the return-marker check. This replaces the test result at the
  process boundary. R9 still lacks a typed stock answer substituted
  at every split operation. The generated tests cover families of
  operations. R11 coverage per entry and R12 equivalence at every
  host size and allocation limit remain unproven.
* The release bench matched every reference. Eleven pairs per pen
  direction gave median times with copy of 1.80 times Rust for LTR
  and 1.64 for RTL. The projection adds 32,768 bytes. Nine pairs of
  2,048 layouts took a median 3.07 times Rust for cached layout
  and 1.63 for mixed. Median peak RSS grew by 229,376 bytes for
  cached and was unchanged for mixed. See research.md and bench.json
  for ranges, controls and memory. Neither workload meets parity.

## Failed attempts and limitations

* The baseline joined test read a newer manifest after compilation.
  It reported “missing native K return” for te_ink_append, decorate,
  measure, open, pop, present and select. The rebuilt run includes all
  24 owner methods. The earlier inventory failure on src/bidi.rs is
  fixed by the lead. A subsequent join reported
  `production sources missing from joined program: ['itemize/buffer.lsrk']`.
  On this exact error the group join adds TeItemizeBuffer to the
  input list and repeats the full source check. No shared files changed.
* The initial numeric extent alias caused E0609 in walk.rs for above
  and below. The owner parser required fields before methods. A test
  constructor failed with “LSR0109 expected constructor field covered”.
  The corrected forms and remaining limits are in BLOCKERS.md.
* The original replay reported “unexpected exit 0 from $LASER test
  leading_count.lsrk” with 32 passing tests. An added width witness
  rejects it. An intermediate run reached “AssertionError” in
  oracle/finish.py at the comparison with mutation-sample.tsv while
  guard results were still being collected. The updated sample and
  survivor tables now include the isolated right-boundary case.
* Four full Unicode cases remain ignored. The subset corpus check
  reported `BidiCharacterTest.txt: FAILED` and
  `BidiBrackets.txt: FAILED open or read`. No external download.
* The lane excludes reviewers and remote commands. Astra 6.3,
  Fable and Neon seats remain open. No rung 4, push or adoption.

## Repository checks

The earlier repository gate twice reported “LLP references and
metadata: spawnSync python3 ETIMEDOUT” and “Gate exceeded its
60-second budget. 2 check(s) failed in 60.01s.” The separate
reference scan then passed 337 documents and 2,475 references.

The new `./check.sh`, `./check.sh joined` and `./check.sh bench` runs
passed from start to finish. The first repository check on this
revision hit the same 60.01 second timeout. The separate reference
scan passed. Retrying `npm run check` without changing its timeout
passed in 49.45 seconds, including seven budget categories, all 22
cap tests, issue formatting and 2,549 references in 83,077 files
across 337 LLP documents with zero errors or unchecked references.
The final handoff check matched all 81 input hashes, six physical
rows, both compiler and Rust pins, runtime call lists and layout
digests. The next step needs the shared payload interfaces described
in NOTES.md. Profile owner crossings before considering adoption.
