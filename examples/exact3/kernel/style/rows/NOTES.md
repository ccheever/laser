# Row interfaces

## For the lead

Keep this group after wire, lengths, shapes, calc and storage.
The integrated copy of row_json exposes the dimension projection.
Use the original wire tag with the first three payload words. The
schema provider adds the vendored sc_next and sc_has declarations.
The storage overlay adds a constant to forwarded.rs and changes
check_finite in that copy only. The check compares the unmodified
schema.rs output separately. Neither change edits the schema input.

## Traversal

Supply five zeroed u64 words for each shorthand scan. They hold
the absolute cursor, depth, pending start plus one and last
published half-open interval. Pass the next byte window at the
cursor. Supply last on the window ending at the input length,
including an empty final poll after a trailing value. Result zero
requests another window. One publishes a span. Two reports a slash
and three ends input. Four rejects a corrupt cursor, depth, start
or buffer shape. No byte needs to be carried across windows.
The only delimiters are ASCII. The original UTF-8 input remains
borrowed, including when a window cuts through a code point.

The four physical rows occupy bits 0 to 3 in top, right, bottom
and left order. Bits 4 to 7 are logical block start and end,
then inline start and end. Request direction only on an inline
row. In hit testing a value of 2^32 requests the resolved length
at basis zero. Otherwise the low word is the output f32.

A StyleMask has four words. ks_rows_ids writes the selected byte
ordinals in ascending order. It reports the required length even
for a short destination and 257 for a malformed mask. The row
finite check reads Number as binary64 and Vec2 and DashArray as
binary32. Child results are separate from the scalar lanes.

## Values and output

LineHeight uses tags 0, 1 and 2 for normal, number and length.
The numeric payload preserves f32 bits. In a resolved height the
upper word holds finite, valid and present in bits 0 through 2.
For parsing, an all-ones u64 means refusal. The CSS writer accepts
tags 29 through 31 for heights, 32 for a plain CSS number and 33
and 34 for rem and em. The 192-byte output buffer holds even two
signed shortest subnormal binary32 strings and punctuation.
Writers return the full required length. Retry on insufficient
capacity without consuming a partial spelling. Requests 256 and
257 on dimension output ask the segment and comparison owners
for CSS. On relative output zero refuses the request and 256,
257 and 258 select capped text, hairline and font math.

The finite scanner uses shared/props.lsrk. ks_rows_snapshot takes
the ordered active IDs from ks_rows_ids and the four written words.
Width zero refuses malformed input. Supply 520 independent u64 words.
Start ks_rows_request at 256. A result from 512 through 767 requests
one projected row with that base subtracted. Read only that ID,
then send its KsRowValue and validity. Zero means malformed input,
one means success and 256 through 511 names the first failing ID.
Discard the snapshot on completion or failure. The caller keeps all
typed handles immutable for this scan. ks_rows_action maps RowValue
ordinals into the scalar or nested request for ks_rows_finite.

### Waiting ledger

The shared oracle failed in shared.waiting with
`KeyError: ('StyleValue', 'kernel/style/src/style/cells.rs')`.
Recompute SEAMS.tsv from the partial rows in the current group ledgers.
Use 1087, 163, 49, 85 and 219 lines for the five rows paths in ledger
order, matching the assignment. No change to types.lsrk requested.

The joined overlay produced E0061 in env.rs and cells.rs. The environment
adapter calls flattened(n, None) or flattened(n, Some(env)) while the
calc adapter exposes flattened(n). In the disposable build only, rows
supplies rows_projection to call flattened and the newly separate
ks_calc_resolve with projected fields for Some(env). Remove this glue
when the two groups agree on one signature.

## For the lead

At 2eb275736a the root check and shared/vendor.py stop at
`AssertionError: storage` in oracle/groups.py. Please populate the
header-only storage/coverage.csv from the twelve root assignments
or let groups.py read those twelve paths from coverage.csv. The rows
runner verifies that subset against the root table and uses every
group manifest in GROUPS order. The root join now adapts both old
environment calls. The earlier local rows_projection is gone.

The new rows code consumes the linked value, dimension, calculation,
insets and paint declarations in the production join. The scoped
borrow uses key 1 for one call. To retain it across calls we need a
lease from the calc owner with an entry kind, real registration key,
immutable pair range or authored text and release after a snapshot
swap. Expose the corresponding theme table, palette and report rows
for the current thread plus holds for platform, wide and profile IDs.
The plain color functions cannot recreate that state from an ID.
The generated snapshot needs a typed get, detach and commit interface
for ordinary, cold, rare and animation blocks, including the default
payload and both masks. The grid parser consumes external tokens
and comparison references. Please expose the token pool, track and
placement holds and canonical row spans together with the live wire
cursor. The row-local code cannot mint those handles. No extra copy
of a shared declaration is needed.

### CSS payloads

The renderer takes KsLineHeight and KsRelativeEntry, calls the shared
environment hooks and borrows tree pairs through ks_comparison_find.
The text arm of a comparison still needs an immutable authored string
view. The current public accessor copies through Comparison::css.
Please expose a single borrow of either the text span or the tree for
the lifetime of a render operation.

### Nested row checks

The finite adapter now projects raw data and calls ks_rows_nested_finite
and the two motion validators. For TransformOrigin the published check
reads only two floats. The Rust payload contains two Dimensions. The
local K check uses both scalar words on each axis including both Calc
offsets. Please add that representation to the shared check. Pending
projection tag 37 is private to the masked scan.

### Grid cursors

The rows overlay now drives ks_grid_check_decode, ks_grid_check_encode
and ks_grid_parsers in the combined library. The reader lends its next
bounded window without advancing and consumes the exact prefix returned
by K, even on a string refusal. Status 7 lets the writer append an
oversize canonical text after K supplies its four-byte prefix.
GridTracks::parse_wire and GridPlacement::parse still borrow the
external grid owner. An immutable token stream and held row blocks
are still needed to eliminate its Rust constructors.
