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
| Iterator::next, DoubleEndedIterator::next_back on all four | cs_walk_next with the direction flag. Only the cursor consumes a slot. |
| Node::child_lists, scoped_child_lists, child_lists_mut, scoped_child_lists_mut | cs_scoped_child_lists with the mutable flag. The editor owns returned range slots. |
| Node::children, exprs | cs_children and cs_node_exprs create forward cursors. |
| Expr::operands, scoped_operands, operands_mut, scoped_operands_mut, next_operand, OperandsMut | cs_scoped_operands and cs_walk_next. The editor can replace a returned cell or edge slot. |
| Node::walk, Walk, Walk::next, Expr::walk | cs_node_walk and cs_expr_walk start explicit preorder stacks. cs_walk_advance owns push and pop. |
| VisitSpans::visit_spans, all leaf, record, variant, vector, option, box, tuple and map implementations | cs_visit_spans produces ordered location requests. cs_spans_commit rebuilds keys in the staged document after visitor replies. |
| Step::span | cs_step_span borrows the final span ID of the step. |

## Baseline protocol

Measure repeated preorder over the view in the inline walk test. Alternate
optimized Rust and native K on prebuilt trees, compare ordered checksums
and record raw paired times and storage costs. This excludes conversion
and carries no shipping claim.

## Running

Source the lane environment and point RUST_TREE at the pinned reference.
Run `./check.sh` here for evidence, `./check.sh build` for K alone or
`./check.sh bench` for the baseline.
