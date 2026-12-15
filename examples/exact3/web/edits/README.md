# Paint edits

This group implements the development paint fast path. Design pins the
accepted publication and checks the revision before applying an update.
A preparation borrows immutable plan facts, sites and mode declarations.
It owns tentative records and drops them on failure. Only a successful
finish transfers an update. See [the web plan](../PLAN.md).

| Rust item | K interface | Owner |
|---|---|---|
| paint_ranges::Shift, Shift::literal | WebEditsShift, web_paint_shift, web_edits_shift_fields | Candidate owns byte offsets, line, column, file tag and signed length change |
| paint_edit::Record | WebPaintRecord | K indexes payload handles with web_edits_find and web_edits_store. web_edits_save writes the CSS and ordered binding ranges into caller storage |
| Preparation, Preparation::record | web_paint_record | Preparation coalesces equal observations and marks conflicting ones ambiguous |
| Preparation::finish | web_paint_finish | Preparation builds unique reader edges and omitted provenance, then transfers one update |
| Update::{Replace, Paint, Retire}, Update::apply | WebPaintUpdate, web_paint_apply | Design owns the accepted generation. Edits chooses replacement, merge or retirement |
| Publication, Publication::delta | WebPaintPublication, web_paint_delta, web_edits_normalize, web_edits_leaf_request, web_edits_render | Publication retains the baseline, inputs and reader index. The candidate owns proof scratch |
| Delta | WebPaintDelta | Candidate owns changed styles, shifted ranges, records, dial sites and pairing |
| eligible | web_paint_eligible | Pure predicate over a binding |
| omission::Omitted, direct as direct_omitted_color | web_edits_site_key, web_edits_site, web_paint_direct, web_edits_retain, web_edits_dial | Publication owns the dial to site to token relation |
| omission::literal_color, Publication::author_color | web_paint_literal_color, web_edits_added, web_edits_restore, web_edits_author_color | Candidate proves insertion and emits CSS in binding order |
| Seed::{None, DropReaderSet, SkipNodes, AppendColor, IgnoreTheme}, Publication::assert_same | test-only perturbations and publication comparison | Rust tests own fault selection and assertions |
| paint_parts::surface_paint | web_edits_surface_step, web_surface_paint | Edits constructs control CSS and paired-paint contributions for census |
| paint_parts::part_rule | web_part_rule | Edits constructs validated rules for the plan fact set |
| tests::ranges::sites_after | Rust differential helper | Rust tests expand a compact shift and compare the full site tree |

## Current boundary

All four source files have K implementations. Their highest evidence is
rung 2. The five original test files run through the native adapter.
[Coverage](coverage.csv) records each path. The unmodified Rust suites
fail the integrated gate. See [the study](research.md) for limitations
and [failure output](oracle/failures) for the stock controls.

* K runs the Contract lexer, identifies the shifted token and emits the
  serializer events. A negative result never publishes a partial row.
  The caller supplies scratch and retries a capacity refusal.
* K builds sparse site and reader indexes, records ambiguities, saves
  CSS and binding spans, and selects which updates to apply. It checks
  code, token and theme changes over immutable plan loans. The first
  lines of proof.lsrk document the table layout. K requests edits to
  scratch plan copies before comparing encoded or structural images.
* K selects provenance fields through parent and key requests. It checks
  types and source coordinates, retains dial and token spans and proves
  insertions in node order. The restoration cursor advances only after
  it has checked the record and the returned declaration.
* The motion parser and shadow grammar run in K. K orders tuple and leaf
  requests, accounts for pairing and emits the exact control CSS and
  rule bytes. Mode, color registries, plan codecs, census, edit timing
  and the design generation are existing sibling interfaces. The Rust
  adapter lends buffers, forwards operations to those owners and maps
  result codes to Rust types. Test-only fault selection stays in Rust.

## Reproduction

Supply the environment specified by [PORTING.md](../../PORTING.md),
including K_PIN and EXACT3_PIN. Set RUST_TREE to the pinned Exact3
workspace. Use an absolute CARGO_TARGET_DIR in scratch. Node executes the
freestanding wasm checks. Cargo always uses its locked offline cache.

| Command | Work |
|---|---|
| `./check.sh` | Verify, rebuild both targets, harvest and compare Rust vectors, run generation, replay, mutations, linked tests, stock controls, individual bypass checks and the negative link test. Write evidence.json and fail on any regression against live stock controls. |
| `./check.sh strict` | Run the whole check and additionally require clean linked suites for rung 3. |
| `./check.sh build` | Check shared imports, verify and build standalone K with no Exact3 source. Link generated bindings and exercise wasm shifts. |
| `./check.sh replay` | Run committed vectors and private tests on native O3, ASan/UBSan and Pilot. |
| `./check.sh repro` | Replay the complete signed-zero example and range vectors on three builds. |
| `./check.sh shifts` | Replay the range suite in a kmutate copy. |
| `./check.sh focus NAME` | Replay tests that call the chosen implementation, including transitive callers. |
| `./check.sh local` | Build and run the native range sweep, committed replay and wasm suite. Leave integration evidence untouched. |
| `./check.sh bench` | Alternate optimized Rust and K on a Contract opacity replacement. Record nine raw pairs and combined peak RSS in baseline.json. |

The default check requires a clean scoped run. It compares failing web
cases with exact reruns in a fresh stock Rust mirror, and failing routes
with a full stock run. A difference in target, name, panic location or
diagnostic fails the comparison. See [the audit response](AUDIT-RESPONSE.md)
for the exit policy and its negative tests. The raw suite exits and the
separate strict verdict remain in evidence.json.

To run an individual kmutate command from evidence.json, first export
`WEB_TYPES="$PWD/../types.lsrk"` in this directory. The copy needs this
immutable sibling. Without the declaration digests supplied by
oracle/mutate.py, focus tests all functions of the selected file.

The order file lists the production sources. The standalone check stages
the frozen types as a sibling module. The release and private replay
harnesses also build a single source with these declarations. Scratch
mirrors keep the original Rust tests intact and permit a separate private
capture module. The runner blocks network access, including loopback.

Handwritten scaffolding comprises 1,067 Rust adapter lines and 9 lines for
the rustc wrapper, 507 Rust oracle lines, 1,028 Python driver lines, 50
JavaScript lines and 788 K test lines plus a six-line
reproducer. Generated bindings and replay
functions live only in scratch. The thin-shell launcher is separate.
