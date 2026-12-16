# Browser and capture group

## Coverage

Three partial paths have evidence at rung 2. That is 906 source lines
and 214 test lines. Rungs 0, 1, 3 and 4 have zero paths and zero lines.
The original Rust files and tests stay unchanged in the reference.

| Pinned Rust file | Lines | Evidence | Open work |
|---|---:|---|---|
| browser.rs | 393 | K child state, request and typed reply codecs, JSON and frame diagnostics | Live scripts, Rust I/O diagnostics and Value conversion |
| captures.rs | 513 | K document regeneration, paired parsing, assembly, rotation, sampling, drift and staged file operations | Real browser observations, Rust record and validation drivers |
| captures_tests.rs | 214 | Six of seven unchanged tests passed through the adapter | Ignored live rotation case |

The K group uses base 007 and the existing frames, styles and generator
interfaces. The shared digest guard discrepancy and local span writer
are documented in NOTES.md. No fixture or compiler change is required
to run the offline differential.

## Checks

The full command is `./check.sh`. See evidence.json for the pins, inputs,
commands and result counts. The benchmark has its own `./check.sh bench`
command and paired raw samples in bench.json.

- 415 records, 429 tests passed on each of native O3, ASan/UBSan, Pilot
  and Wasm. Native Lean approved 3,024 of 4,689 sites with 1,665 residual.
  Wasm including replay approved 3,668 of 5,371 with 1,703 residual.
- The joined production build used the lead's manifest order, shared
  modules and bytewise deduplication in scratch. Both targets built
  with 157 sources, 8,986 of 11,988 sites approved and 3,002 residual.
  The optional `./check.sh joined` reads all 19,000 rows through Wasm
  with the default stack and checks each seed, tag, development box
  count and held-out digest span.
- Seven million seeded native inputs, 19,000 document keys, 9,500
  development rows, 952 rotation selections and 14 scripted child
  traces matched. The deliberate runtime field-parser bypass failed.
- All 41 targeted mutations failed their witnesses. The separate
  kmutate sample refused 39 of 40 with zero timeouts. Its one equivalent
  survivor is documented in mutation-survivors.tsv.
- Synthetic release CLI runs matched 362 requests, the initial drift
  report, 28 files containing 19,000 rows and the subsequent successful
  recapture of 608 documents at rotation 31. Only private copies were
  rewritten. This check uses generated rectangles and no live Chrome.
- Nine 2,000-iteration codec pairs gave medians of 213.1 ms for Rust,
  181.0 ms for its control and 99.2 ms through K. All median process
  peak RSS readings were 22,806,528 bytes. See research.md for noise.

## Integration blockers

The original and K-backed locked release runs each returned Cargo exit
101. Corpus had 304 passes, one failure and 130 ignored tests. Parity
had 161 passes and 39 ignored tests. Its 53 K page calls exercise
box_page.rs. The corpus binary has no Cargo dependent that calls
captures. No rung 3 claim follows from a matched upstream failure.

The failing test was
`controls::paragraph_edges::paragraph_edges_match_the_browser`.
The two diagnostics matched exactly.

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

The pinned fixture must stay untouched. Five browser tests and the
rotation recapture test require Chrome 156.0.8078.4 and Ahem.ttf.
Neither asset was configured. The missing live environment prevents
full test replay. See the lane BLOCKERS.md for the compiler diagnostics
and the 32-byte digest span request to the lead.

## Verification notes

The first Wasm builds exceeded the stack limit. Production buffers were
resized from the measured high-water marks and the test stack was raised.
Two initial targeted witnesses missed their faults and were replaced.
The sample's remaining equivalent fault is listed separately. The
compiler errors and the corrections are in the lane BLOCKERS.md.

The repository gate passed all seven budget categories, 22 regression
tests, issue formatting and 2,305 references with zero errors. During
the first npm run, its default update notifier made one registry GET
for npm version metadata. This violated the network restriction. No
package was installed. The repeat passed in npm offline mode with
the update notifier disabled and zero HTTP fetches in the log.

During a brief overlap of two Cargo builds and the mutation sweep, five
compiler jobs were active. The peer build was paused until the sweep
ended.
