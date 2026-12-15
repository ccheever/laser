# Native log segments

K rejects invalid physical extents and end bounds before the file read.
It compares the number of discovered segments against the root's named
count after the caller compares the identity tuples. The only permitted
surplus is one segment after a root naming just one. A shared frozen
frame adds two units to the covered prefix. A prior chain or a sync
through that prefix avoids a redundant barrier.

The replacement decisions include the ordinary and forced thresholds,
an empty live segment, the barrier on the old file, allocation rounded
to one MiB with two units reserved and compaction at idle. K preserves
the early return when flushing a frozen segment or freezing a live one.

Rust owns the segment and file maps, tuple comparisons, web chain
decoder, staged allocations and buffers, layout and root publication,
barrier execution and original error payloads. K consumes scalar
observations of these objects. The generated Rust code leaves the
original errors at each rejected branch.
