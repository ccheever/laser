# Animation timelines

## Value storage

The value interface takes five u64 words and caller-owned text.
The input lives for the duration of a call. Keep the result bytes
when publishing names, lists or animation values. No new shared
types. The joined source reuses token and trim functions from
the landed shapes group and decimal conversion from num.

## Interface

Use ks_timeline_parse with the link bit for the six text declarations.
Mode 6 also works before linking. A return of -1
rejects the input. A result of -2 minus the required byte count
requests a larger output and a retry. A nonnegative result gives
the exact CSS length. Publish the words and bytes only on success.
ks_timeline_css formats existing values with the same modes.

| Mode | Public value | Representation |
|---|---|---|
| 0 | DragTimeline | Presence, axis (X then Y), name length. Retain that prefix of CSS. |
| 1 | AnimationTimeline | Auto, name, clock, scroll or view. Retain canonical CSS for every present value. |
| 2 | TimelineScope | None, all or names. For names retain the canonical comma list. |
| 3 | TimelineName | Presence and name bytes. |
| 4 | AnimationRange | Presence, two range names, two offsets. |
| 5 | ViewTimelineInset | Two sides in words three and four. |
| 6 | Anonymous | Scroll or view tag, TimelineAxis, Scroller, two inset sides. |

Offsets hold binary32 bits in the low word and a unit tag in the
high word. Zero means px, one means percent and two means auto.
KS_TIME_START and KS_TIME_END give the RangeEdge defaults. Range
names number from one in declaration order. Zero means unnamed.
ks_range_word writes their spellings. ks_timeline_finite checks
both offsets. ks_animation_range_lengths tests for two plain lengths.
ks_offset_along resolves a single offset. ks_range_name_offsets takes
the start, size, port and two insets as binary64 bits and writes two
interval endpoints.

For each edge in order, call ks_animation_range_request. A nonzero
name requests a resolver call, even if repeated. Put the whole
interval in the first two basis words and any named answers in
the pair for their edge. Set the corresponding presence bits.
ks_animation_range_place selects the basis, applies the offsets
and clamps the end. This preserves observable resolver order.

The other getters are ks_animation_timeline_clock for a borrowed
name span, ks_animation_timeline_name for a prefix check on stored
text, ks_timeline_scope_scopes for membership and
ks_timeline_reads_x for physical axis selection.

The signs argument to range placement and named offsets supplies
the four sign bits from the host binary64 min and max operations
on opposite zeros. The low two bits describe min(+0,-0) and
min(-0,+0) in that order. The next two describe max in that order.
K applies this property only to opposite zeros. Use 3 for IEEE
minimumNumber and maximumNumber. The adapter probes the host
without a target-dependent build.

## For the lead

The root seam ledger currently includes completed files in its waiting
lists. The group run stopped at `KeyError: ('StyleValue', 'kernel/style/src/style/cells.rs')`
in oracle/shared.py waiting(). Recompute SEAMS.tsv after integrating the
group ledgers, including the three timeline paths. Their pinned line
counts are 480, 287 and 213. The portable APIs are exercised at
rung 3. The rows stay partial on the full Rust domain. Keep those
three paths in the waiting ledger under a single segmented text
dependency, with 980 lines total. The existing timeline::Grammar
wait has those paths and an obsolete count of 983. The record,
resolver, spelling and signed-zero waits can drop the three paths.
Recompute totals from the remaining files and mark empty rows
adopted. No change to the frozen single-slice declarations is needed.

The added records.lsrk reads the five words of a successful call.
ks_drag_timeline, ks_animation_timeline, ks_timeline_scope and
ks_timeline_name expose local text slot 0 when present. Use the
drag name length in word 2, otherwise the full CSS prefix. ks_anonymous
uses tag 0 for scroll and 1 for view, with inset slot 0 on a view.
ks_view_timeline_inset and ks_animation_range expose local slots 0 and
1. Read a range slot with ks_range_edge and an offset with ks_time_side.
Absent references are 0xffffffff. Range name ordinals in records start
at zero. The packed parser reserves zero for absence.

Use the word returned by ks_timeline_link for release publication and
ks_timeline_is_linked on an acquired word. The grammar has no mutable
children. Mode 6 reads a stored anonymous value even before link.

The coverage scope is one portable declaration and its canonical
text, each at most u32::MAX bytes. The generated binding rejects
larger slices. This group has no segmented text owner. If a caller
requires larger fields, coordinate a shared representation before
routing that caller through these functions.
