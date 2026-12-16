## For the lead

In oracle/combined.py, please preserve each used sibling import from
shared/hazards.lsrk, shared/staging_belt.lsrk and shared/query_pool.lsrk
before stripping group imports. Stage them alongside shared.lsrk in the
same way as native_result.lsrk. In particular we need GvHazardEntry,
gv_hazards_store, gv_hazards_changed, GvStagingChunk, gv_staging_belt_return,
GvQueryPoolLease, gv_query_pool_store, gv_query_pool_needed and
gv_query_pool_take. Please make the same change for the encoder, objects,
context and flight imports listed in oracle/leases.lsrk when the queue
adopts those owners. No change to a record layout is requested.

The current join assembles only the frozen schema and selected native,
context and provider imports. This group therefore keeps the persistent
tables in private word loans and imports the original GvScope, GvBarrier,
GvChunk, GvQueryPool, GvRequest and GvCompletion. The four sibling tests in
oracle/leases.lsrk exercise the published modules separately with the
production calls. The joint build succeeds with the current imports.

Queue integration still needs the accepted snapshot swap, read descriptor
and result allocation, and transfer of chunk and query owners through the
live flight. See the table in README.md and the adapter installation in
oracle/adapter/install.py. The lead can keep the original four-call
oracle/stage.py path for the linked archive and targeted fault checks.
The extended comparison is staged separately.
