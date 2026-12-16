# External types required by layout/corpus

The owner supplies its stable types and operations. Each row lists the immediate clients in this crate. Totals overlap. The 12-line rule-removal driver is blocked by stale patterns in its pinned source fixture, independently of the live solver interface. See flex/named.json.

| Owner | Type | K operations needed | Waiting Rust rows | Lines |
|---|---|---|---|---:|
| exact-layout (layout/api) | BoxStyle, TextStyle, CalcTable, AuthoredPercentage | Write live and inherited declarations, typed math, track values and authored percentages. Read computed fields and provider-owned text. | `layout/corpus/src/property.rs`, `layout/corpus/src/document.rs`, `layout/corpus/src/computed.rs`, `layout/corpus/src/observe.rs`, `layout/corpus/src/engine.rs`, `layout/corpus/src/controls/mod.rs`, `layout/corpus/src/controls/read.rs`, `layout/corpus/src/controls/flex_keywords.rs`, `layout/corpus/src/controls/paragraph_runs.rs`, `layout/corpus/src/controls/text_properties.rs`, `layout/corpus/src/controls/calculated_width.rs`, `layout/corpus/src/controls/equivalent.rs` | 6184 |
| exact-layout (layout/api) | SimpleTree, LayoutTree, NodeKey | Register and visit children and borrow stable style, text and fragment views across a job. | `layout/corpus/src/engine.rs`, `layout/corpus/src/lines.rs`, `layout/corpus/src/controls/read.rs`, `layout/corpus/src/controls/paragraph_runs.rs`, `layout/corpus/src/controls/text_properties.rs`, `layout/corpus/src/controls/calculated_width.rs` | 2383 |
| exact-layout (layout/api) | LayoutJob, LayoutReleases, SolverRegistry, SolverFactory, LayoutSession | Start, step, deliver shaping, cancel, publish and release a live job with the owner’s registry. | `layout/corpus/src/engine.rs`, `layout/corpus/src/controls/read.rs`, `layout/corpus/src/controls/calculated_width.rs`, `layout/corpus/src/controls/paragraph_runs.rs`, `layout/corpus/src/controls/text_properties.rs` | 2111 |
| exact-layout (layout/api) | FragmentId, ScrollGeometry, LineRecord, ShapeRequest, ShapedRun | Expose live fragment walks, exact source ownership, scroll and text records, tickets and shaping replies. | `layout/corpus/src/engine.rs`, `layout/corpus/src/lines.rs`, `layout/corpus/src/controls/read.rs`, `layout/corpus/src/controls/paragraph_runs.rs`, `layout/corpus/src/controls/text_properties.rs`, `layout/corpus/src/controls/drawn.rs` | 2417 |
| exact-layout-block | BlockFrame, ButtonFrame, ClampFrame, BlockRule | Register real block, clamp and button factories and select debug omissions. | `layout/corpus/src/engine.rs`, `layout/corpus/src/controls/read.rs`, `layout/corpus/src/controls/clamp.rs`, `layout/corpus/src/controls/seeds.rs`, `layout/corpus/src/controls/paragraph_edges.rs`, `layout/corpus/src/controls/static_alignment.rs`, `layout/corpus/src/controls/static_position.rs`, `layout/corpus/src/controls/grid_static_rtl.rs`, `layout/corpus/src/controls/paragraph_runs.rs`, `layout/corpus/src/controls/text_properties.rs`, `layout/corpus/src/controls/writing_mode.rs` | 5224 |
| exact-layout-flex | flex_factory and native flex rule targets | Provide the registered flex solver, witnessed decisions and the two solver paths. The pinned text substitution tests also need twelve upstream anchor repairs. | `layout/corpus/src/engine.rs`, `layout/corpus/src/controls/read.rs`, `layout/corpus/src/controls/tests.rs`, `layout/corpus/src/controls/drawn_flex.rs`, `layout/corpus/src/controls/paragraph_runs.rs`, `layout/corpus/tests/flex_rule_removals.rs` | 2333 |
| exact-layout-grid | GridLineNames and grid factory | Resolve named lines, areas and template bounds and register the solver. | `layout/corpus/src/engine.rs`, `layout/corpus/src/controls/read.rs`, `layout/corpus/src/controls/style_support.rs`, `layout/corpus/src/controls/grid_fractions.rs`, `layout/corpus/src/controls/grid_static_rtl.rs`, `layout/corpus/tests/flex_rule_removals.rs` | 2700 |
| exact-layout-columns | columns factory and fitted_button | Register the solver and answer fit questions for buttons. | `layout/corpus/src/engine.rs`, `layout/corpus/src/controls/column_short.rs`, `layout/corpus/src/controls/column_nested.rs`, `layout/corpus/src/controls/column_context.rs` | 2559 |
| exact-text (text/engine) | BalancePolicy, PlaceRule and paragraph runs | Supply resolved glyph positions, source offsets, bidi ranges and placement overrides. | `layout/corpus/src/engine.rs`, `layout/corpus/src/lines.rs`, `layout/corpus/src/controls/paragraph_edges.rs`, `layout/corpus/src/controls/paragraph_runs.rs`, `layout/corpus/src/controls/text_properties.rs`, `layout/corpus/src/controls/drawn.rs` | 2538 |
| exact-text-balance | search | Select the balanced text breakpoints with the owner’s balance policy. | `layout/corpus/src/engine.rs` | 1257 |

