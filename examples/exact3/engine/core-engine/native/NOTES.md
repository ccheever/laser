# Projection packets

The interface lends 32 u32 words per scene node sorted by host number,
preceded by an all-zero row. Links are checked word offsets. The first
word is the host number. Column 1 is the layout parent. Columns 5 and
6 are the start and length in a parallel child-order array. Pool offsets
point at a little-endian byte length followed by UTF-8. Zero is absent,
one records a non-string property. The caller owns the frozen epoch and
allocates the loan. K allocates within that capacity and returns zero on
success, 1 for capacity, 2 for malformed descriptors and 5 or higher for
domain errors. Only a complete success publishes. Scratch can be reused
on the next call and is never consulted on error.

## Menus and dialogs

Columns 2 through 4 hold navigation-key presence, the number found at
the published position, and item kind plus one. Columns 7 through 11
hold root kind plus one, ID, popover presence, label and detents. Column
12 packs part presence, press and destructive. Columns 13 through 24
are role, mode, context popover, href, commandfor, popover target, action,
command, alert part, chrome route, text and target ID. Columns 25 through
27 hold commanded, closedby and grabber. The result row holds context
target, invocation target and command, part owner, part and style, then
dialog kind plus one, commanded, closedby, has_detents, grabber and title.
Menu maps expire before publication. Error detail is in the high word.

## Tabs

Columns 2 through 4 mean reader present, display none and item present.
Columns 7 through 16 hold appearance, role, orientation, selected,
disabled, rel, image source, text, label and toolbar placement. Each
entry carries node, outlet, modal group and presented stack. The header
of the result holds bar slot, outlet, accessory, hidden, selection, count,
cover and byte count. Each item holds bar slot, ordinal, flags, byte start
and byte count. A zero bar clears previous tab tables. Covered rows
belong to the surrounding navigation publication.

## Retained tables

The zero-initialized header counts live rows. Each following triple has
a node number, a one-based payload slot and the inverse position for
the slot with that triple's ordinal. An untouched suffix has zero
slots. Erase pushes a freed slot onto that suffix. Insert reuses it
before taking a new slot. A key may be zero. The index checks the
permutation and sort order before searching or mutating. A refused
insert needs three more words and one payload cell. Grow the loans
without changing their prefixes and retry. No payload moves when a
key moves. Slot identifiers are internal to one table and one call.

Navigation rows carry layout links and child order as above. Columns
3, 4 and 7 through 16 retain schema facts, scroll status, name, disabled,
symbol, route presence, mode, key presence, high key, low key, back
and scroll selector. Columns 17 through 22 borrow back name, font
weight, text, label, search placement and controls. Use a distinct
candidate for each call. The UTF-8 outputs can outgrow the source pool
when labels are shared. Grow scratch on status 1 before retrying.

Each slot owns a 32-word row with a tag in column 29 (navigation 0,
dialog 1), byte count in 30 and child count in 31. Supply pack operation
0 to preserve child order, 1 to replace it (including empty) or 2 for a
dialog. Pack into fresh buffers before commit. A successful commit
returns the slot in the high word. Bit 31 in the low word requests
installation. A clear bit on success releases the returned slot if
nonzero. At publication attach each payload to the reader packet, then
resolve the child IDs in one pass. No borrowed offset survives an edit.

Presentation columns 85 through 93 give ordered actions. Zero skips
an action. Codes 1 through 9 select text selection, gesture, scroll
edge, blur, gradient, shadow, transform, press and animation. Stop on
the first error without publishing any of the candidate.

## For the lead

Please remove the five untouched native placeholders from the lead's
coverage.csv under R6. Only native/coverage.csv should list native.rs,
native_dialog_tests.rs, native_menu_tests.rs, native_menus.rs and
tab_bar.rs. We use the assigned 2,317 lines for these files.

No shared record edit requested. Join the lines in modules in order.
Deduplicate the schema, base, location and common types before the group
files. The projection group should lend one checked child-order array,
reader rows and text pool per epoch. The ABI examples marshal Rust
properties and scenes in oracle/adapter. The live K reader, scene
side insertion and property storage belong to their respective owners.

The lead's assembly reads join.list, which omits types and the duplicate
base and schema files supplied by the lead. integration/location.lsrk
contains the five required exact-location functions with tab indentation.
The lead's current common.lsrk predates SC_SHORT. integration/short.lsrk
supplies that constant only. Please update the lead's schema common
to the version with separate SC_SHORT and SC_NONE and drop this one
line from the native join in the same change. The old sc_copy/sc_byte report SC_NONE on exhaustion. Native now
normalizes short symbol and gesture writes, with checks in both joins.
The group's standalone checks use the newer schema. No shared type change
is needed.
