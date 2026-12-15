# Contract syntax member experiments

## Tool spelling

The diagnostic writer borrows the lexer byte-copy and validation helpers.
Eight Rust answers and one refusal test passed under all three engines.
The shared schema includes booleans and sum declarations, so explicit
native64 and wasm32 builds keep the fixed join. A named argument can
be punned in a call, which helps with the repeated output loans.

For the baseline use Tool::derive with a rotating set of UTF-8 names and
clauses, allocating a fresh result for each call. Alternate which engine
goes first. Record raw elapsed nanoseconds and allocated bytes per batch,
with checksums. These are exploratory timings on a shared host.

[Raw baseline](oracle/baseline.csv) records nine pairs after a warmup.
The rotating 100,000-call batch retained 2,100,000 bytes of cumulative
result capacity at the Rust boundary and 1,550,000 bytes through K. This
measures the live String capacity just before each drop, summed over calls.
It excludes transient allocations, process RSS and stack frames. The K
adapter lends an exact-sized vector and validates the returned UTF-8.
The shared host shows wide swings. No speed or shipping claim follows.

## Declaration and step construction

The joined release builds pass on native64 and wasm32. K checks field
counts, tag bounds and primitive widths before reserving a row. The
tree builder still supplies valid references. Splice targets fresh
storage, so a bad cut discards the staged prefix. The mark editor
checks breadth-first partitions before pushing child IDs in reverse.
This keeps slot ownership local to each stack entry. No dependency on
motion is needed inside these modules.
