# Session wire study

The first five cases use Cursor on the pinned receive implementation. They compare
the unconsumed oversize slice and the exact boundary using a count and the last
two lines. The direct Rust test still needs the entire buffer at the ABI.
The host K snapshot has no read_reply. sa_chunk and sa_next stand in for it.
The compiler cannot accept a generic serde parameter. See the lane blockers.
