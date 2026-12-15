# Response to the independent HTTP audit

## F3. Reservation and refusal

The iterator starts with one packed slot on the stack. K requests a
queue after checking membership and charging fallback credit. At that
point the adapter reserves the matching slabs with try_reserve_exact
and copies the live head. It also reserves descriptors, offsets, field
storage and seen flags fallibly. K still owns matching, budget, order
and publication. Rust supplies buffers and the core's row and sink APIs.

The test allocator in `oracle/generated.rs` rejects requests of 4 KiB or
more during ingestion. A 512-row ordered input succeeds with zero or
positive credit. Reordering with zero credit reports BudgetExceeded.
Reordering with credit reports AllocationRefused. The fallback still
reserves for the old row count when used. The test covers the initial
allocation and refusal boundary, without claiming equivalent peak usage.

## F6. Generated input

Sixteen entries each receive a million comparisons against the stock
Rust build. The token tests include all tag bytes, incomplete UTF-8,
escapes, numeric scaling, whitespace, bounded strings and nesting.
The stream cases vary row order, keys, skipped values, credit and
truncation. The driver checks edits before failure, iterator progress,
receipts, delivery verdicts and final collection contents.

The run found a zero-credit mismatch for the escaped name
`"la\u0062el"`. Before the fix the K replay failed the new Rust vector.
Rust subtracts the opening quote from zero. K now signals that event.
The release reader continues with wrapped credit and the debug adapter
reproduces the checked subtraction panic. A separate debug probe compares
both builds on empty, unquoted, complete and incomplete input.

## F7 and F8. Shared code and evidence

The base files match snapshot 006, including the strict hexadecimal
reader and its dependencies. The check prints matching snapshots and
requires the latest bytes. It measures completed example runs and
compares nonempty stock and candidate cost traces with the committed
rows. Successful K calls advance a counter in the scratch bindings.
Each comparison also rejects a substitute that returns the Rust answer
without calling K. A follow-up peek is excluded from that counter.

The five implementation files rejected 197 of 200 sampled changes.
Additional replay checks cover a reused move tree, stale slot bounds,
move anchors, empty keys, hexadecimal limits and unpaired surrogates.
A cursor that does not advance fails immediately. The three equivalent
changes and the reviewer's decimal scaling change are explained in
`mutation-survivors.tsv`.

The complete run passed 376 tests on each arm and wasm, with 18
targeted mutations rejected. Six debug tests passed and one failed.
Stock and adapter both reported (2, 4, 0, 1) at cost_controls.rs
line 385 where the test expected (2, 10, 0, 1). All seven release
tests, both examples, 32 fetch tests and 58 cost comparisons passed.
The original assertion remains enabled. The gate exits nonzero.

The separate rerun of the seven reviewer edits is recorded in
`oracle/audit-mutations.tsv` with current source lines and the first
failing test for each refusal.
