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

## Checks

Run `./check.sh` in this directory. The shared runner records the Rust
fragments in oracle/adapter/cases.py, replaces them in a scratch copy,
and checks the file-host and SQLite suites. Read coverage.csv for the
scope of each claim. The other groups retain their Rust implementations
during this check.

* Lean approved 2 sites and retained 1 check.
* All three arms replayed 490 fixed and seeded vectors and 260 distinct observations.
* The check rejected 28 targeted changes and 11 skipped calls.
* The independent kmutate sweep rejected 39 of 40 changes.
* File-host passed 1007 tests and SQLite passed 56.
  Together they skipped 124 by default.

## For the lead

No change to the frozen shared declarations.
