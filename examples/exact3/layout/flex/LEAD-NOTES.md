# Flex group integration

The [assignments](GROUPS.tsv) match [the plan](PLAN.md). Each group
owns its named directory. Keep your standalone oracle, local substitutes,
check, coverage rows and adapter fragment there. Keep the original Rust
tests as the reference. Use the root schema unchanged. Give the lead
your production file order and any required schema changes in NOTES.md.

Core includes alignment, distribution and geometry. To use only the
arithmetic, take vendor/base/libm/integral.lsrk, shared.lsrk once,
core/alignment.lsrk, then core/distribution.lsrk. Drop the sibling import
of shared.lsrk when joining. For a direct native build append the
unchanged integral.lsrk to distribution.lsrk, then stage that result
next to shared.lsrk. The math body must be local for the no_alloc proof.

* Pass La keyword tags to fx_justify, fx_lines and fx_cross_packing.
  Provide index < count to fx_before. For fx_share_prefix use a positive
  count and include the final boundary index when needed.
* For the fast stack, initialize fx_shares and call fx_next in reverse
  order with the recorded CSS-order prefix. Install late minima and
  prior through values before ordinary line work.
* For a precharged layout step, use fx_run with credit 1 on a line or
  use fx_advance for its row at s.index and fx_boundary at s.index == n.
  These calls return 1 to continue or 2 to finish. Map 3 to saturated
  length refusal. Status 0 indicates invalid state. A trap leaves no
  usable draft or progress. For batch offers debit exactly progress.paid.
  Only fx_run accepts repeated completed polls.

The root gate links all three core bodies and the item implementation.
The item group runs the combined adapter with its own evidence. The upstream snapshot includes partial services. See the
dependency section in research.md for the available pieces and limits.


## Combined checks

Through ff3c572c6 no other group had landed and there were no
schema requests. Core now includes geometry. Layout includes
resume and frame includes both edge files. All eight open groups can
start against the frozen interface. See PLAN.md for SOURCES conventions.
The root driver runs each landed check.sh from its own group directory,
then compiles the available production sources together. Keep group
coverage.csv local to your group. Use a heading named "For the lead" in
NOTES.md for shared declaration requests.

All 30 shared records import as siblings. Native tests may import them
directly without --target. Join record-valued callers and explicit-target
builds. All schema field names and layouts are unchanged.

## Core geometry

Use core/SOURCES in its given order following the vendor slice in
core/GEO_SOURCES and one shared.lsrk. The production group uses
geometry.lsrk for axes, placement, solver tags and source order,
lengths.lsrk for projection to the API resolver, metrics.lsrk for sizing
and style.lsrk for projections of LaBoxStyle. The root driver selects
each file once. No changes to shared.lsrk.

* Use fx_unit(raw), fx_physical(axis, mode), fx_dimensions(width, height,
  mode), fx_physical_size(first, second, mode), fx_axis_sides(axis, mode),
  fx_sides(axis, mode, reverse) and fx_physical_reverse(mode, reverse).
  Return pairs use FxPair. Supply writing.mode, with reverse as the two
  logical bits. fx_point takes mode, reverse, both i64 positions, logical
  child and inner FxPair, then the physical left/top padding and border.
* fx_align takes the parent align_items and item align_self tags. Use
  fx_cross_alignment(parent, item, cross) with LaBoxStyle values.
  fx_solver takes the display tag.
* Lend 100 u32 words to fx_style_words(s, basis, inline_basis,
  include_gutter, comparisons, edit d) or fx_container_words(s, space,
  comparisons, edit d). Pass d and the API seven-word expressions to
  fx_box_new or fx_container_new, with 33 u32 output words. Use status
  zero only. Others are LU diagnostics. Preserve the output for clamp,
  ratio and used_inner. fx_set_intrinsic_inline edits the same storage.
  fx_basis takes the presence and definiteness masks and an item bool.
* fx_box_metrics(m, padding, border, ratio) and fx_container(m, metrics,
  writing) project the 33-word storage to the frozen records. Supply
  frame slot numbers. Store fx_outer(m) and fx_outer(m.tail(4)) for
  the two sides records. Ratio words are m[31] and m[32].
