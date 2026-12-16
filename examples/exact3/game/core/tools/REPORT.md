# Core Tools handoff

The assigned projections are integrated at rung 3. Five source rows
are partial. Two test rows are replayed. A self-contained game
simulation in K is still blocked by the live owners below.

| Highest rung | Files | Assigned Rust lines |
|---|---:|---:|
| 0, 1, 2 | 0 | 0 |
| 3, partial source | 5 | 1,207 |
| 3, replayed tests | 2 | 1,467 |
| 4 | 0 | 0 |
| Total | 7 | 2,674 |

These are physical newline counts. The lead also counts one terminal
empty line per file. No adapter or fixture lines count as ported Rust.

## Results

* Lean verified the isolated build on native64 and wasm32. Each had
  918 approved sites and 659 residuals. Both release builds passed.
* 117 stock observations, 21 private checks and three selector
  comparisons passed in the three Laser test builds and in Wasm.
  All 17 hand-seeded faults were refused. Of 250 sampled faults,
  237 were refused in the original sweep, four by the selector
  follow-up and nine are equivalent under the publication contract.
* One million generated inputs per selector matched Rust on section
  or refusal class, including 437,505 refusals and all 256 shape tags.
  The same loop compared a million each of nested values, component
  rows, allocator rows and watch renders. 551,985 renders were refused.
* The unmodified Core suite passed 887 tests with 19 ignored.
  Its dependent exact-game-scenario passed all 68. Stock and adapted
  probes each passed 42 tests. The 37 Tools and four content difference
  cases all entered K. The extra probe covers identity, held moves,
  skipping, allocator and capability diagnostics. The check rejected
  all 32 individual binding omissions.
* The 320-source Core join also passed native64 Lean verification
  with 9,998 approved sites and 8,043 residuals. The repository checks passed.
  The benchmark measured 10,000 long-prefix clips per batch in seven
  alternating pairs. Median Rust and K times were 16.90 and 170.78 ms.
  Both reported 20,736 KiB peak RSS including the launcher.

## What remains blocked

| Source | K owns | Needs the live typed owner |
|---|---|---|
| diff.rs | Save parse selection, schema and section precedence, resource and row walks, path, clipping and text | Registered retained comparator, reborrowing selected typed sections, exact error conversion, Pending decode, typed equality and Debug |
| order.rs | Twin commands, input cursor, steps, emitted fault and first differing tick | History order copies, checkpoint opening, permutation hook and concrete Game execution |
| warn.rs | Warning rows, deduplication, counts, sentences, write streaks and thresholds | Store, resource encoder, read and tap events, static site and name references |
| watch.rs | Watch directory, identifiers, direct and fallback routing, restore decision and rendered history | Live columns, write stream, watch codecs, lifetime identity, static locations and borrowed Rust RowChange mirror |
| why.rs | Revision selection, input grouping, waiting counts, sizes and empty report | Live marks, owner and deadline iterators, queue and outbox loans and typed report storage |

The language probes in the lane BLOCKERS.md cover borrowed views,
nested foreign results and stored operations. The checked workaround
uses indices, spans, flat rows and operation requests. See NOTES.md
for the exact connections needed from the other Core groups.

## Failures found during development

The first Core registration failure reported “error: Bun 1.3.14 is
older than the pinned Bun 1.4.5”. The adapter now selects the installed
pinned executable. The first five-file suite reported “test result:
FAILED. 557 passed; 2 failed; 17 ignored”. Both hier::reads failures
identified an extra ("labels", false) in the public free function
inventory. The helper is now parent-visible. The omission probe first
reported “AssertionError: ({'gc_tools_pair_text'}, set())” and now
exercises identity formatting. The generated differential first
reported “UnknownStorage { id: 11865584240307470336, storage: 59 }”.
The oracle now compares that refusal explicitly. See research.md
for the evidence boundaries, earlier harness failures and timing method.

Run ./check.sh in the Tools directory with the environment in README.md.
The receipt, mutation records and raw timing pairs are committed with
the implementation. The branch is local.

## Reproduction notes

A second build with RUST_TREE unset, a separate target and an empty
compiler cache produced byte-identical native and Wasm artifacts.
The final check ran the main gate and the newly added selector
follow-up as separate invocations. The committed script invokes both.

An extra git diff --check against the integration branch reported
“trailing whitespace” on 19 stock.tsv rows ending with empty fields
and vectors.py lines 23 and 42. The final tabs are required TSV
delimiters. The two incidental Python spaces remain in the exact
script hashed for the recorded sweeps.
