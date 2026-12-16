# Session launch group

The full check exited 1 on the pinned session tests. The source rows
remain partial. No row qualifies for rung 3.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 1 | 803 | origin_module.rs stops at its wait |
| 1 | 0 | 0 | |
| 2 | 7 | 3,556 | 2 partial sources and 5 replayed test files |
| 3 or 4 | 0 | 0 | |

The assignment totals 8 files and 4,359 physical lines. The partial
files account for 1,518 lines. File counts do not imply every line
runs in K. The Rust workspace remains unchanged.

## Ownership

In lib.rs K took over the sorted attachment map, slot reuse, directory
traversal and unwind, the scene cursor, raw gap arithmetic and Unix time
and socket extension formatting. The host lends stream and directory
handles. The close formatter and sequence admission now follow Rust's
overflow setting.

In startup.rs K took over suite miss, hit, publication and preservation
of the first plan. The adapter retains only the actual provider objects
for that cache. No coverage rung changed.

## Checks on 3214567e

* The four builds passed 121 cases each on Pilot, native O3, ASan with
  UBSan and wasm32. All 93 frozen observations matched. Lean approved
  116 sites and left 67 residual on each target. The nine-group builds
  approved 4,096 sites with 2,727 residual each.
* One million scene comparisons included 125,189 raw gap comparisons.
  One million close reports, one million operations on the ordered
  stream table, one million suite launches in the OnceCell model,
  100,000 queue changes and one million generated cases
  per byte entry matched. The two independent overflow settings matched.
* All 40 ABI skips and 28 targeted faults were rejected. The eight
  changed public functions each rejected a skip and a post-call stock
  substitution. A separate private cache control forced recompilation
  in a live test and caught both bypasses. Samples rejected 308 of
  313 mutations initially and 310 after retests. The three equivalent changes have explanations
  in mutation-survivors.tsv.
* Both unmodified session runs passed 248, failed 195 and ignored 76.
  Failure names and multiplicities matched. All six close cases passed. The real dependent exact-session-host-engine
  passed all 14 cases in each configuration. The lane fixture runs
  passed 43, failed one and ignored one each.
* The pre-edit check and failed command output are preserved in
  oracle/baseline/before.json. The latest full evidence is in
  evidence.json. The 12 paired digest rounds in bench.json have a
  combined peak of 1,654,784 bytes and medians of 19.88 ms for Rust,
  20.07 ms for K and 19.69 ms for the Rust repeat.
* The repository check passed in 26.12 seconds, including all 22
  regression checks and the LLP reference check.

## Blockers

* lib.rs needs lifecycle support for captured foreign operations and
  providers for resident, hosting and origin. Rust still handles
  engine traits, typed payloads, serde Request and Reply, threads,
  native channels, file and socket effects and part of dispatch.
* startup.rs still relies on the typed Contract plan and source map,
  provider loans, prepared collection, CoreEngine and carrier providers.
* origin_module.rs expects a process refusal but the fixture's app.ts
  selects inline Ibex. Both runs time out before the Calls assertion.
  The unmodified fixture helper also writes outside the allowed lane.
  The supplemental run redirects only that helper in scratch.

BLOCKERS.md gives reproducers and exact compiler diagnostics.
NOTES.md lists the interfaces needed from the lead.

A separate origin_module diagnostic reached Calls after the timeout.
Stock and linked each returned one answered call and closed normally.
The original failing test remains unchanged and uncredited.
