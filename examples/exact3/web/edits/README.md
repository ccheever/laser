# Paint edits

This group implements the development paint fast path. Design pins the
accepted publication and checks the revision before applying an update.
A preparation borrows immutable plan facts, sites and mode declarations.
It owns tentative records and drops them on failure. Only a successful
finish transfers an update. See [the web plan](../PLAN.md).

| Rust item | K interface | Owner |
|---|---|---|
| paint_ranges::Shift, Shift::literal | WebEditsShift, web_paint_shift | Candidate owns byte offsets, line, column, file tag and signed length change |
| paint_edit::Record | WebPaintRecord | Preparation stores CSS and ordered binding ranges by site |
| Preparation, Preparation::record | web_paint_record | Preparation coalesces equal observations and marks conflicting ones ambiguous |
| Preparation::finish | web_paint_finish | Preparation builds unique reader edges and omitted provenance, then transfers one update |
| Update::{Replace, Paint, Retire}, Update::apply | WebPaintUpdate, web_paint_apply | Design owns the accepted generation. Edits chooses replacement, merge or retirement |
| Publication, Publication::delta | WebPaintPublication, web_paint_delta | Publication retains the baseline, inputs and reader index. The candidate owns proof scratch |
| Delta | WebPaintDelta | Candidate owns changed styles, shifted ranges, records, dial sites and pairing |
| eligible | web_paint_eligible | Pure predicate over a binding |
| omission::Omitted, direct as direct_omitted_color | web_paint_direct | Publication owns the dial to site to token relation |
| omission::literal_color, Publication::author_color | web_paint_literal_color, web_edits_author_color | Candidate proves insertion and emits CSS in binding order |
| Seed::{None, DropReaderSet, SkipNodes, AppendColor, IgnoreTheme}, Publication::assert_same | test-only perturbations and publication comparison | Rust tests own fault selection and assertions |
| paint_parts::surface_paint | web_surface_paint | Edits constructs control CSS and paired-paint contributions for census |
| paint_parts::part_rule | web_part_rule | Edits constructs validated rules for the plan fact set |
| tests::ranges::sites_after | Rust differential helper | Rust tests expand a compact shift and compare the full site tree |

The interface describes the target. [Coverage](coverage.csv) records what
has landed. All indices are u32 and text is UTF-8. No borrowed slice is
retained across a call. The Rust host provides the surrounding compiler,
plan, mode, design and publication interfaces.

Run ./check.sh with the environment in ../../PORTING.md and RUST_TREE set
to the pinned workspace. The benchmark will alternate optimized Rust and
K calls on identical edits and compare results before reporting raw times
and resident memory. No speed threshold applies to this experiment.

Use ./check.sh build for standalone verification and ./check.sh replay
for the committed vectors. The initial range harness has 12 Rust lines.
No adapter is counted as ported work.
