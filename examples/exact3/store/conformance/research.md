## First differential

The pinned release Rust tests passed (85 cases, 10 ignored in the two
packages together). The first replay uses explicit u32 lengths, borrowed
bytes and fixed-width wrapping arithmetic. See evidence.json for counts.
No replacement timing claim follows from scalar tests. Shipping Rust stays.

## Generated operations

202 schedules of 400 steps include every seed in the reference test,
the maximum seed and a fixed additional seed. The unmodified generator is
included by path in the oracle. Six ordered prefix lengths and rolling
FNV-1a digests per seed cover all encoded bytes. A digest collision is
possible. The adapter replaces generate.rs in a scratch copy, including
the module used directly by the dependent. The Wasm replay explicitly
requests 8-byte takeover suffixes to match the native Rust oracle.
The production encoder allows both 4 and 8. The record import update
does not cover passing an edited ScStream to sc_pick.

The bench alternates nine 32-seed pairs after a warmup. Medians were
10.36 ms Rust and 10.05 ms K. Requested allocation totals were 10,754,811
and 3,715,072 bytes, including one output buffer per seed. The allocator
counts Rust heap requests, including the loans, with no tracking of stack,
peak RSS or allocator reuse. K uses no heap internally. Both hash the same
encoded bytes. The encoding cost and instrumentation favor no conclusion
about trait-level throughput. Raw samples are in oracle/baseline.csv.
