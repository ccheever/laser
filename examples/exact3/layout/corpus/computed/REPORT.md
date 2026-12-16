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
computed rows and four border companions. It renders typed lengths,
grid tracks, alignments, used line height, text and percentages, normalizes browser
values, schedules parent reads, builds declaration and scroll controls
and compares observations. It owns bounded node and property tables,
declaration ordering and browser session transitions. The adapter packs
live fields, converts private percentage words, manages Rust callbacks
and invokes Node::computed and Browser. Large inputs use borrowed windows.
Rust holds the outer grid and typed node stacks and assembles strings
and merged runs. See AUDIT-RESPONSE.md for the sizes tested.

The source, checks and evidence are under
`examples/exact3/layout/corpus/computed/` on the lane branch.
The full gate is `./check.sh`. The lane uses the compiler selected by
lane-env.sh, 3214567e49a7c269f30b969994aa3e2fde1541a2, Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f and rustc 1.100.1.

## Results

* 1,086 regenerated Rust records matched the committed vectors,
  including 29 pairs for agreement. All 1,104 tests passed on optimized
  native, ASan/UBSan, Pilot and Node Wasm.
* Lean approved 1,535 of 2,103 native sites with 568 residual and
  3,041 of 3,679 Wasm replay sites with 638 residual.
* Native comparisons ran one million inputs each for agreement, repeat
  expansion, browser values, aspect ratios, line heights, measurement by kind, UTF-8
  suffixes and declaration maps, plus 20,000 authored decimals. The
  adapter matched Rust on 131,072 writer fields, 1,771 generated nodes,
  64 projected declaration samples, 44 threshold trees and three child
  process reply cases.
* Windowed agreement and repeat expansion each matched one million
  inputs. All 22 large adapter cases passed. The streaming check matched
  4,295,098,367 emitted bytes against a period derived from Rust.
* The gate refused all 38 seeded K cases and 19 adapter bypasses.
  All twelve per-file samples were regenerated. Of 48 mutations, 47
  failed a named test and one signed-format flag change is equivalent.
  See mutation-survivors.tsv and oracle/mutation-sample.tsv.
* A preliminary check finished integration before the last refreshed
  sample was ready. It exited 1 with `Stale mutation sweep for
  session_driver.lsrk (tests)`. The rerun verified all twelve inputs.
  AUDIT-RESPONSE.md details that run and the invalid syntax sample
  excluded by the missing-witness check.
* The lead's `./check.sh joined` passed on a scratch copy of the
  corpus with 16 groups, 191 sources and 34 record imports. The lead's
  files and previous evidence were left in place.
* The repository check passed all 22 caps tests, issue formatting
  and validation of 2,478 references in 337 LLP documents and the
  wider source tree. No reference was left unchecked.
* Seven alternating agreement pairs after warmup measured a median
  10.84 ms for K and 15.63 ms for Rust per 35,000 calls. Both median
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
