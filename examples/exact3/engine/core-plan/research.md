# Core-plan experiments

## Index scalar operations

The pin's geometry module is private. The harness links exact-core-plan
and includes the unchanged index source to observe private answers.
It harvests the estimate, key strings and push order from the original
membership test. The first replay only checks the corresponding split
and scalar cases. It does not establish membership or rollback yet.
The two-module units build imports CpMeasurementToken directly. Standalone
tests and wasm join types once because target builds cannot import.
The predicate rejects negative, infinite and NaN heights while keeping
signed zero. An empty right subtree returns its parent's rounded end.

The baseline workload will time alternating Rust and K prefix queries
over identical prebuilt nonuniform positive and zero heights. Use the same
deterministic index sequence and compare the checksum of all f64 bits.
Record raw elapsed ns, reverse arm order each round and collect peak RSS
of separate processes. Include adapter costs. Do not infer parity.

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
and validation routines from base 002. Native record imports remove the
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
and both executions saw 83 and 103. The apple-appearance row changed too.
The census test reports at tests/census.rs:344
`census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger`.
The real dependent exact-core-cost passed 25, ignored 6. Do not waive the
plan failure or claim rung 3. Other baseline probes failed as follows.

* exact-core-layout tests/turns.rs:576 reported
  `65544-byte allocations` with left 2 and right 3. turns/census.rs:311
  reported `LayoutJob::txn_set_text_style is a public call with no place in engine/core-layout/tests/turns/census.rs`.
* exact-core-link and exact-core-engine reported
  `error[E0063]: missing field `clipboard` in initializer of `Links``
  in core-link tests/fixtures including products/source.expr, flex.expr,
  unread.expr and body.expr. The --lib --tests probe failed too.

## Coordinator sync at a4758abd

Refreshed direct dependency sources including core-data and core-regions
and upgraded the base snapshot from 002 to 003. These are unchanged
production K files without nested vendor trees, harnesses or the separate
plan/observe crate. The index consumes base_scalar and base_validate
directly from the new snapshot. No missing Exact3 helper stand-in.
