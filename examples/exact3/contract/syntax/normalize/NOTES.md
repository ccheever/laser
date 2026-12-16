## For the lead

No schema changes requested. Supply a merged File after scope resolution.
The raw parser entry must skip normalization. A successful declaration loop
in the normalized entry calls cs_normalize_merged once, retaining only the
diagnostic on a syntax error.

The implementation order is in sources.txt. Use the existing tree
and walk sources. Only the merged File is needed from scope. This
group makes no call back into the parser. Once inline lands, compare
its route handling against cs_norm_splits in splits.lsrk and consolidate
the shared normalize_stack_splits implementation. The fast path must
also run that step. Keep the two reserved byte strings in root.lsrk.

For cs_normalize_merged, supply the root row and live row words, cell
words, range words, edge IDs and bytes. Use disjoint scratch and
destination loans. Status 0 commits a File, 1 commits a File and
SyntaxError, 2 asks for more space, 3 rejects the root. The eight
length words are row count, cell count, range count, edge count, byte
count, File ID, SyntaxError ID or CS_NONE, and scratch high water in
u64 words. Read them only for 0 and 1. Do not retain source-generation
IDs or ranges for the result. See entry.lsrk for the exact call order.
