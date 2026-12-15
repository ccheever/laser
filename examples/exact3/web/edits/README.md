# Paint edits

This group implements the development paint fast path. Design pins the
accepted publication and checks the revision before applying an update.
A preparation borrows immutable plan facts, sites and mode declarations.
It owns tentative records and drops them on failure. Only a successful
finish transfers an update. See [the web plan](../PLAN.md).

| Rust item | K interface | Owner |
|---|---|---|
| paint_ranges::Shift, Shift::literal | WebEditsShift, web_paint_shift, web_edits_shift_fields | Candidate owns byte offsets, line, column, file tag and signed length change |
| paint_edit::Record | WebPaintRecord | K indexes payload handles with web_edits_find and web_edits_store. Host stores CSS and ordered binding ranges |
| Preparation, Preparation::record | web_paint_record | Preparation coalesces equal observations and marks conflicting ones ambiguous |
| Preparation::finish | web_paint_finish | Preparation builds unique reader edges and omitted provenance, then transfers one update |
| Update::{Replace, Paint, Retire}, Update::apply | WebPaintUpdate, web_paint_apply | Design owns the accepted generation. Edits chooses replacement, merge or retirement |
| Publication, Publication::delta | WebPaintPublication, web_paint_delta | Publication retains the baseline, inputs and reader index. The candidate owns proof scratch |
| Delta | WebPaintDelta | Candidate owns changed styles, shifted ranges, records, dial sites and pairing |
| eligible | web_paint_eligible | Pure predicate over a binding |
| omission::Omitted, direct as direct_omitted_color | web_paint_direct, web_edits_dial | Publication owns the dial to site to token relation |
| omission::literal_color, Publication::author_color | web_paint_literal_color, web_edits_added, web_edits_author_color | Candidate proves insertion and emits CSS in binding order |
| Seed::{None, DropReaderSet, SkipNodes, AppendColor, IgnoreTheme}, Publication::assert_same | test-only perturbations and publication comparison | Rust tests own fault selection and assertions |
| paint_parts::surface_paint | web_surface_paint | Edits constructs control CSS and paired-paint contributions for census |
| paint_parts::part_rule | web_part_rule | Edits constructs validated rules for the plan fact set |
| tests::ranges::sites_after | Rust differential helper | Rust tests expand a compact shift and compare the full site tree |

## Current boundary

One source file is complete, three are partial. The five original test
files run through the native adapter. [Coverage](coverage.csv) gives
the evidence for each. The integrated gate is red. See [the study](research.md)
for limitations and [failure output](oracle/failures) for the controls.

* K owns the range algorithm, verbatim Contract lexer, refusal decisions,
  shift descriptor and serialization events. The caller lends scratch and
  retries a capacity refusal. Offsets and counts are u32, with an i64
  signed delta. A failed writer publishes nothing.
* K owns record ambiguity, update selection, sparse site lookup, unique
  reader edges, affected-site selection, expression and theme proofs,
  nonbinding code accounting, ordered insertion and CSS edits. The plan
  loan layout is at the top of proof.lsrk. K retains no borrowed slice.
  The adapter keeps storage for the accepted generation, exposes K handles
  to Rust payloads, applies plan masks and translates K statuses into the
  Rust result types. Design still owns acceptance and release.
* K validates and writes control paint and rule bytes. Rust supplies mode
  declarations and parse facts for transitions and shadows, projects
  site JSON, and commits the census and plan collections. These interfaces
  still need their sibling owners. No adapter code counts as ported K.

## Reproduction

Supply the environment specified by [PORTING.md](../../PORTING.md),
including K_PIN and EXACT3_PIN. Set RUST_TREE to the pinned Exact3
workspace. Use an absolute CARGO_TARGET_DIR in scratch. Node executes the
freestanding wasm checks. Cargo always uses its locked offline cache.

| Command | Work |
|---|---|
| `./check.sh` | Verify, rebuild both targets, harvest and compare Rust vectors, run generation, replay, mutations, linked tests, stock controls and the negative link test. Write evidence.json and exit nonzero for failing suites. |
| `./check.sh build` | Check shared imports, verify and build standalone K with no Exact3 source. Link generated bindings and exercise wasm shifts. |
| `./check.sh replay` | Run committed vectors and private tests on native O3, ASan/UBSan and Pilot. |
| `./check.sh local` | Build and run the native range sweep, committed replay and wasm suite. Leave integration evidence untouched. |
| `./check.sh bench` | Alternate optimized Rust and K on a Contract opacity replacement. Record nine raw pairs and combined peak RSS in baseline.json. |

The order file lists the production sources. The standalone check stages
the frozen types as a sibling module. The release and private replay
harnesses also build a single source with these declarations. Scratch
mirrors keep the original Rust tests intact and permit a separate private
capture module. The runner blocks network access, including loopback.

Handwritten scaffolding comprises 894 Rust adapter lines and 9 lines for
the rustc wrapper, 472 Rust oracle lines, 629 Python driver lines, 50
JavaScript lines and 290 K test lines. Generated bindings and replay
functions live only in scratch. The thin-shell launcher is separate.
