# Web derives audit response

The independent audit reproduced the credited behaviors and found gaps in
the checks. Its extra inputs agreed with the original code. The wrong
answers below came from deliberately changed K. The production algorithms
in these nine K files are unchanged.

## F1 · Reproduce the joined build

I reproduced the snapshot assertion at the integration revision. The
group now vendors base text from snapshot 007. [The join](oracle/join.py)
reads the expressions source order and compares the imported base files
by content with the latest snapshot. It no longer executes the peer's
snapshot-specific assertion. It also stages the active walk and facts
payload functions used by the linked tests. No sibling file changes.
[The driver](check.sh) resolves its own directory and scratch directory,
takes the tools and trees from the environment, and needs no Rust source
in K-only mode. The joined builds run on native and wasm32.

## F2 · Input order

The [Rust oracle](oracle/audit.rs) sorts and deduplicates spans with
a BTreeSet. The audit's three strings, including the empty string,
capital dotted I and trailing tab, must yield indices 1, 0, 2. The
output starts poisoned, so a missing shift cannot reuse a zero.
The replay includes duplicates and nonadjacent insertions. The
[generator](oracle/generated.rs) varies lengths, order and duplicates.
The negative replay disables the insertion loop. The exact input also
runs on [wasm](oracle/audit.mjs).

## F3 · Resource fields and graph value edges

The pinned Rust helper supplies version, pending, failed and failure
answers, including opcodes 43 and 44. The [graph fixtures](oracle/graph.rs)
separate a seeded frame from a clean vertex and an outer capture in both
walks. The negative replays drop the pending branch and force each
outcome of the frame choice. [Graph tests](oracle/edges.mjs) also cover
stack underflow, cycles, jumps, short circuits, callbacks, sends,
stores, operand arities and the distinction between control and data.

## F4 · Classification of non-string values

The input with kind 1, row [0, 2, 0, 0], empty text and credential 0
must return site 0 and set its mask byte. A strict greater-than test
fails this replay. Prop 3, select elements, credential mode and
multiple sites have separate cases. The linked adapter now feeds the
live finite alternatives to K. [Table tests](oracle/tables.mjs) cover
each kind and property in both modes. A direct private helper test in
[bounds.lsrk](oracle/bounds.lsrk) also checks ASCII Z, which is absent
from the private keywords and therefore invisible in the public test.
