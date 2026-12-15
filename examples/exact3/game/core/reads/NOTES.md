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
