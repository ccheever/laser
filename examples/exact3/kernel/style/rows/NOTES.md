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
