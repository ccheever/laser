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

## Joined run and limits

On K 2f0700f0 and Rust 1.100.1, the 39 vector streams
retained their hashes across the individual and combined checks.
There were 18,106 recorded rows, 415 passing tests per native arm
(optimized, ASan/UBSan and Pilot), 192 Wasm tests and 256 rejected
seeded changes. A separate kmutate sample by the lead rejected 193 of 197 changes.
Four survived. See [core and flow](mutation-survivors.tsv),
[paint](paint/mutation-survivors.tsv) and [walk](walk/mutation-survivors.tsv)
for the arguments that they are equivalent. No reviewer confirmed them.

The joint build had 1,251 symbols, 1,191 Lean-approved sites, 808
residual checks and zero counterexamples. The original unrestricted
vendor helper had one counterexample. The joined program adds the
private caller domain in memory. The compiler changed during two
earlier combined runs. Both stopped at the pin assertion. All groups
then passed together on the current pin. See the
[compiler history](research.md#compiler-and-runtime-checks).

Stock and integrated builds each passed 81 default engine tests,
three release-only engine cases, three balance tests and 12 typeset
tests. Four full Unicode cases need external files. The native binding
logged all 96 required entries. The extra 292-value comparison is
separate from the unchanged suites. The [forced skips](skips.json)
failed 96 targeted runs, including 6 using the supplemental probe.
The [native generator](generated.json) matched 1,000,137 valid inputs
and checked 31,378 malformed inputs. Those trials do not raise a rung.

## Decision and next work

No group is unassigned. The 23 source rows at rung 3 are all partial.
Six test files were replayed, six have partial coverage and one is a
fixture module. The [blocker log](BLOCKERS.md) gives reproducers.
Remaining work includes the following.

* Core and flow need chunked text loans, typed storage and drop.
  Even the scan owner rejects inputs longer than i32::MAX bytes.
* Bidi, itemization and preparation still need typed indexes, shaper
  requests, retained replies and cancellable storage.
* Paint, selection and walk need owned line data, visitor, exclusion
  and selector protocols, and safe resumption of borrowed measurements.
* Editing needs checkpoint storage, suffix publication, rollback and
  reclamation. The module root and fixture shapers remain Rust.
* Mutable record imports, private contracts and typed cross-module
  layouts constrain these interfaces. Full Unicode data is absent.
  Independent review is outside this lane.

Keep shipping Rust. [Raw triples](bench.json) and the
[26-workload comparison](research.md#integrated-costs-after-editing)
show slower K-path medians throughout. Layout took 15.66 ms against
9.77 ms for Rust, with a paired change of +61.54% (5th to 17th,
+22.40% to +111.46%). Its peak increased from 292,348 to 317,644
requested bytes. [Eager allocation](cow-profile.json) saved one
validation on dirty text and added 6,274 bytes on clean text.
It was rejected. Next, test a chunked owner with high offsets and
typed requests, then remeasure setup, projection and per-cell calls.
No production replacement is supported.

## Files

Each group has a disjoint coverage table. Paths omit text/engine/.

| Path | Group | Kind | Lines | Status | Rung |
|---|---|---|---:|---|---:|
| `src/bidi.rs` | bidi | src | 1015 | partial | 3 |
| `src/bidi/sequence.rs` | bidi | src | 172 | partial | 3 |
| `src/edit.rs` | edit | src | 602 | partial | 3 |
| `src/edit/source.rs` | edit | src | 180 | partial | 3 |
| `src/grapheme.rs` | core | src | 119 | partial | 3 |
| `src/itemize.rs` | itemize | src | 811 | partial | 3 |
| `src/itemize/fallback_tests.rs` | itemize | test | 410 | replayed | 3 |
| `src/items.rs` | flow | src | 788 | partial | 3 |
| `src/lib.rs` | core | src | 31 | untouched | 0 |
| `src/linebreak.rs` | core | src | 338 | partial | 3 |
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
