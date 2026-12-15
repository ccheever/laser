## For the lead

This group owns both coverage rows. Physical line counts are 632 and
676. The root check normalizes the counts in its scratch aggregate.

No shared record changes requested. Cursor state is private scratch.
The traversal treats tuple and map entry handles as row IDs with cells in
field order. Lists and maps use range IDs into ordered edges.

## Walk callers

Call cs_scoped_child_lists(root, mutable, rows, cells, ranges),
cs_children(root, rows, cells, ranges), cs_node_exprs(root) or
cs_scoped_operands(root). Consume with cs_walk_next(edit cur, reverse,
rows, cells, ranges, edges). Reverse applies to child lists. A present
item has value (row or list ID), slot (edge index if edge else cell
index), single and binds. A padded list has value and slot CS_NONE.
Use cs_binds_at(names, single, index, at, ranges, edges) until CS_NONE.
Pass either names or single, never both: Rust's Binds holds one names
slice (a singleton is a one-name slice), and K does not define the
mixed case.
For DFS, cs_node_walk(list, ranges, edges, edit stack) or
cs_expr_walk(row, edit stack) starts a CsWalk. cs_walk_advance(edit walk,
rows, cells, ranges, edges, edit stack) returns CsResult. End is CS_OK
with CS_NONE. Lend one u32 per pending row. Restart on CS_STACK_FULL.

## Locations

cs_visit_spans(root, rows, cells, ranges, edges, edit stack, edit requests,
edit maps) consumes a checked tree with one distinct row per occurrence.
Size stack by pending rows, requests by visits, maps by one plus the
number of range maps, including empty ones. CS_NONE discards all scratch.
Read cs_span_request(id, rows, cells) for each request in the returned
prefix. A pair ID represents a reserved empty source. Return five words
per visitor reply (line, col, end_col, source_id, expression). Call
cs_spans_commit(rows, requests, replies, maps, edit cells, edit ranges,
edit edges, edit scratch) with the exact request and reply prefixes and
the same map log. scratch lends one u32 per entry of the longest logged
map; a shorter one returns false before anything is written. Each
logged map is rebuilt as Rust's BTreeMap collect does it: a stable merge
sort by key (O(n log n)), then the last of each run of equal keys.
Publish these staged buffers together only on true. Map ranges can
shrink when keys collide. The document still owns unreachable rows until
reset. cs_step_span(root, rows, cells) gives the Span row ID.

## Batch and callback use

cs_walk_collect selects immutable lists (0), mutable lists (1), children
(2), view expressions (3), operands (4), node preorder (5) or expression
preorder (6). Modes 0 through 4 write six words per answer in the order
value, single, names, index, slot, edge flag. The other modes write one
ID per answer. The return is a word count or CS_NONE. A stack the size
of the occurrence tree suffices. Keep all referenced slices live and
unchanged while an iterator exists. Only edit a yielded slot through
the unpublished document generation, without changing its layout.

For custom VisitSpans implementations, cs_walk_dispatch(count, at) gives
a caller index or CS_NONE. For a custom map lend order and scratch, one
u32 per original pair each. Start a zeroed CsWalkMap with reply zero.
cs_walk_map_step(edit cursor, edit order, edit scratch, reply) returns
two pair indices a and b in status and value; reply with cmp(key a,
key b) as -1, 0 or 1. K runs a resumable bottom-up merge sort (at most
n log2 n comparisons) and then one comparison per neighbour to keep the
last of equal keys. When status is CS_NONE, value holds the surviving
prefix length of order; publish only that prefix. A scratch shorter than
order is refused with status and value both CS_NONE. A finished cursor
keeps returning its count.

## Constructed fixed iterators

For a public two-slot iterator, cs_walk_fixed_pop takes a cursor and
direction. A consumed or inverted window yields CS_OK with CS_NONE
before any slot check. An out-of-range slot gives CS_OVERFLOW and
its index. A forward refusal leaves front untouched. A reverse
refusal consumes the decrement of back. Use cs_walk_pop directly for
multi-arm windows, whose length can exceed two.
