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
