# Generator findings

Every seed is recomputed from its initial stream state. There is no lookup
of test results. The oracle compares every element, both dimensions, every
text byte, property order and payload, child order and depth. A second
comparison asks the packed adapter for the original Node type and uses
Rust equality. A build of that adapter with an early return must fail.
The generator is substituted into the root scratch Rust test workspace.
The source split also keeps all tests in generate.rs intact.

The K allocator owns a linked child list with parent links, a sorted property
list per node and a variable-size byte and track area. Allocation failure
poisons the attempt. No part of a failed tree is published. The few local
arrays in scenarios have bounds from the actual grammar. For example a
five-child replaced context has at most three images and two fillers. A
margin tree descends at most twice and the deepest section can add three
markers. The emitted tree has no additional fixed node or depth limit.
A failed generation can be retried from the same seed without a saved
stream. The prefix rather than the entire backing storage is observable.

The Lean checker rejected the original short loops copying adjacent
fields of a property and a node. Copying the three and four scalar header
words explicitly leaves the variable-length payload loops intact. See
arena.lsrk. The separate probe tests include invalid button contexts,
legacy combinations and a preceding inline sibling.

The generator uses the unmodified base 007 table. Each new seed yields
a preorder tape. The generator splits it into the same four columns that
the document and shape writers consume. It renders HTML and both ledger
keys in K. Three separate tables store spans into one byte pool. Only
new keys advance the pool cursor. A duplicate reuses the temporary tail
on the next lookup. Full-byte comparisons distinguish hash collisions.
The public call publishes all three totals after the last seed succeeds.

Native and Wasm compare two sets from each of 14 corpora against Rust.
The legacy sets have 3,000 seeds each and the other 26 have 500 each.
The replay additionally compares exact key bytes for one seed in every
family, three-seed prefixes, capacity boundaries and invalid ranges.
The Wasm test build uses a 128 KiB stack for the local arrays in replay.
Production callers lend scratch columns and tables. The adapter tests
replace or omit population results, omit labels and skip generation.
Each must fail against the same independent Rust observations.
