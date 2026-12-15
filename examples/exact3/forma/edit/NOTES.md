# Edit integration

The default check uses the lead's production join through edit, with
one copy of the schema, the core parser and the providers selected by
the earlier groups. The independent mutation command joins just core
and edit. The order of the ten edit modules is in JOIN.txt.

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
