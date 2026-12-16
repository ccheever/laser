# Dispatch lane handoff

Experimental. Keep shipping Rust. The eight files cover 4,708 physical
lines. A partial source file contributes its file size to the ledger,
not a claim that all its statements have been replaced.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 1 | 2 | 1,816 | Partial regression and followup tests |
| 2 | 6 | 2,892 | Three partial source files and three replayed test files |
| 3–4 | 0 | 0 | No dependent or independent review |

## Rows raised

- hourly/platform_tests.rs moved from partial rung 1 to replayed rung 2
  (312 lines). Five cases reach K command grouping. Two previously
  stopped in Rust unit validation. The additional overlay uses the
  lead's K settings and publisher checks. Disabling either made its
  corresponding original test fail.
- hourly/tier_tests.rs moved from partial rung 1 to replayed rung 2
  (452 lines). Eight cases reach K dispatch. The blocking daily case
  now exercises the lead's K definition check. It failed with that
  operation disabled. The trace producer remains Rust.

The existing tests/subset.rs row stays replayed at rung 2. All three
cases passed. oracle/test-routes.json lists the K path for each of
the 19 cases across these three test files.

## Source changes

- hourly.rs now uses K to select rows, establish trace membership,
  collect ordered publisher counts, pending and awaited rows, preserve
  processor and quiet sum bits, charge work and bound log tails.
- hourly/subset.rs now uses one K call for positions, selection,
  publisher dependencies, closure and flags. K produces the complete
  digest stem and tier errors, including Unicode debug escapes.
- hourly/deadlines.rs now uses K for cold resource detection, duration
  extrema, wrapper comparisons, environment defaults and diagnostics,
  failure status, excerpt and timeout projections.

## Check results

Rust fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, rustc 1.100.1 and
Laser 3214567e49a7c269f30b969994aa3e2fde1541a2 on arm64 Darwin.
Integration branch 31a620780c. No Rust pin or compiler changes.

The unchanged pre-edit run failed with 59 stock passes and 57 adapter
passes. Its failure sets differed by two. See oracle/pre-steer.

The post-edit group check passed the failure-set comparison. Stock
and combined adapter each ran 64 cases with 59 passes, two failures
and three ignored. Both failed the fixed-target inventory and the
extraction-row count (two instead of three). See oracle/failures.log
and oracle/integration.json. The two focused overlays passed five
cases each. One additional live-target fixture passed. The units
overlay passed three validation cases and detected all three bypasses.

- The twelve-fragment Lean builds for native and Wasm each approved
  1,835 sites with 1,420 residual checks. The unchanged core, owner
  and projection counts were stable.
- Native O3, ASan/UBSan and Pilot each passed 163 differential cases,
  184 owner tests, two projection tests and seven additional tests.
  No entry errors. Production Wasm passed the 163 vectors and guard
  probes. The optimized native archive passed 1,000,000 generated
  iterations across 14 comparisons. See evidence.json for the seed.
- All 32 counter checks passed across four combinations of rustc
  overflow checks and debug assertions. The original 19 named changes
  were refused. Of 82 sampled mutations, 65 failed immediately, 15
  failed follow-up probes, one timed out and one was equivalent. The
  first nonterminating selection mutant was stopped manually. A bounded
  rerun confirmed the timeout in five seconds.
- All five disabled-operation probes and all 30 original-body
  substitutions were detected. The latter monitor successful binding
  returns per changed method and pin the installed body and projection
  hashes to detect an adapter that discards a K answer.

## Performance

The median ratio for integrated selection was 14.71 times shipping
Rust. All 21 pairs favored Rust. The K input catalog used 29,608 bytes
of words and 2,882 bytes of text before command and request names.
The combined benchmark process reached 39,092,224 bytes maximum RSS.
The earlier 21-pair closure measurement was 1.67% slower than packed
Rust and 48.91% faster than shipping Rust by median paired time. Both
closure ranges spanned a slowdown. No parity or adoption claim.
See research.md and oracle/selection-bench.csv for scope and uncertainty.

## Blockers

Replay must supply the worker layout. Defects must supply wrapper
allowances. The shared catalog rejects 65,536 rows. Rust still handles
record serialization and publication, traces and worker execution.
Private artifacts and gate evaluation block full regression and
followup replay. The parent check fails before compilation on
`AssertionError: ('inventory', 'rows in both ledgers')`. The lead
owns that ledger. There is no dependent of exact-loop. The lane
prohibits independent reviewers. See BLOCKERS.md, repro/ and NOTES.md.

## Repository gate

Both staged `npm run check` attempts reached the 60-second limit during
LLP reference checking. The budgets, all 22 caps tests and issue format
passed in both. The standalone `python3 -B ref-check` passed with 337
LLP documents, 2,475 references in 74,541 files, zero errors and zero
unchecked. The aggregate gate remains timed out.
