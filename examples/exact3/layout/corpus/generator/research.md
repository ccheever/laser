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

The generator uses base 006 table.lsrk unchanged. The host still supplies
the ledger shape projections to the three variety comparisons. The root
test outcome, including the stock paragraph failure, limits the rung.
