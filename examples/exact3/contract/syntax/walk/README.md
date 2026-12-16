# Contract syntax traversal

This group covers `src/walk.rs` and `src/spans.rs`. See [the crate plan](../PLAN.md)
for packed row IDs, UTF-8 ranges and ownership. Each cursor borrows one
checked document. The document owns its rows, u64 cells, ranges, edges
and bytes. The caller lends scratch space and owns the visitor itself.
K chooses slots, names, order, traversal progress and publication lengths.
The editor stages changes on a private generation and publishes only after
success. Drop all scratch and unpublished changes on cancellation, refusal
or a trap. Retry with fresh cursors. A trap has unknown charge.

## Interface

| Rust item | K counterpart and owner |
|---|---|
| Binds, Default, NONE, one, slice | CsBinds in a CsWalkItem plus a single-name slot. Names borrow the document. |
| Binds::iter, contains, is_empty | cs_binds_at, cs_binds_contains, cs_binds_is_empty read the loan in source order. |
| ScopedChildLists, ScopedChildListsMut, Fixed and Arms | CsWalkCursor holds the parent and the two ends of the window. Fixed immutable windows include both empty slots. |
| ChildLists, ChildListsMut | The same cursor with binders ignored. |
| Iterator::next, DoubleEndedIterator::next_back on all four | cs_walk_next uses cs_walk_pop and cs_walk_arm. cs_walk_fixed_pop checks caller-constructed Fixed endpoints. |
| Node::child_lists, scoped_child_lists, child_lists_mut, scoped_child_lists_mut | cs_scoped_child_lists with the mutable flag. The editor owns returned range slots. |
| Node::children, exprs | cs_children and cs_node_exprs create forward cursors. |
| Expr::operands, scoped_operands, operands_mut, scoped_operands_mut, next_operand, OperandsMut | cs_scoped_operands and cs_walk_next. The editor can replace a returned cell or edge slot. |
| Node::walk, Walk, Walk::next, Expr::walk | cs_node_walk and cs_expr_walk start explicit preorder stacks. cs_walk_advance owns push and pop. |
| VisitSpans::visit_spans, all leaf, record, variant, vector, option, box, tuple and map implementations | cs_visit_spans produces ordered location requests. cs_span_request exposes each value. cs_spans_commit rebuilds keys in the staged document after visitor replies, sorting each logged map by stable merge sort and keeping the last equal key (ExpressionRanges included, also callable directly inside the crate). cs_walk_dispatch and cs_walk_map_step drive opaque implementations; for a generic map K runs the merge sort and asks the host only for single Ord comparisons. |
| Step::span | cs_step_span borrows the final span ID of the step. |

## Calling and testing

The [handoff](NOTES.md) describes the cursor, output layout and capacity
checks. See [the study](research.md) and [run evidence](evidence.json).
K consumes checked occurrence trees in the shared representation. Text
ranges point at validated UTF-8. Names compare byte for byte. Neither
source decoding nor motion arithmetic is part of these two files.
The tree group supplies the field schema and shape lookup. The full
production build joins lex, tree, members and walk in plan order.

Run from this directory with LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR
and LASER_CACHE_DIR set. For the Rust checks, point RUST_TREE to the
pinned reference, use its pinned Rust toolchain and export K_PIN and
EXACT3_PIN. The lane environment supplies the tools and pins.

- `./check.sh build` verifies and builds the standalone module and
  the production join for native64 and wasm32 without a Rust tree.
- `./check.sh` also compares the committed Rust answers, runs three-arm
  tests and Node WebAssembly, rejects named faults, captures the syntax
  suite, compares its trees, runs the two Rust suites with the replacements
  and checks that bypassing each adapter call changes the result. A fresh
  scratch directory contains the logs. On success the last line names
  the new evidence.json there. The checkout stays unchanged. The tracked
  evidence is a snapshot from the last recorded run.
- To check which functions the native replay reaches, run
  `python3 -B oracle/reach.py RUN` with the scratch directory printed
  by the full check. Each trial inserts a checked out-of-bounds read
  at one function entry. The script requires a successful control,
  a successful build for each trial and an executable failure.
- For the additional mutation sweep after a build, run
  `bash oracle/mutate.sh walk.lsrk binds.lsrk` and
  `bash oracle/span_mutate.sh`. Each command prints its scratch path.
- `./check.sh bench` runs the baseline below.
- `RUST_TREE=... bash oracle/scale.sh RUN` times reversed-key map
  rebuilds (1,000, 5,000 and 15,000 keys) for stock Rust and the K
  adapter, both release builds, in the scratch directory of a full check.

The harness uses the same smaller join for three-arm replay, Wasm and
the Rust adapter. In scratch it replaces the two reference implementations
and retains the inline tests byte for byte. Generated field projections
marshal loans in storage order. The bridge keeps the Rust API, including
the public enum variants, reference lifetimes and disjoint mutable loans.
It allocates temporary buffers and maps row IDs back to loans. Rust
executes the caller's closure and generic trait calls, including Ord,
and materializes the resulting collections. K decides which field, edge,
binding or comparison to request and what to publish. When Rust rebuilds
a map from K's answer it does not sort: it appends K's entries in K's
order and panics if a key is not greater than the one before, so a K
that skipped a rekey fails the check instead of being repaired by
BTreeMap. Deep projection (Node::walk, Expr::walk) reserves rows and
drains a work list, so it uses constant Rust stack at any depth. The adapter can
allocate and eagerly materialize an iterator even where Rust streams it.
Only the two group files are replaced in these runs.

There are 649 production K lines in this directory (`wc -l` of
binds.lsrk, spans.lsrk and walk.lsrk). Excluded scaffolding: 74 lines of check.sh, 2,428 lines of test and oracle code
(tests.lsrk and every file directly under oracle except the .txt and
.tsv data), and 1,062 lines under oracle/adapter.

## Bounds and failures

The Rust projection checks table endpoints before appending. The ABI
takes u32 lengths. An overflowing endpoint fails before a narrowed
reference can reach K. The iterator API has no error channel, so an
unrepresentable input fails explicitly at the bridge. The probe tests
lengths at and above the limit without allocating giant arrays.

Constructing ScopedChildLists::Fixed directly can expose an invalid
index. K reports CS_OVERFLOW and the offending index. The adapter
translates it to the original bounds panic. The check compares both
directions in separate processes against the stock Rust crate.
For ordinary traversal and edit scratch refusals see [NOTES.md](NOTES.md).

## Baseline protocol

Measure view preorder on the first inline walk test. Both paths fold
line numbers in order and compare checksums. Use the median paired
difference in elapsed nanoseconds for nine samples with alternating
first arm. The control repeats Rust on both sides. Measure prepacked
traversal over 20,000 calls and the projected path including allocation
over 2,000 calls. Run allocation counting separately from timing.
Report the sample range to expose noise on the shared host.
