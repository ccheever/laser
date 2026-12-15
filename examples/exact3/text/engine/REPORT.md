# exact-text lead

The lead took the unstaffed groups in dependency order. Rungs describe
the implementations named in each coverage row. Partial files still
require Rust. The line counts measure the size of the assigned files.
Shipping Rust stays in place.

| Rung | Source files | Source lines | Test files | Test lines |
|---|---:|---:|---:|---:|
| 0 | 1 | 31 | 1 | 90 |
| 1 | 0 | 0 | 0 | 0 |
| 2 | 0 | 0 | 1 | 230 |
| 3 | 23 | 12656 | 11 | 3960 |
| 4 | 0 | 0 | 0 | 0 |
| Total | 24 | 12687 | 13 | 4280 |

## Evidence by group

| Group | Rust vectors | Tests per native arm | Wasm tests | Seeded changes refused |
|---|---:|---:|---:|---:|
| [core](evidence.json) | 1927 | 48 | 15 | 64 |
| [flow](flow/evidence.json) | 762 | 223 | 33 | 65 |
| [bidi](bidi/evidence.json) | 3524 | 47 | 47 | 35 |
| [itemize](itemize/evidence.json) | 401 | 14 | 14 | 16 |
| [prepare](prepare/evidence.json) | 158 | 4 | 4 | 13 |
| [paint](paint/evidence.json) | 833 | 13 | 13 | 16 |
| [selection](selection/evidence.json) | 7384 | 37 | 37 | 16 |
| [walk](walk/evidence.json) | 1084 | 10 | 10 | 15 |
| [edit](edit/evidence.json) | 2033 | 19 | 19 | 16 |

Each group runs in isolation. The combined check links their K bodies
together. The [research log](research.md) keeps the earlier comparisons
and limitations. [Blockers](BLOCKERS.md) includes the ownership and
compiler reproducers. The lane forbids reviewers. Astra 6.3, Fable and
Neon were unavailable under that rule. No adoption decision is supported.

## Files

Each group has a disjoint coverage table. Paths omit text/engine/.

| Path | Group | Kind | Lines | Status | Rung |
|---|---|---|---:|---|---:|
| `src/bidi.rs` | bidi | src | 1015 | partial | 3 |
| `src/bidi/sequence.rs` | bidi | src | 172 | partial | 3 |
| `src/edit.rs` | edit | src | 602 | partial | 3 |
| `src/edit/source.rs` | edit | src | 180 | partial | 3 |
| `src/grapheme.rs` | core | src | 119 | complete | 3 |
| `src/itemize.rs` | itemize | src | 811 | partial | 3 |
| `src/itemize/fallback_tests.rs` | itemize | test | 410 | replayed | 3 |
| `src/items.rs` | flow | src | 788 | partial | 3 |
| `src/lib.rs` | core | src | 31 | untouched | 0 |
| `src/linebreak.rs` | core | src | 338 | complete | 3 |
| `src/linebreak/css.rs` | bidi | src | 698 | partial | 3 |
| `src/lines.rs` | selection | src | 1211 | partial | 3 |
| `src/lines/balance.rs` | selection | src | 215 | partial | 3 |
| `src/lines/hyphen.rs` | selection | src | 157 | partial | 3 |
| `src/lines/paint.rs` | paint | src | 1277 | partial | 3 |
| `src/lines/paint/alignment.rs` | paint | src | 382 | partial | 3 |
| `src/lines/paint/ends.rs` | paint | src | 337 | partial | 3 |
| `src/lines/paint/fast.rs` | paint | src | 620 | partial | 3 |
| `src/lines/paint/tests.rs` | paint | test | 317 | replayed | 3 |
| `src/lines/pieces.rs` | paint | src | 367 | partial | 3 |
| `src/lines/prepare.rs` | prepare | src | 907 | partial | 3 |
| `src/lines/prepared.rs` | prepare | src | 494 | partial | 3 |
| `src/lines/scheduling_tests.rs` | prepare | test | 168 | partial | 3 |
| `src/lines/tests.rs` | selection | test | 267 | partial | 3 |
| `src/lines/walk.rs` | walk | src | 752 | partial | 3 |
| `src/shaping.rs` | itemize | src | 668 | partial | 3 |
| `src/whitespace.rs` | flow | src | 344 | partial | 3 |
| `src/work.rs` | core | src | 202 | partial | 3 |
| `tests/collapse_normal.rs` | flow | test | 66 | replayed | 3 |
| `tests/css_text_and_shaping.rs` | selection | test | 866 | partial | 3 |
| `tests/inline_edits.rs` | edit | test | 338 | partial | 3 |
| `tests/place_rule.rs` | selection | test | 212 | partial | 3 |
| `tests/prepared_footprint.rs` | prepare | test | 226 | replayed | 3 |
| `tests/streaming_edits.rs` | edit | test | 445 | replayed | 3 |
| `tests/support/mod.rs` | core | test | 90 | untouched | 0 |
| `tests/unicode_conformance.rs` | core | test | 230 | partial | 2 |
| `tests/walk_and_tight.rs` | walk | test | 645 | replayed | 3 |
