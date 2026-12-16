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
K now builds document pages, links children across them and chooses
the next node and parent in both the paged and wide paths. Rust retains
the typed loans, page directory, outer grid traversal and assembly of
strings and merged declaration runs. See research.md for the sizes tested.

The source, checks and evidence are under
`examples/exact3/layout/corpus/computed/` on the lane branch.
The full gate is `./check.sh`. The lane uses the compiler selected by
lane-env.sh, 3214567e49a7c269f30b969994aa3e2fde1541a2, Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f and rustc 1.100.1.

## Results

* 1,086 regenerated Rust records matched the committed vectors,
  including 29 pairs for agreement. All 1,108 tests passed on optimized
  native, ASan/UBSan, Pilot and Node Wasm. A second replay in a
  scratch copy with LANE_ROOT and RUST_TREE unset passed all 1,108
  cases on both native builds and Pilot.
* Lean approved 1,666 of 2,322 native sites with 656 residual and
  3,307 of 4,053 Wasm replay sites with 746 residual.
* Native comparisons ran one million inputs each for agreement, repeat
  expansion, browser values, aspect ratios, line heights, measurement by kind, UTF-8
  suffixes and declaration maps, plus 20,000 authored decimals. The
  adapter matched Rust on 131,072 writer fields, 1,771 generated nodes,
  64 projected declaration samples, 44 threshold trees and three child
  process reply cases.
* Windowed agreement and repeat expansion each matched one million
  inputs. K matched a Rust traversal on one million generated documents.
  All 32 adapter cases passed. The streaming check matched
  4,295,098,367 emitted bytes against a period derived from Rust.
* The gate refused all 44 seeded K cases and 22 adapter bypasses.
  The four mutations of page_walk.lsrk each failed a named test.
  The first sweep exposed missing cases for adjacent duplicate kinds
  and an invalid row ID. Both now fail test_lc_document_shape.
  The original 12 files retain 47 refusals and one documented
  equivalent from their earlier 48 samples. The checker verifies
  both the original and expanded joins separately.
* The first page-link bypass probe swapped edges on an empty leaf
  and panicked with `index out of bounds: the len is 0 but the index
  is 0`. It now changes only a page with two or more links. The
  corrected probe exercises a real sibling swap. Earlier audit
  exclusions are in AUDIT-RESPONSE.md.
* The lead's `./check.sh joined` passed on a scratch copy of the
  corpus with 16 groups, 194 sources and 34 record imports. The lead's
  files and previous evidence were left in place.
* The repository check passed all 22 caps tests, issue formatting
  and validation of 2,549 references in 337 LLP documents and the
  wider source tree. No reference was left unchecked.
* The earlier baseline of seven alternating agreement pairs after warmup measured a median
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
