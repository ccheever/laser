# Tree handoff

## For the lead

No shared declaration change requested. The brief counts 2,796 source
lines by wc -l. The shared table counts 2,806, one more per file.
The group ledger follows the brief. R6 in the audit instructions asks
for each path once across the port. Please remove the ten tree placeholder
rows from the root coverage.csv and adjust the 93-path assertion in
oracle/join.py to use GROUPS.tsv plus the per-group ledgers. The group
cannot edit the shared ledger or launcher. Join lex before tree, then follow
sources.txt. The production join needs no Rust files.

## Building and editing a document

Start with `var t=cs_tree_new()`. Save the entire CsTree for rollback,
including t.ranges alongside t.doc. Lend disjoint arrays as follows.

| Slice | Element | Live prefix |
| --- | --- | --- |
| rows | u32 | 4 * doc.rows |
| cells | u64 | doc.cells |
| ranges | u32 | 2 * t.ranges |
| kinds | u8 | t.ranges |
| edges | u32 | doc.edges |
| text | u8 | doc.bytes |

Use cs_tree_text for one validated string and cs_tree_list for a contiguous
list of IDs. The returned IDs share a range table (start, exclusive end).
Kinds are 0 for text and 1 for list. Construct children before parents.
cs_tree_put checks the field count, row types, list elements and scalar
domains before advancing. CS_NONE indicates refusal. A bare list receives
its element type check when attached to a parent. Do not publish unattached
list handles as checked rows. cs_tree_read returns type 0 for an absent row.
Pass only live prefixes to readers. cs_tree_publish takes a File ID (20).
Cancel by restoring the saved cursor. After a trap drop the attempt.

The schema uses shared type and variant order. Tuple and primitive wrapper
rows 172 through 201 are indexed in schema.lsrk. Type and variant indexes
are triples (little-endian u16 offset, u8 count). Field pairs encode kind
and flags. Kinds 0, 1, 3, 4, 5, 6, 7 are word, u16, u8, bool, nonzero
word, f64 bits and text. Kind 2 is a Span row. Values above 220 encode
220 plus the number of unit variants. Other kinds identify rows. Flag 1
allows absence and flag 2 selects a list. For a bulk loan cs_tree_load
takes triples (0/1/row type, variant, item count) and commits all five
lengths together. It leaves the root choice to the caller.

Before combining documents, pass both ordered source-ID loans to
cs_name_spans_extend. A result below 2^32 is the conflicting source.
On success, stage incoming rows with cs_tree_rebase_payload and each
list with cs_tree_rebase_edges using the owning field, original destination
row count and original range count. Rebuild ranges in order. Merge sorted
maps with cs_tree_merge_map, sequences with cs_tree_concat and vNext
columns with cs_v_next_syntax_extend. Commit the new root last.
