## For the lead

The access adapter now imports GvFlightLoan, GvReadbackSlot, gv_loan_slot
and gv_loan_retire directly from shared/flight_loans.lsrk. The queue
must bind the serial, the held command buffer, the actual command pool,
the dedicated bit and submission acceptance together. In the scratch
overlay the PoolCache implementations expose the shared handle or the
pool retained in the dedicated owner. Their native storage layout and
destructors are unchanged. Please provide those same identity fields
from the commands owner in the shared queue adapter.

A flight has its own encoder table containing its one held encoder.
Its index stays zero even as earlier flights leave the queue. The transfer
owner accepts a subrange in a larger table or an entire flight-local
table. Keep the table through the copy of the last reply. A failed
queue submit with possible device loss binds an unaccepted loan.
Completion refuses it and leaves the native owners for teardown.

The access production manifests follow PLAN.md again. Read join.txt
then owner/order.txt relative to their containing directories. At
2eb275736a the parent build expects the four private workers files in
workers/ although they are under workers/owner/. After resolving those
paths it encounters windows/live.lsrk importing surface_entry.lsrk
where shared/surface.lsrk provides those declarations. No other group
source has been edited.

The scratch dev dependency and Darwin qualification changes from
ca34925041 are present. The portable differential runs on both paths
and the Darwin route reports unavailable integration. Supported hosts
still require the linked symbols and six original tests. No native
macOS run was available here.
