# Calling the tree

## For the lead

Join SOURCES.txt in order after the shared records and num writers.
Start head at four zero u32 words. They count nodes, occupied edge
words, roots and indexed capacity. Each node has two u64 words.
The first holds ID and kind, the second parent slot and child offset,
low word first. Zero means absent for links only. Each child block
starts with a count followed by IDs. The offset addresses the first
ID. Slots start at one and the public ID can be any u32, including
zero. The index holds a slot below its ID. K rehashes after growth.
Do not edit these buffers between calls or share a mutable stack.

For each operation supply its tag in declaration order and the exact
child count. Read the high half of ks_tree_apply as the action.

| Code | Action |
|---|---|
| 1, 2 | Append or reset the payload at the returned zero-based index. |
| 3, 4 | Set a property or apply a patch at that index. |
| 5 | Links or roots updated. No payload work. |
| 6, 7 | Stop the batch. Use ks_tree_error with this code and the operation ID. Keep preceding edits. |
| 8 through 11 | Extend node words, index, edges or roots respectively to the low word's element count. Preserve contents and retry the same input. |
| 12 | Invalid backing or unrepresentable size. No recovery promised for corrupt caller state. |

Keep the graph stable during traversal. Pass two zero state words
and an empty u32 stack to ks_tree_next. Code 8 extends that stack.
A zero result ends the walk. Other low-only results are one-based
slots. Repeated IDs repeat in the walk. Missing IDs are skipped.

Cascade modes 0 through 4 mean source, computed, says, starts and
bare text. Pass start 2 until request 9 asks for the first applicable
typed start, then supply 0 or 1. Responses 0 and 8 answer false and
true, 1 selects local, 2 advances to parent, 3 and 5 select the start,
4 restarts at the origin in mode 4, 6 selects the document and 7 the
origin. A new position or mode invalidates the old candidate.

Pass four words each for requested, inherited and local masks.
ks_tree_copy returns the required byte count, or 257 for bad masks.
ks_tree_relative requires one output slot per input. The return is
the number of parent-font reads, followed in the output by reads
of the element font. A short buffer gives u32::MAX.

For platform starts call ks_tree_start with metric column, node kind,
appearance, control ordinal, semantic tag, accessibility role and
presence of a parent navigation key. Supply all ones for a missing
control. Feed every child to ks_tree_scan while the low mask has
either bit in 6. A missing child has no control, role or target.
A tab list needs one tab with controls. A radio group needs at least
one child and all children must be radios. Iterate ks_tree_first_start
from zero, using the last answer as the cursor. Zero terminates.
Selectors 1 through 4 pick header, tab bar, segmented and named text.
Selectors 5 through 7 pick web field, button and projected button.
Selectors 8 through 10 pick their neutral equivalents.

ks_tree_named supplies a one-based text ID for a matching shorthand
mode. ks_tree_font_slot selects a one-based flat index in the four
columns, or sets the top bit for a one-based per-tree iOS entry.
Changing the root font size invalidates the per-tree entries.
ks_tree_option returns presence, explicit value and disabled in bits
0 to 2. ks_tree_insets takes four raw words per present inset group,
chooses local, root or safe and writes all four or none.

ks_tree_initial publishes one typed row at a time for a start selector.
Begin at position zero and increment until tag zero. The payload holds
a StyleId bit. Tags 1 through 8 mean mask only, role, points, f32,
enum, font weight, normal line height and numeric line height. Bits
are raw f32 words for points, scalar and numeric line height. All
specified rows join the mask with written clear. Template 4 takes the
schema weight and optional leading. Other templates use the pinned
neutral metrics and platform role IDs. Header and segmented controls
can supply overlapping rows. The cascade takes the first start with
the requested bit.

The KsChildCursor record is in shared/records.lsrk. Start at front
zero and back equal to the child ID count. Keep the same snapshot
for both directions. ks_tree_child returns zero at exhaustion or
a high word of one over the ID. A high word of two rejects an invalid
range or missing snapshot without advancing. The tree lookup happens
after the cursor advances, preserving the lazy missing-child failure.
ks_tree_font_basis returns raw font bits. For FontSize it selects the
parent or root. For other rows it reads the element's resolved font
when present and the computed font otherwise. ks_tree_scheme returns
zero for normal, one for light, three for dark and all ones on refusal.

