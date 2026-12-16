# Computed group report

Only layout/corpus/src/computed.rs and observe.rs are assigned here.
Both compile exclusively in the test configuration. Both remain partial
at rung 2. Neither row was raised. NOTES.md lists the missing operations
for the lead.

| Highest verified rung | Files | Rust lines |
|---|---:|---:|
| 1 | 0 | 0 |
| 2 | 2 | 1,258 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

## Work delivered

K builds both field banks, resolves 76 labels and dispatches all 72
computed rows and four border companions. It
renders typed lengths, grid tracks, alignments, text and percentages,
normalizes browser values, schedules parent reads, builds declaration
and scroll controls and compares observations. It now owns property,
node and declaration storage and directs browser session transitions.
The adapter packs live layout fields, converts private percentage
words, manages Rust callbacks and invokes Node::computed and Browser.

The source, checks and evidence are under
`examples/exact3/layout/corpus/computed/` on the lane branch.
The full gate is `./check.sh`. The lane uses the compiler selected by
lane-env.sh, 3214567e49a7c269f30b969994aa3e2fde1541a2, Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f and rustc 1.100.1.

## Results

* 1,057 regenerated reference records matched the committed vectors.
  With fourteen K boundary and misuse tests, all 1,071 passed on each of
  optimized native, ASan/UBSan, Pilot and Node Wasm.
* Lean approved 1,252 of 1,724 native sites with 472 residual and
  2,629 of 3,154 Wasm replay sites with 525 residual.
* Native grammar and numeric probes ran a million inputs in each of
  seven categories plus 20,000 authored decimals. The adapter agreed
  on 131,072 writer fields, 1,771 generated nodes, 64 projected
  declaration samples, 44 threshold trees, one million declaration
  maps and three child process reply cases.
* The gate refused all 36 seeded K faults and 19 adapter bypasses.
  The six edited K files refused 23 of 24 sampled mutations. Across
  all row runs, including six unchanged files with earlier samples,
  46 of 48 were refused. Two equivalent comparisons survived. The analysis
  is in mutation-survivors.tsv and the sample is in oracle/mutation-sample.tsv.
* The lead's `./check.sh joined` passed on a scratch copy of the
  corpus with 16 groups, 161 sources and 28 record imports. The lead's
  files and previous evidence were left in place.
* The repository check passed all 22 caps tests, issue formatting
  and validation of 2,371 references in 337 LLP documents and the
  wider source tree. No reference was left unchecked.
* Seven alternating agreement pairs after warmup measured a median
  20.55 ms for K and 17.89 ms for Rust per 35,000 calls. Both median
  process peaks were 11.25 MiB. The raw samples are in bench.json.

## Integration and blockers

The offline, locked release suites returned the same exit code 101,
failed test name and diagnostic. The group gate accepts equality
with stock and records rung3.passed as false. No fixture was refreshed.

| Suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Corpus, stock and adapter each | 304 | 1 | 130 |
| Parity, stock and adapter each | 161 | 0 | 39 |

All three computed tests passed through K. The corpus binary has no
Cargo dependent. Parity directly consumes box_page.rs only. The failing
test in both runs is `controls::paragraph_edges::paragraph_edges_match_the_browser`.

```text
controls-paragraph-line-edges-differing.tsv is not the list the controls give; refresh it with EXACT_CONTROLS_REFRESH=1 and read the change
not kept: 8 rows
nested 2 space continues false Rtl BreakSpaces 30px	1 pieces 3 2
nested 2 space continues false Rtl BreakSpaces 40px	1 pieces 3 2
nested 2 space continues false Rtl BreakSpaces 50px	1 pieces 3 2
nested 2 space continues false Rtl BreakSpaces 80px	1 pieces 3 2
nested 3 space continues false Rtl BreakSpaces 30px	1 pieces 3 2
nested 3 space continues false Rtl BreakSpaces 40px	1 pieces 3 2
nested 3 space continues false Rtl BreakSpaces 50px	1 pieces 3 2
nested 3 space continues false Rtl BreakSpaces 80px	1 pieces 3 2
kept and gone: 0 rows
```

All 18 live browser tests in observe.rs remain ignored. The upstream
browser-v2.mjs check exited 1 with `error: Set EXACT_WPT_DIR to the
pinned web-platform-tests checkout`. The pinned Ahem font is missing.
The driver also requires Chrome for Testing 156.0.8078.4. No browser
was installed or downloaded. Deterministic capture fixtures test the
comparison routines only.

Outstanding integration needs a live K style provider with private
field transport, pinned browser assets, a clean stock suite and an
actual consumer of these test-only paths. See BLOCKERS.md and the
group research.md for the ABI bounds, failed intermediate checks,
repairs and remaining limitations.
