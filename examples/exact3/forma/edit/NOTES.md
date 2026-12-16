# Edit integration

The default check uses the lead's production join through edit, with
one copy of the schema, the core parser and the providers selected by
the earlier groups. The independent mutation command joins just core
and edit. The order of the eleven edit modules is in JOIN.txt.

## Calling the editor

The input packet is little endian. It starts with an operation count,
followed by 17 u32 words per FormaOp in shared field order. Tags 0
through 11 follow Op declaration order. Strings and lists use packet
offsets. Text starts with a byte count. A list starts with a count
followed by offsets. A condition row points to a key and value. A
WhenLine points to conditions, a value and an optional comment.
Missing optional fields use 0xffffffff. See oracle/packet.rs for the
wire writer. A role table contains repeated system bytes followed by
counted names. The adapter lends well-formed tables built from Rust
strings and the grammar supplies a validated tape.

Pass the same packet and roles for every segment. Start at zero.
Mode 0 applies checked edits and mode 1 applies only Restore rows.
Modes 2 and 3 are the two importer paths. Private batch probes use
modes 4 through 6 for writes, additions and mixed runs respectively.
A successful segment returns the following words in the result loan.

| Slot | Meaning |
| --- | --- |
| 0 | Next operation index |
| 1 | Operations remaining |
| 2 | Staged text byte count |
| 3 | Diagnostic byte count |
| 4 | Staged Restore byte count |
| 5 | Compare the two folding projections for a rename |
| 6 | Request final validation with the supplied vocabulary and params |

Each Restore stores line, number to remove, original newline bit,
line count and counted original lines. Keep CR as data. Status 1
refuses the job. Status 2 requests larger storage, 4 signals invalid
input, 6 declines a private batch and 7 requests one ordinary step.
Retry at the same index with the prior text. Scratch bytes outside a
reported result carry no meaning. Discard a cancelled job and its
loans. A trap leaves work charged unknown.

Status 4 comes before any other answer, in this order: a result loan
shorter than seven words, a packet shorter than its count word, a mode
above 6, a start past the count, a count past the records, then any
record whose tag, offsets, lengths, list counts, flags or UTF-8 the
packet cannot back. A restore under modes 0, 2 or 3, or any other
operation under mode 1, is then a refusal (status 1). The batch modes
4 to 6 have no such gate; a restore only ends their run.

A slice that K must read whole (the source, the packet, the role
table, a design's token names) first goes to forma_edit_size. A size
above 4,294,967,295 is the refusal `the edit exceeds the 32-bit
storage limit` (forma-edit, line 1, column 1), returned without
building the slice. Scratch loans are capped at 4,294,967,295 and grow
on status 2; when every loan is at the cap and K still asks for more,
the same refusal ends the job. The adapter never narrows with `as`.

A name or value the adapter cannot lend whole goes in parts, each at
most `PART` bytes (one slice in production; the probe lowers it):

- Role keys: zero one byte per role plus one, call
  forma_edit_role_part(roles, part, at, state) for each part, then
  forma_edit_role_done(roles, size, state). The result is the role row
  id or 0xffffffff.
- Token lookups: also zero one byte per token name and call
  forma_edit_lookup_part beside forma_edit_role_part; then
  forma_edit_lookup_done(names, roles, head, size, role, state, err)
  with the name's first 1024 bytes as `head`. Bit 32 marks a refusal
  in `err`; 2048 bytes of `err` always suffice.
- Resolve: a name no longer than one part uses forma_edit_resolve; a
  longer one zeroes one flag byte per declaration plus one and calls
  forma_edit_resolve_part, then forma_edit_resolve_done. K keeps a
  refusal's first 1024 bytes of words and counts the rest, so `err` of
  2048 bytes suffices however many declarations the list names.
- meta_word: fold forma_edit_meta_bare(part, bare) over the value's
  parts from `true`, then forma_edit_meta_piece with step 0 for each
  key part, step 1, step 2 for each value part and step 3. A piece is
  at most twice its part plus two bytes.
- Declaration::set lends the value's first 8 bytes and its length.

On request 5, lend both checked projections to forma_edit_settle.
The shape includes token and tuple boundaries and ordered icon fields.
The number loan preserves binary64 bits. On request 6, return any
checker diagnostics. Publish only after both requests have succeeded
and slot 1 is zero. forma_edit_publish returns the inverse permutation.
Each job and declaration lookup session retains its own backing storage.
No K arena, borrowed text view or pointer crosses the call boundary.

## For the lead

No shared layout change requested. The final public folding entry
belongs to the folding group. The driver calls the current crate API
for checking and parameter layout. It installs every available preceding
adapter from GROUPS.tsv before replacing the edit modules.