Initialize KsTreeSettings with ks_tree_settings. ks_tree_configure
changes either the display scale or the document's root font. Pass the
four document mask words. On refusal it returns zero with no writes.
One updates the scale. Two updates the root font and FontSize bit.
For two copy the new root to the document and environment, then release
the cached iOS rows. Re-resolve relative values after either update.
Replacing the page environment alone leaves the document root intact.

ks_tree_transfer projects one bit of the source into a four-word output
mask for the typed row copy. A false result leaves that mask untouched.
ks_tree_match_step returns zero to ignore the string, one to include
and continue or two to include and stop.

ks_tree_start_row selects the first candidate supplying a specific ID.
Pass the computed state and whether a named style is available. Bare
mode limits candidates to named text. Slot zero means there is no
matching row. For a text style, ks_tree_cache takes the font slot, the
schema row count and the document root bits. Request zero rejects a
bad key, one reads the static table, two reads the per-tree table.
Use count cells, indexed by the low 31 slot bits minus one. Fill an
empty cell from schema row first at column key.lo. For request two
ask the lengths provider for an iOS leading with root key.hi. The host
synchronizes each fill. Retire the per-tree table on root updates.

ks_tree_snapshot takes the four published source counts, node words,
child links and root IDs. Pass a fresh output head and four output
buffers. Use the same extension codes as ks_tree_apply. It requests
only live prefixes and rebuilds the hash index. A high word of one
publishes a fresh head and a low word giving the number of typed
node payloads to retain. The two trees can then change independently.

ks_tree_environment consumes nine u32 words plus the segment count.
The first four are inset bits in top, right, bottom, left order.
Word four packs columns and rows in its two low bytes. Three raw
float words give viewport width, height and the page's root font.
Bits zero and one of the final word are the cell border and space
rules. Bits two through nine mark border scale, control styles,
button fonts, screen, regions, title bar, root local and local.
Each payload has a separate one-slot store. Zero references its
only value, all ones means absent. Publish the KsEnv record, the
segment backing and these stores together. A snapshot retains a
copy of every present payload. Replacing Env leaves the document
root alone. The next root configuration publishes into both.

ks_tree_grid accepts a packed shape and two KsRect slices. Its
boolean result controls relative recalculation. Publish the incoming
segment backing even on equality. Signed zero compares equal while
the new bit pattern survives. This tree follows the original public
setter, which accepts a partial grid. The separately exported
ks_environment_grid helper requires a full rectangular grid.

The tree needs a private numeric row for retained cascade state. It is
local to this group. If sharing it, move the declaration of KsTreeRow
from tree/projection.lsrk to shared/records.lsrk unchanged and import
it in the consumers. No existing shared fields need changing.

At 2eb275736a the lead's join_cell_tree now supplies both environment
bridges, including the sampled comparison leaves. The local workaround
has been removed. The root group validator still reads a header-only
storage/coverage.csv. Please select the twelve assigned storage paths
from the aggregate coverage.csv in oracle/groups.py as requested in
storage/NOTES.md. The tree check supplies that subset to the unchanged
validator in scratch. The tree's pinned file has 1,051 newlines.

### Shared providers still needed for style_tree.rs

The following requests concern the remaining ownership in this single
row. The current imports come from the production join. Focused replays
select complete declarations from the same sources.

* StyleProps, OrdinaryRows, ColdRows, RareRows, InheritedStyle, RowValue
  and StyleProps::row_projection need retained handles for composite
  values across patches and clones. ks_storage_capture and
  ks_storage_project use the source StyleId for a composite. Two nodes
  with different font lists at the same bit still need two owners.
  Please provide acquire, read and last-release operations keyed by the
  source snapshot and row, with rollback on failed conversion. The
  tree now uses ks_style_props_row_projection for each selected source.
  Its transfer table is sparse. ks_storage_inherit requires all 256
  actual values, including defaults, with a different tag convention.
* StyleValue, ColorValue and StyleProps::set_resolved need a typed
  conversion result with ownership of child strings, comparison keys,
  color registries and motion holds. ks_style_value_store references a
  text pool. ks_color_set stores opaque IDs. The tree needs the owners
  to survive a clone, a replacement and a caller holding a public view.
  The initial templates have constant rows, with no StyleValue array.
  The installed storage provider calls ks_style_props_pixels and
  ks_style_props_set_resolved for dynamic values.
