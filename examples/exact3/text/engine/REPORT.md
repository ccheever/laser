# exact-text lead

At 95645d51d the lead owns core and flow. Nine fixed groups cover all
37 files and 16,967 Rust lines. The other seven groups have no delivered
module in this checkout. All can start with the published declarations.
Shipping Rust remains in place.

| Rung | Source files | Source lines | Test files | Test lines |
|---|---:|---:|---:|---:|
| 0 | 19 | 10896 | 11 | 3984 |
| 1 | 0 | 0 | 0 | 0 |
| 2 | 0 | 0 | 1 | 230 |
| 3 | 5 | 1791 | 1 | 66 |
| 4 | 0 | 0 | 0 | 0 |
| Total | 24 | 12687 | 13 | 4280 |

Two source files are complete. Work, items and whitespace have partial
integrated evidence. The two normal-collapse tests are replayed. The
Unicode conformance file has only subset evidence. Test helpers and
lib.rs depend on the remaining groups. The [core](coverage.csv) and
[flow](flow/coverage.csv) tables have disjoint claims. The aggregate
below also lists the 28 files assigned to the seven open groups.

The isolated combined check passed on K 378c10b8 and rustc 1.100.1.
Core passed 1,927 vector cases and 48 tests per arm. Flow passed 762 cases and 223
tests per arm. The suites refused 64 and 65 seeded changes respectively.
Node ran 15 core and 33 flow Wasm tests. All 19 Rust recording streams
matched the earlier runs. Both paths passed 81 engine tests, three additional
release tests, three balance and twelve typeset tests. Four external
Unicode suites remain unavailable. Native imports passed for all 78
records and 380 fields, including a linked aggregate check. The old
arena-budget and system archive problems are resolved.

The joined K program compiled with Rust absent from its inputs. Lean
approved 606 sites and left 344 runtime checks with zero counterexamples.
The fresh flow run checked a 1,025-cell paragraph, 9,668 byte queries
and 11 cancellation points. The native binding reproduced 431 traces
at four page sizes. Separate sampling refused 88 of 90 mutations.
[Two equivalent changes](mutation-survivors.tsv) survived. Across the
19 workloads the layout transcript matched all 2,194 lines. Layout
time rose by 45.98% at the median. The 5th and 17th ordered changes
were +34.16% and +48.94%. Peak live requested bytes rose from 292,348
to 317,644. See [research](research.md).

The repository checks passed 22 budget tests, issue formatting and
1,497 references in 271 LLP documents. All 33 vendor files match.

The remaining typed payloads, generic drop and queue ownership, explicit
target joins, missing groups, Unicode inputs and review constraints
are tracked in [BLOCKERS.md](BLOCKERS.md). The brief prohibits the
three independent reviewers. No review credit or adoption is claimed.
The next join needs bidi and its CSS rules, then itemization and shaping,
preparation, paint, selection, walking and editing. Retain the Rust
projections and generic destructors until those consumers can transfer
their real holds to K.

## Files

Each delivered group owns its coverage rows. An open path without a
claim contributes zero in this aggregate. Paths omit text/engine/.

| Path | Group | Kind | Lines | Status | Rung |
|---|---|---|---:|---|---:|
| `src/bidi.rs` | bidi | src | 1015 | untouched | 0 |
| `src/bidi/sequence.rs` | bidi | src | 172 | untouched | 0 |
| `src/edit.rs` | edit | src | 602 | untouched | 0 |
| `src/edit/source.rs` | edit | src | 180 | untouched | 0 |
| `src/grapheme.rs` | core | src | 119 | complete | 3 |
| `src/itemize.rs` | itemize | src | 811 | untouched | 0 |
| `src/itemize/fallback_tests.rs` | itemize | test | 410 | untouched | 0 |
| `src/items.rs` | flow | src | 788 | partial | 3 |
| `src/lib.rs` | core | src | 31 | untouched | 0 |
| `src/linebreak.rs` | core | src | 338 | complete | 3 |
| `src/linebreak/css.rs` | bidi | src | 698 | untouched | 0 |
| `src/lines.rs` | selection | src | 1211 | untouched | 0 |
| `src/lines/balance.rs` | selection | src | 215 | untouched | 0 |
| `src/lines/hyphen.rs` | selection | src | 157 | untouched | 0 |
| `src/lines/paint.rs` | paint | src | 1277 | untouched | 0 |
| `src/lines/paint/alignment.rs` | paint | src | 382 | untouched | 0 |
| `src/lines/paint/ends.rs` | paint | src | 337 | untouched | 0 |
| `src/lines/paint/fast.rs` | paint | src | 620 | untouched | 0 |
| `src/lines/paint/tests.rs` | paint | test | 317 | untouched | 0 |
| `src/lines/pieces.rs` | paint | src | 367 | untouched | 0 |
| `src/lines/prepare.rs` | prepare | src | 907 | untouched | 0 |
| `src/lines/prepared.rs` | prepare | src | 494 | untouched | 0 |
| `src/lines/scheduling_tests.rs` | prepare | test | 168 | untouched | 0 |
| `src/lines/tests.rs` | selection | test | 267 | untouched | 0 |
| `src/lines/walk.rs` | walk | src | 752 | untouched | 0 |
| `src/shaping.rs` | itemize | src | 668 | untouched | 0 |
| `src/whitespace.rs` | flow | src | 344 | partial | 3 |
| `src/work.rs` | core | src | 202 | partial | 3 |
| `tests/collapse_normal.rs` | flow | test | 66 | replayed | 3 |
| `tests/css_text_and_shaping.rs` | selection | test | 866 | untouched | 0 |
| `tests/inline_edits.rs` | edit | test | 338 | untouched | 0 |
| `tests/place_rule.rs` | selection | test | 212 | untouched | 0 |
| `tests/prepared_footprint.rs` | prepare | test | 226 | untouched | 0 |
| `tests/streaming_edits.rs` | edit | test | 445 | untouched | 0 |
| `tests/support/mod.rs` | core | test | 90 | untouched | 0 |
| `tests/unicode_conformance.rs` | core | test | 230 | partial | 2 |
| `tests/walk_and_tight.rs` | walk | test | 645 | untouched | 0 |
