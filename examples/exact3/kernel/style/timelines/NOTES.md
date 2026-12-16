# Animation timelines

## Value storage

The value interface takes five u64 words and caller-owned text.
The input lives for the duration of a call. Keep the result bytes
when publishing names, lists or animation values. No new shared
types. The joined source reuses token and trim functions from
the landed shapes group and decimal conversion from num.

## Interface

Use ks_time_read with the published KsGrammar for the six text declarations.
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
ks_offset_along resolves a single offset. ks_time_offsets takes
the start, size, port and two insets as binary64 bits and writes two
interval endpoints.

Ask ks_range_request for each edge in order. A nonzero name
requests a resolver call, even if repeated. Pass the two answers
to ks_time_place as pairs or empty slices for missing answers.
K builds the basis and presence bits, then calls ks_range_replies
to select intervals, apply offsets and clamp the end.

For a view with known measurements use ks_time_measured. The
shared ks_range_resolver consumes five words per requested call
in the same order as ks_time_offsets. Each set availability bit
marks a supplied measurement. The low and high nibbles of the
return value identify the calls. An invalid request returns
0xffffffff.

The other getters are ks_animation_timeline_clock for a borrowed
name span, ks_animation_timeline_name for a prefix check on stored
text, ks_timeline_scope_scopes for membership and
ks_timeline_reads_x for physical axis selection.

The probe to these three functions carries four raw binary64
results in order, min(+0,-0), min(-0,+0), max(+0,-0), max(-0,+0).
The shared ks_range_opposite_zero rejects nonzero results and
decodes the four signs. An empty probe selects IEEE minimumNumber
and maximumNumber. K applies the signs only to opposite zeros.

## For the lead

The storage/coverage.csv at 2eb275736a has only a header. The
twelve assigned storage rows are present in the root coverage.csv.
The root check reports `AssertionError: storage` in oracle/groups.py.
Please restore those twelve rows in storage/coverage.csv. The group
check projects them from the aggregate only in its disposable copy.
It still runs the lead's manifest, ownership and declaration checks.

The timeline paths have 480, 287 and 213 lines at the pin. The
published grammar takes one Slice[u8] for CSS and one for output.
For the remaining text limit, we need an interface taking successive
windows, an absolute u64 offset, a final-window flag and an opaque
parser state. A name, decimal token or UTF-8 character may cross a
window. Retained text needs u64 extents and a way to resume output
after a partial write. The current shared records work unchanged
for a declaration within one window.

The added records.lsrk reads the five words of a successful call.
ks_drag_timeline, ks_animation_timeline, ks_timeline_scope and
ks_timeline_name expose local text slot 0 when present. Use the
drag name length in word 2, otherwise the full CSS prefix. ks_anonymous
uses tag 0 for scroll and 1 for view, with inset slot 0 on a view.
ks_view_timeline_inset and ks_animation_range expose local slots 0 and
1. Read a range slot with ks_range_edge and an offset with ks_time_side.
Absent references are 0xffffffff. Range name ordinals in records start
at zero. The packed parser reserves zero for absence.

ks_time_publish returns a linked KsGrammar from the shared animation
module. The adapter publishes the intact record once with OnceLock.
ks_time_read selects the public grammar for kinds 0 through 5. Mode 6
reads a stored anonymous value even before link.