* Env and Env::Rect use KsEnv and KsRect. Please provide immutable
  payload tables and acquire/release for the optional fonts, controls,
  title bar, screen and region fields. Preserve partial segment grids
  accepted by set_segments. ks_environment_grid requires a full grid.
  For Relative and relative::Unit provide the immutable FontMath
  expression loan and evaluation in an environment with the document
  root override. ks_relative_unit_px takes a precomputed sample.
* StyleNodeRef and StyleNodeRef::computed_row need a scope-bound
  borrow of any supplying StyleProps, including default, named and
  platform carriers. ks_style_node_ref_computed_row only answers bits
  42 and 64 as u32. The original captured FnOnce may read several
  unrelated fields and return any T. A borrowed PropList is also
  public. PropList, PropValue and control::Choice need an immutable
  string owner with a public Rust projection. K now owns key order,
  payload slots, numeric values and choice handles.
* StyleTree, StyleOp and StyleNodeRef::child_nodes need a portable,
  growable graph owner with snapshot-scoped borrows and a paging
  protocol for combined buffers beyond u32. Keep ks_tree_apply per
  operation, since the CLI's ks_style_tree_apply rolls back a whole
  batch. The graph prefix and cursor already use the shared records.
* LineHeight, metrics::Column, StyleTree::control_start and
  StyleTree::initial_styles now select and fill rows in K. The
  published control helper calls this group's ks_tree_start and
  ks_tree_initial. Please provide an immutable, synchronized typed
  cache with per-tree iOS invalidation and a live column source.
  ks_tree_cache chooses the table and key but cannot hold a Rust loan.

## Retained cascade

Keep one KsTreeRow, one tag and one u64 color payload per occupied
node slot in graph order, plus a KsColorTable with count initially
zero. Call ks_tree_project after every accepted create, reset,
property, style or relative write. It updates the same slot or appends
at count after checking capacity, masks, UTF-8 and the packed color.
Pass all ones for a missing named text ID. The navigation and controls
bits mean property presence on this node. Links are read at query time.
The published prefix must stay together with the payload registry and
graph. Clone or retire them together.

ks_tree_resolve takes a zero-based origin and the current metric column.
Pass modes 0 through 3 for source, computed, says and starts. Its high
word selects the result. Zero is absent or false. One selects the node
at the zero-based low word. Two selects a platform template. Three
selects a zero-based named text ID. Four selects document style. Five
means true. Six rejects a bad origin, mode, row or ancestor chain.
For TextColor use the computed result as the source for ks_tree_ink
with the same color table. Tag seven refuses a missing or invalid read.

## Composing inherited rows

Call ks_tree_compose with the origin, the current column, four words
each for requested, inherited, local and document masks and 520 u64
words of output. Supply the same graph and projection used by resolve.
A zero width refuses the request without changing the destination.
Success publishes a width of 256. The count excludes masked local
values and empty fallbacks. Start with a clone of the local carrier.
For each returned slot, ask ks_tree_plan_next with first zero, then
the previous payload plus one. Its payload is a StyleId bit. The
tag and bits identify the store and key in the resolve convention.
Zero tag ends the scan. Use ks_tree_transfer on the source mask,
then copy from its typed carrier using the returned single bit.
Keep registry entries and the source snapshot live through that copy.

## Property slots and font measurements

For each node start with a zero KsPropList, sorted KsPropEntry keys,
and insertion-ordered KsPropValue slots. Provide one spare slot for
a new ID. ks_tree_store returns zero on invalid input or insufficient
space. Otherwise retain a string, if any, at the returned slot minus
one, dropping its old hold. Tags 0 through 3 are string, bool, i64
and binary64. Bits carry byte length, boolean or the full scalar
pattern. ks_tree_prop returns tag 4 on absence. Freeze both arrays
and all strings for a public loan. Clone and retire them together.
ks_tree_choice returns an all-ones label for a non-choice. Indices
zero and one name the normalized label and explicit string.

Supply KsRelativeEntry with Unit declaration ordinals and raw factor.
ks_tree_measure takes root, reference, scale and viewport or FontMath
sample as raw binary32. ks_tree_font consumes the validated request
from ks_tree_cache. Tag zero is normal leading, one is a ratio. Keep
the table pinned until the receiving StyleProps borrow expires.
