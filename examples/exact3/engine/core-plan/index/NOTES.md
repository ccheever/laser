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
address space and adoption of the group handle binding.
Do not infer allocator parity from the private K budget tests.

The index coverage.csv supersedes the three inherited root rows
under oracle/ledger.py. Retire the obsolete root fallback on handoff.
Keep the stock census discrepancy visible.

Geometry now consumes the shared key spans, debug view and callback
request/answer. Also join host/geometry.lsrk for the opaque follow flag
and rejected key. The debug loan exposes the structure and exact bits.
Rust Debug spelling is still required by EXPORTS.md. For the group owner join use
oracle/published.py. Append host/leases.lsrk to keep key handles and
checkpoint references in the owner. Bind op 48 and the leases and
bindings methods as shown in oracle/adapter/leases.rs. This supersedes
the previous request for a handle field in CpSpan. The lead can keep
the byte view for session access. A future owner clone must copy
both active and retained handles and pin the same foreign references.
The outer order slice is still newly allocated. Join host/ties.lsrk
for the host zero rule and host/debug.lsrk for fingerprint layout.
The two remaining scalar Debug conversions are str and f64.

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

Use oracle/published.py and oracle/budget.py for the group work
join. Op 52 takes the checked setting in word 1 and the operation
in word 2. Ops 4–6, 9, 26 and 42 use the current checked total in
word 7. See README.md for statuses 9 and 10. This resolves the
prefix(1) counter discrepancy and several copy-boundary panics.
For exact mid-undo behavior, publish a CpIndexWork loan at call
entry with current total, overflow-checks setting and a failed bit.
The undo stream must preserve row, push, pop and whole-tree steps
in their original order, with a point to stop on each charged read.
The current preimages and rollback_work sum restore the leading
inset too soon on a caught overflow. See oracle/rollback_limit.py.
