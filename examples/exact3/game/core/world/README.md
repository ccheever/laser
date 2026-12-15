# World

This [group](../GROUPS.tsv) owns the 14 files in [coverage.csv](coverage.csv).
The lead already provides four World chance projections in base. Keep
the [production order](join) after the shared declarations. All public
names are mapped in the [core index](../README.md).

## Transform storage and staging

This specialization supports the empty bundle and the built-in Transform
column. Lend at least six u32 words to gc_world_new. Each further 34 words
provides capacity for a live slot, a pending row and four pose breaks.
The loan stays exclusive and stable for the world's lifetime. Use the
same loan for all operations. Call gc_world_release_breaks after consuming
the break list. No slot holds a host pointer or owns a destructor.

gc_world_staging reserves n handles and n breaks together. A nested
staging or a world mutation during the loan is refused. gc_staging_world
gives batch progress and the committed live count. gc_staging_entity
predicts the k-th handle. Its invalid index is u32 max. Supply the saved
column id and canonical bytes to gc_staging_stage. The result gives
status and byte offset. gc_staging_cancel releases unpublished rows and
gc_staging_commit publishes in ordinal order, including empty bundles.
Breaks carry the committed handles. Read a Transform only after checking
gc_world_has. Despawn operates on leaves. Tree will provide postorder
for a whole subtree. K scans free slots in index order and permanently
retires the terminal generation.

Run ./check.sh with the same environment as the [crate check](../README.md#reproduction).
Its 515 lines of oracle code include the Rust observers, K replay driver,
mutation runner and evidence writer. The two unchanged game/data files
under oracle/vendor are test dependencies from c1d03708. The retained
vectors and test dependencies are excluded from that count. No Rust
adapter claims these staging methods. See [the receipt](evidence.json).
