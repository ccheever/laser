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

The parent ledger stops at
`AssertionError: (PosixPath('clocks/coverage.csv'), PosixPath('clocks/session/live_store.lsrk'))`.
The actual file is session/live_store.lsrk. The ledger prefixes paths
outside clocks/ and shared/ with clocks/. Coordinate that claim with
clocks. The index runner records this separate result.
