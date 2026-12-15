# Integration

Production paths are listed in join, relative to this directory.
The shared types and world group precede reads. The read recorder is
frame-local. Tree can provide column slots without exporting its private
link or epoch tables. No shared declaration changes requested.

## Joining the recorder

The manifest follows types.lsrk and the World group. gc_read_begin starts
a recording with the previous wake hook and the development fault bits.
Pass false for recording outside presentation. Enter a scope with
gc_read_enter, passing owned=false for a global scope. Keep its GcReadState
and two u64 loans together. Spill index zero holds component slots 64 to
127. The other loan has triples of tag and two u64 payloads. Supply the
same outside loan throughout the presentation. Each gc_read_acquire
starts at cursor 0. On Full, preserve the successful prefix, expand the
loan and retry from completed. Only the completed prefix of the active
mask and the other lists is initialized. On a trap, discard the candidate.

gc_read_leave restores outside routing and latches an unwind. Frames can
read the scope's state before entering the next scope. Retain the current
loans with the candidate and supply fresh scope storage for the next run.
Abort discards the whole presentation, including its pending dependencies.
Frames publishes wake hooks and builds reverse indexes at commit. A row
dependency outside the mask stores the slot and index. Epoch and life
observations store only an index. Look keys and deadlines retain all bits.

## Observation requests

Call gc_read_access(op, recording) to select plain access (0), observation
before borrowing (1), observation on successful acquisition (2), or an
attached query observer (3). Unknown operations return u32 maximum.
gc_read_lookup returns the first matching ID or u32 maximum. A resource
refusal belongs to its provider and leaves no dependency. An unregistered
ID cannot substitute slot zero. Issue gc_read_acquire with the arguments
below at the phase chosen by gc_read_access. Supply zero for unused words.

| op | meaning | x | y | z |
|---|---|---|---|---|
| 0, 1, 2 | get, require, has | column slot | entity index | generation |
| 3 | query observer, once per acquired term and filter | column slot | | |
| 4 | resource | resource slot | | |
| 5 | tick | | | |
| 6 | before | now | threshold | |
| 7 | alive | index | | |
| 8, 9, 10 | len, is_empty, revision | | | |
| 11, 12, 13, 14 | changed, marked, changed_pages, pages | column slot | | |
| 15 | changed_subtrees | WorldPose slot | InHierarchy slot | Links slot |
| 16 | record raw dependency | tag | first payload | second payload |
| 17 | recorder row | full u64 slot | entity index | generation |

Frames supplies schema-checked slots and owner-relative u32 indices.
A raw dependency uses the declaration order in recorder.lsrk. Unused
payload words are zero. Use op 6 for coalescing. A raw Before inserted
through op 16 uses ordinary duplicate elimination. gc_read_has_slot reads
the current logical mask, even after clearing and reusing a larger loan.

## Native slots and bounds

Op 17 accepts a full native slot, like the Row payload of op 16. The
entity index and generation remain u32. Only a matching active owner
needs mask storage. gc_read_mark checks the full word index before
converting to a slice index. A native backing vector can use
gc_read_words for its total length and gc_read_window for a loan of
just the selected spill word. Offset counts words from the start of
the spill, local addresses the inline word or the loan. An absent
word is an empty loan. gc_read_contract takes the target usize
maximum as last and returns u64 maximum for checked overflow.

## Tree provider

The standalone build follows world/join through staged.lsrk, including
the store declarations, allocator and upcoming slot plan once. It then
uses tree/api.lsrk before reads/join. The combined build already supplies
these dependencies. For Tree operations 0 through 5, call
gc_read_tree_effect with the operation, bit index, Links and WorldPose
slots, context and entity. Visit bits 0 through 6 in order. A zero target
is inert. Apply other targets as in gc_read_acquire with earliest=false.
On Full retry the same bit. Tree supplies the mask and owns traversal.

## For the lead

The authoritative group ledger uses wc -l, totaling 1,563 lines.
The lead can regenerate the aggregate using oracle/ledger.py --groups.
Recorders should pass u64 native slots to gc_read_has_slot. The group
requires no change to the shared K types.
