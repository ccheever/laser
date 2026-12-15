## For the lead

The two physical line counts are 632 and 676 as in BRIEF. The root
ledger includes the trailing empty split and reports 633 and 677.
Keep those counts when integrating into the root ledger.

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
edit edges) with the exact request and reply prefixes and the same map
log. Publish these staged buffers together only on true. Map ranges can
shrink when keys collide. The document still owns unreachable rows until
reset. cs_step_span(root, rows, cells) gives the Span row ID.
