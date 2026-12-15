# Route owner experiments

## Live entry selection

The standalone harness compiles the original private covered function
against a five-column Entry fixture and runs 96 deterministic examples.
The engine harvest uses the actual scene rows. Shuffling ties, changing
the selected interval and removing mounts matter independently. Keeping
stable input positions in an index avoids rearranging borrowed entries.
The insertion sort and subsequent scans can take quadratic time.

The first selector run passed the three arms. See evidence.json and
oracle/bench.txt. The benchmark includes flattening, scratch allocation
and output transfer on every K call. The counting allocator sums requested
Rust heap bytes, including bridge buffers. K uses no heap in this function.
Over 5,000 calls the K path asked for 5,120,000 bytes versus 3,200,000 for
Rust on sorted input. Time varies on the shared machine. These short runs
measure the selector with reduced input records and give no evidence of
whole-engine parity. No language change proposed.