The checked-in layout/api snapshot already supplies the overflow pair normalization used by frames. The current layout/api tree/style and jobs/job and cold rows still retain Rust handles and storage. No local copy of their public record types is defined here. Browser executables, fonts, file descriptors and the stale upstream seed patterns are host or fixture requirements, outside the shared K declarations.

## Provider check at 549c1a092f

The four files under vendor/layout/api match the owner at this merge.
Its accepted-root record and retained-space handling remain owned by
layout/api. The job owner has private scheduling and shape helpers.
Its [session bridge notes](../api/jobs/NOTES.md) describe the live
StepContext and ColdContext loans still needed for an integrated solver.
The corpus job controller accepts tickets from that boundary. It cannot
produce layout results by itself. All 24 vendored base files match
snapshot 007 unchanged.

## Provider check at e8e8008207

The [layout API owner](../api/EXPORTS.md) now publishes lowered job
frames, solver turns, job state and an accepted-fragment walk. We vendor
all four files unchanged in [vendor/layout/api/shared](vendor/layout/api/shared).
The [consumer](oracle/providers.lsrk) drives the real job owner with
scripted provider replies, sends two request tickets through
`lc_job_poll` and `lc_job_reply`, returns a shaping span through
`la_layout_deliver` and opens a walk only after acceptance. The refusal
case preserves the owner's error. See [providers.json](providers.json).

The outstanding request for engine.rs covers a live solver registry,
style and shape payloads, release and cancellation, and the raw views.
The current API selects block, flex, grid and measured leaf providers.
The caller still supplies their implementations and all continuation
tables. The walk returns absolute f32 points rounded at each edge.
`collect` adds signed raw 1/64 offsets and reads overflow, glyphs, line
records and source owners. Reconstructing those fields from a rounded
visit would lose information. The new style holds protect IDs and byte
blocks, while lowering typed declarations remains open.

The [flex distribution table](../flex/EXPORTS.md), [grid traversal](../grid/EXPORTS.md),
[block alignment operations](../block/EXPORTS.md) and [text placement spans](../../text/engine/EXPORTS.md)
are individual parts of those providers. They do not supply registered
solver callbacks or the resolved lines needed by the corpus. Their
declarations remain with the owners.

## Provider check at aa4e82d684

The [API exports](../api/EXPORTS.md) include line holds, glyph hashing
and shape request dispatch. The dispatch takes the caller's shaper
and returns the result through the session posting table. A live
corpus job still needs a registered solver, its continuation state and
the resolved styles and glyph runs. The [API provider list](../api/NEEDS.md)
identifies the outstanding factory, step and cold calls for block, flex,
grid and columns. The job and cold rows still borrow Rust providers,
and the tree adapter still materializes typed styles and grid views.
The four modules used by the corpus job probe remain byte-identical
to their published versions.

## Provider requests at 2eb275736a

* **layout/api and styles** must compute a borrowed node against its
  actual parent writing mode, display and text. Supply 57 box and 15 text
  field payloads, fixed height, inherited number, font size, the raw bits
  of both ratio components, the three named AuthoredPercentage words and
  inverse conversion. Computed now derives used line height with the two
  unchanged layout/unit files. A field ID alone cannot supply the value.
  Styles also owns the stream of declaration spellings and simpler
  Property values.
* **Captures and the host** must expose spawn, write, read, close and wait
  separately with job, sequence, failure status and response span. A
  borrowed live browser remains usable across reductions. A failed
  startup read after spawn must still release the child. Computed and
  ledger share this contract. Pinned Chrome and Ahem remain required.
* **Engine and layout/api** must solve a borrowed K tree, retain job and
  frame ownership until the result is consumed and release both on
  completion, cancellation or refusal. Apply seed shifts at publication.
  Ledger, reduction and representatives cannot synthesize that call from
  the resulting reading. The four modules used by the provider probe are
  unchanged at this merge.
