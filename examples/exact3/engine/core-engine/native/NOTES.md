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