* Initialize fx_source_order(nodes) with the backing slot. Lend four
  u64 words initially. fx_source_push_back(edit s, edit rows, node, hint)
  returns zero after insertion. MAX signals invalid state. Other values
  request a new capacity. Call fx_source_relocate(edit s, rows, edit dst)
  with a distinct larger loan. On true release the old loan and retry
  insertion. On false retain the old loan and discard the new one.
  fx_source_pop_front(edit s, rows, edit dst) returns zero when empty,
  one after writing a single packed node and MAX for invalid input.


## Merge at e1c90be60

Use the updated vendor/SOURCES. The core now calls API calculation,
length resolution, stretch, edge and scroll helpers. There is no local
resolver. The API slice includes child lists, tree, graph, scene, views,
text and leaf helpers. Block now includes geometry. Jobs, observation,
transactions and block positioning are still outstanding. No change to
the frozen schema. Pin 378c10b8 rejects unknown calls. Run kmutate on
each implementation file per the new PORTING.md and explain equivalent
survivors in mutation-survivors.tsv.


## Merge at ff3c572c6

There are still no flex group requests. Use the new vendor/SOURCES.
The tree and scene implementations changed. Block now supplies sizing
and resolution. Distribution uses base_round from base/libm, already
in the production list. Do not include another copy. Native imports
of shared.lsrk still work. Include the math source with distribution
to retain certify no_alloc. A direct function import failed that proof.

## Shared targets on compiler 335a4d45

All group lanes were done when the inventory was made. Five rows
previously marked complete were reopened after tracing the retained
Rust state. Counts for the two layout files overlap. The complete
solver comes from the frame integration. Earlier isolated groups
continue to expose the compatibility view required by upstream Rust
callers. Read [the contracts](EXPORTS.md) before using a live span.

### core

For `layout/flex/src/distribution.rs` (404 lines), import `FxTarget`
from the frozen schema and `FxTargetTable` from `shared/targets.lsrk`.
Lend a live line to `fx_run` with one credit. This moves the choice
of a row or pass boundary and all row edits out of Rust. Keep the
old `Target` view only for private test constructors in this link.

### fast

For `layout/flex/src/fast_path.rs` (353 lines), use `fx_targets_at`
and `fx_targets_finish` from `shared/targets.lsrk` on the same line
as distribution. Pass the reverse index from `fx_stack_index` and
the size from `fx_stack_step`. The finish result ends the line.

### layout

For `layout/flex/src/layout.rs` (1,451 lines) and
`layout/flex/src/layout/cold.rs` (613), import `shared/targets.lsrk`.
Replace the vector of CSS copies with `fx_targets_new`, reserve via
`fx_targets_need`, append line output via `fx_targets_append` and
install late minima via `fx_targets_min`. Borrow `fx_targets_at` for
styles and layout questions. Both files also depend on pending entries.

## Pending entries on compiler 3214567e

### layout

Import `FxPending`, `fx_pending_new`, `fx_pending_need`,
`fx_pending_push`, `fx_pending_at` and `fx_pending_pop` from
`shared/pending.lsrk`. In `layout/flex/src/layout.rs` (1,451 lines)
store the new queue with its word span in place of the Rust deque
and free slots. Read the count for the two pending tests. In
`layout/flex/src/layout/cold.rs` (613 lines) use push for exports
and forwarded entries, and pop for the next positioned box. On a
growth request lend the enlarged span again. The API owner supplies
`LaOutOfFlow` and `la_session_store_flow` in `vendor/layout/api`.
Keep the two optional fields, signed coordinates, writing and both
alignment codes. The queue and shared targets together cover the
last outstanding state in both files.

## Child cursor on compiler 3214567e

### frame

For `layout/flex/src/lib.rs` (287 lines), remove the stored
`fn(NodeKey) -> BoxChildren`. Keep the existing `FxFrame.measured`
field from `fx_f_open`. Import `fx_children_open` from
`shared/factory.lsrk` and lend five cursor words when initializing
the layout or intrinsic request. K matches the stored choice and
invokes the layout API's raw or measured constructor. Decode its
answer at the trait boundary. Return refusal on failure. No new
callback, borrowed walk or pointer survives pooling.
