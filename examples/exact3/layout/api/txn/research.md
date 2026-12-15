# Transaction experiment

[observed] The paragraph-limit fixture from incremental/rollback.rs keeps
the parent epoch unchanged. Varying the number of writes exposes a charge
boundary at 31 distinct field edits plus one dirty key. Completion needs a
separate drain operation. The first slice compares remaining budget, spent,
visible value and result on every poll including zero credit. It uses a
prior-limit stack fixture. It does not exercise tree snapshots yet.

[observed] The local Apple SDK's TAPI stubs reject the installed LLD.
The check selects the system linker for native tests. Direct rustc consumers
of Cargo's LLVM 23 bitcode failed on the system linker, so the oracle builds
release dependencies with LTO off. Neither change removes sanitizer checks.

[observed] The landed tree implementation supplies immutable-payload
holds, slot reuse, split reparent and bounded ancestor walks. The K
journal stores these in 16-word tagged rows. A live tree test reuses a
removed generation, rejects its stale key, changes both fresh and recycled
children without saving fields twice and then restores the original.
The flat loans cost 128 bytes per log record plus 8 bytes per dirty key.
The linear duplicate scan can become quadratic. This is a regression
against NodeMarks and is unsuitable for deciding replacement.

## Revalidation queue baseline

The named workload is 32 rounds of 2,048 pushes and complete drains in
descending (depth, index, generation) order. Compare the median of nine
paired wall times after warmup, alternating first arm. Hash every popped
field and reject unequal hashes. Count backing array bytes at reserved
capacity, excluding input, stack and runtime. Both sides reuse the same
loans throughout. K pays the generated binding cost per heap operation.
This isolates the queue. It cannot predict integrated layout time.

[observed] The median for the first nine pairs was 1,017,708 ns in Rust
and 3,062,333 ns in K. Both backing arrays reserved 32,768 bytes.
The checksums match. No claim of parity. See oracle/bench.csv.

[observed] The adapted grid tests include incremental patching, cancellation
and rollback. An initial run of the stock link test with LTO disabled failed
with `no_leaf links lines::LineRecord` (1 instead of 0). The pinned release
profile gave 0, 9 and 56 leaf symbols in the three products and passed.
Only direct rustc oracle consumers now use Cargo's non-LTO profile.

[observed] A Rust harness using the examples' Fixed frame records both
initial and unchanged revalidations for ten root counts. Replaying the
root projections checks ordered keys, deduplication, receipt flags and
counts. Job service cost is supplied by the fixture. The complete poll
charge is recorded in roots.txt but not inferred from this projection.

[observed] The seven original style_forms tests yielded 208 service calls,
130 distinct, through the lengths group's capture adapter plus tree
admission projections. The same tests pass with both services routed
through K. The solver registry, writes, steps and Rust Send + Sync check
remain in the host. The style projection alone cannot establish jobs parity.

[observed] The paired products agree on stdout for five invocations,
including argc 8 and 9. Native dead stripping left 0, 2 and 2 symbols
matching the leaf family in no_leaf, seeded and with_leaf. The product
uses a one-frame K driver while waiting on jobs. Its fixed-size loans
cover exactly this workload. A second join changed the leaf service to
require an undo loan. The old call gave `la_leaf_table_edit mutates
result. Use edit result: at the call`. Passing undo and the new links
argument fixed the service boundary.

[observed] The first 79 transaction cases passed in three arms and
Wasm. That run picked up a newer adapter after compiling its library
and failed with `error[E0425]: cannot find function la_txn_wide_credit
in crate txn_k` for both suites. Rebuild the library before retesting.
The credit decision now follows child restoration, matching Rust's
order even when the current record cannot start a wide reorder.

[observed] A clean rebuild of the two sides passed 83 transaction tests
in optimized, sanitizer, Pilot and Wasm builds, 130 in the separate style
replay, 115 upstream exact-layout tests and 65 dependent grid tests.
Including ignored cases matters for the release symbol check. These runs
substitute only the operations named in the adapter.
