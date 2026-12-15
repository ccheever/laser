# Core-plan experiments

## Index scalar operations

The pin's geometry module is private. The harness links exact-core-plan
and includes the unchanged index source to observe private answers.
It harvests the estimate, key strings and push order from the original
membership test. The first replay checked the corresponding split and scalar cases.
The stateful replay below adds membership and rollback.
The two-module units build imports CpMeasurementToken directly. Standalone
tests and wasm join types once because target builds cannot import.
The predicate rejects negative, infinite and NaN heights while keeping
signed zero. An empty right subtree returns its parent's rounded end.

The prefix workload times alternating Rust and K queries over 16,384
prebuilt nonuniform positive and zero heights. Compare the checksum of
all f64 bits for the same deterministic sequence of 200,000 queries.
Each pair reverses arm order. Record elapsed ns including adapter calls
and process peak RSS separately. The optimized Rust and K arms share the
same loop and use rustc -Copt-level=3 and Laser --release --lean.
The experiment does not establish performance parity.

Dependency snapshots are byte copies of available production K from
engine/core, engine/core-eval, motion, num, plan, kernel/schema and scene
at Laser c1d03708, plus base 002. core-data and core-regions are absent
there. No dependency stand-in is needed by these scalar operations.
No Rust test source changes. The stock native rustdoc experiment with
flags only on the final crate failed with E0432 (no exact_scene::FieldHints).
Giving dependencies the same flags via RUSTFLAGS fixed it. The default
and native inventories include hidden items.

## Persistent index

The new stateful replay adds complete push and rollback commands for
both branches of the growing-either-end test. The private oracle includes
the pinned geometry source as Rust, which also includes sum_tree. No
generated K depends on Rust. The K join takes the unmodified UTF-8 scalar
and validation routines, initially from base 002 and now from 003. Native record imports remove the
need to concatenate declarations for the scalar library. A record argument
still cannot cross this module boundary. For the owner, join once.

Hash buckets live in spare fields of internal nodes. The leaves retain
UTF-8 spans and heights. Linked bucket entries use offsets within the tree.
The checkpoint holds one metadata preimage. Journal only overwritten nodes
of the original tree, discard appended trees on rollback and move the
published suffix down on commit. Rebuild checks finiteness before
publication. A point change checks its path to the root first. Window
traversal skips zero subtrees. Sparse segments are sorted and coalesced.
Unlike Rust, a recentering push refused for overflow discards its candidate
tree immediately. Use rollback after an armed refusal. Capacities are
u32-bounded. This trial does not establish allocator failure equivalence.

The first positive-side noise mutation survived (11/11 passed). A 9.005
candidate against 9 exercises the negative side of h - size. Adding 8.995
refused the mutation. The initial paired prefix run in baseline.json used
nine measured pairs after warmup. The median elapsed K/Rust ratio was
1.73. Median process peak RSS was 4608 KiB for K and 5376 KiB for Rust.
RSS includes the runner and allocator. The Rust allocation counters in
integration cannot see allocations in the K runtime.

Stock and adapted plan each produced 457 passed, 1 failed. Both ledgers
were byte-identical. The unmodified ledger expected 81 apps and 101 plans
and both executions saw 83 and 103. The extra rows were frame and web-fixture/routes/appearance.
The apple-appearance row changed too.
The census test reports at tests/census.rs:344
`census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger`.
The real dependent exact-core-cost passed 25, ignored 6. Do not waive the
plan failure or claim rung 3. Other baseline probes failed as follows.

* exact-core-layout tests/turns.rs:576 reported
  `65544-byte allocations` with left 2 and right 3. turns/census.rs:311
  reported `LayoutJob::txn_set_text_style is a public call with no place in engine/core-layout/tests/turns/census.rs`.
* exact-core-link and exact-core-engine reported
  ``error[E0063]: missing field `clipboard` in initializer of `Links` ``
  in core-link tests/fixtures including products/source.expr, flex.expr,
  unread.expr and body.expr. The --lib --tests probe failed too.

## Coordinator sync at a4758abd

Refreshed direct dependency sources including core-data and core-regions
and upgraded the base snapshot from 002 to 003. These are unchanged
production K files without nested vendor trees, harnesses or the separate
plan/observe crate. The index consumes base_scalar and base_validate
directly from the new snapshot. No missing Exact3 helper stand-in. This group uses no libm calls.
Its K hash and byte-equality loops replace Rust HashMap access. The
base map requires a separate slice of slots and one contiguous text
slice. The index searches embedded bucket heads and reads key spans
from its own arena. Creating temporary map and text copies per lookup
would change ownership and cost.

## Splices, previews, work and diagnostics

Pinned test-mode Rust exposes the test-only counter. The harness now
compares word 9 on lookups, prefixes and nonempty and empty epoch
queries. Those tests observe reads across actual tree shapes. K also
counts work on writes. Some accounting differs because the K representation
co-locates tree and hash entries, journals preimages and skips full clones.
The Rust test facade still accumulates across indexes on a thread. The
test-only visit Cell in SumTree has no separate K projection.

Splices accept moved positions or lookup requests. Check every moved key
against its old slot before publishing a candidate. Reuse key spans and
compact after checkpoint retirement when dead bytes exceed live bytes.
Compaction scratch is optional. On allocation refusal the original
spans remain valid. A preview batch saves only affected paths and undoes
them in reverse before returning, including on failure. A preview handle
cannot be held across calls. Order snapshots are copies into caller
storage. Compare their actual bytes and every end, including empty keys
and multibyte text. Also compare the individual key copies and all seven
error spellings. The mounted adapter only needs the subset called by Rust.
No separate Rust map supplies K with its answers.

Initial expanded replay failed with `test_cp_preview 0 7302` and
`test_cp_measure 0 1202`. Rust accepts signed zero but canonicalizes the
stored height to positive zero here. K originally kept its sign. The
second failure compared an input-only end word to zero. Preserve the
input word in the recorded reply and explicitly compare the count. The
first compaction attempt also failed Lean certification. Splitting
copy and relocation loops restored the checked result. Residual arithmetic
and bounds checks remain live. See BLOCKERS.md for the diagnostics.
