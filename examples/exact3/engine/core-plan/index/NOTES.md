## For the lead

Keep the frozen schema. In oracle/trace.py, replace the local
cp_index_base region of storage.lsrk with the following sequence,
exactly as index/oracle/sources.py does.

1. Join shared/index_types.lsrk and shared/index_views.lsrk in order,
   stripping imports. Include each declaration just once in combined.py.
2. Set CP_INDEX_NARROW to false in native builds, true on wasm32.
3. Join index/loans.lsrk without imports. It supplies cp_index_base,
   the key spans, work loan, fingerprint views and resolver tickets.
4. Apply the adapter changes in index/oracle/adapter/overlay.py.
   Keep the old observer and anchor seeds on the lead join while it
   exists. The group tests both joins. Use the replacement mutations
   in index/oracle/sweep.py when switching the root to the group join.

The native generated bridge rejects loans beyond i32::MAX. Supporting
all native inputs also requires segmented key transfer, a larger tree
address space and a contract for retaining the original Rc handles.
Do not infer allocator parity from the private K budget tests.

The index coverage.csv supersedes the three inherited root rows
under oracle/ledger.py. Retire the obsolete root fallback on handoff.
Keep the stock census discrepancy visible.

Geometry now consumes the shared key spans, debug view and callback
request/answer. Also join host/geometry.lsrk for the opaque follow flag
and rejected key. The debug loan exposes the structure and exact bits.
Rust Debug spelling is still required by EXPORTS.md. To preserve Rc
identity, add a u64 caller handle per input key and a parallel handle
loan in ordered output. Preserve the surviving handles on same-order
replacement and carry them through checkpoints, clone and rollback.
Release a handle only after no retained generation references it.
The existing CpSpan has no field for the identity.

The parent ledger now passes at integration 9103dc16d5.

Use host/sum_tree.lsrk for the grouped cp_index_allocate slot, following
oracle/published.py. The helper now consumes first, end, base and
entries directly. Native parity above 2^30 leaves requires a storage
protocol with a segment id and an offset for the root, level spans,
links, saved paths and previews. CpIndexReserve currently returns u32
first, base and end and refuses a wider tree. Please publish a wide
or segmented reservation and matching node and journal references
before attempting that range. No new fields are needed for the tested
portable domain.
