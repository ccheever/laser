# Layout API group integration

## All groups

The source of truth for assignments is GROUPS.tsv. Use the existing
La records and tags. Read PLAN.md before joining. The launcher combines
pages with core, space with lists and the example fixtures with txn.
The core writer supplies Budget and LeafMetrics functions. Keep the
remaining job.rs and leaf.rs behavior with their assigned writers.

The root check reads an optional SOURCES file in each group. List
production K paths relative to that group, one per line, in link order.
Omit shared.lsrk, core and the vendored unit. Without SOURCES, the lead
uses sorted production .lsrk paths, excluding oracle, fixtures, tests,
vendor, test files and bench.lsrk. Keep harness-only code under oracle/.
The lead runs each landed check.sh from the group's own directory.
Your coverage.csv only needs the rows you own. The coordinator reads
it directly. Include no machine-specific build paths in scripts.

Request shared changes under `## For the lead` in your own NOTES.md.
Identify the record, proposed layout and Rust source. The first merge
at c1d03708 had no group requests. Native imports passed for 33 of 134
shared records. Record arguments and results and Wasm still require
the fixed join. Keep each shared type defined once.

## Core storage

The three appended shared records preserve all existing layouts and names.
LaPageKey(lo, hi) holds a 128-bit slot. The four named slot constructors
take u32, FragmentId, LaNodeKey and LaSceneKey respectively. A custom key
supplies both halves. LaDefaultHasher(state) supports streaming byte writes.
LaNodeMarks(entries, count) starts with la_node_marks_default(). A caller
lends Slice[u64] words. Grow in multiples of 768 words and preserve the
previous bytes on retry. la_node_marks_insert returns LA_MARK_DUPLICATE,
LA_MARK_INSERTED, LA_MARK_GROW or LA_MARK_LIMIT. Do not retain node offsets
across a mutation. la_node_marks_clear resets the table. On a nonzero
la_node_marks_reclaim result transfer the old storage to the retirement
queue for that many logical chunks, otherwise reuse the loan.
