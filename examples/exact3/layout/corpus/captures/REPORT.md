# Browser and capture group

## Coverage

Three partial paths have evidence at rung 2. That is 906 source lines
and 214 test lines. Rungs 0, 1, 3 and 4 have zero paths and zero lines.
The original Rust files and tests stay unchanged in the reference.

| Pinned Rust file | Lines | Evidence | Open work |
|---|---:|---|---|
| browser.rs | 393 | K child state, declaration indexing, JSON event and frame codecs | Live scripts, Rust I/O diagnostics and Value conversion |
| captures.rs | 513 | K command scheduler, LcCapture index, LcFrame lists, regeneration, paired reads and writes, rotation and drift | Shared 32-byte digest guard, OS diagnostics, wide inputs and live observations |
| captures_tests.rs | 214 | Six unchanged tests passed offline and the seventh passed separately with synthetic data | Real measurements for the live rotation case |

The K group uses base 007 and the existing frames, styles and generator
interfaces. The shared digest guard discrepancy and local span writer
are documented in NOTES.md. No fixture or compiler change is required
to run the offline differential.

## Checks

The full command is `./check.sh`. See evidence.json for the pins, inputs,
commands and result counts. The benchmark has its own `./check.sh bench`
command and paired raw samples in bench.json.

- 415 records, 441 tests passed on each of native O3, ASan/UBSan, Pilot
  and Wasm. Native Lean approved 3,444 of 5,317 sites with 1,873 residual.
  Wasm including replay approved 4,204 of 6,124 with 1,920 residual.
- The joined production build used the lead's manifest order, shared
  modules and bytewise deduplication in scratch. Both targets built
  with 161 sources, 9,396 of 12,588 sites approved and 3,192 residual.
  The optional `./check.sh joined` reads all 19,000 rows through Wasm
  with the default stack and checks each seed, tag, development box
  count and held-out digest span.
- Ten million seeded native inputs, 19,000 document keys, 9,500
  development rows, 952 rotation selections and 14 scripted child
  traces matched. All 27 runtime skip probes failed as required. Source checks
  rejected 27 skip and 27 discard edits to the installed forwarding code.
- All 44 targeted mutations failed their witnesses. The fresh kmutate
  sample refused 16 of 16 with zero timeouts. Earlier samples remain
  separate and include one equivalent survivor in mutation-survivors.tsv.
- Synthetic release CLI runs matched 362 requests, the initial drift
  report, 28 files containing 19,000 rows and the subsequent successful
  recapture of 608 documents at rotation 31. Only private copies were
  rewritten. This check uses generated rectangles and no live Chrome.
- Nine 2,000-iteration codec pairs gave medians of 569.1 ms for Rust,
  327.0 ms for its control and 244.4 ms through K. All median process
  peak RSS readings were 22,020,096 bytes. See research.md for noise.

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

The unchanged ignored rotation case passed separately with 608 synthetic
documents in 30 batches. See oracle/rotation.json. Its input trace
matches the stock CLI. The live result remains unknown.

The source guards detect changed forwarding paths including calls whose
answers are discarded. The 27 skip controls run dynamically. The discard
controls are source substitutions, without separate executable builds.
Large contiguous inputs above the binding limit and non-UTF-8 paths also
remain outside the evidence. No path was raised to complete or replayed.

## Verification notes

The merged baseline initially failed on missing shared generator imports
and then a mutation matching a shared key helper. Adding the missing
imports and scoping fault lookup to this group restored 429 tests and
41 targeted failures. Four additional missed sample faults now have
direct tests. The first Wasm builds exceeded the stack limit. Production buffers were
resized from the measured high-water marks and the test stack was raised.
Two initial targeted witnesses missed their faults and were replaced.
The sample's remaining equivalent fault is listed separately. The
compiler errors and the corrections are in the lane BLOCKERS.md.

In the original lane run the repository gate passed all seven budget categories, 22 regression
tests, issue formatting and 2,305 references with zero errors. During
the first npm run, its default update notifier made one registry GET
for npm version metadata. This violated the network restriction. No
package was installed. The repeat passed in npm offline mode with
the update notifier disabled and zero HTTP fetches in the log.

During the original lane run a brief overlap of two Cargo builds and the mutation sweep left five
compiler jobs active. The peer build was paused until the sweep
ended.

## Steering follow-up

The offline repository check passed all seven budget categories, 22
regression cases, issue formatting and 2,371 references in 337 documents.
The full browser check ran from a staged copy while the preceding
capture build finished. The native source, joined source, adapter and
mutation fingerprints matched the checkout. The separate rotation check
ran again against the final release test binary after the browser check.

The lead still needs to update the digest guard and include the six
shared source paths in integrated_code. See NOTES.md. The Draw type is
in controls/drawn_flex.rs, outside the three assigned paths.
