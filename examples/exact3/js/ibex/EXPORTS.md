# Ibex shared K interface

Vendor [shared/local_calls.lsrk](shared/local_calls.lsrk) unchanged.
It is self-contained. The record names, layouts, operation signatures
and phase and result codes below are fixed. Import the records directly
from this module. The [Apple client](oracle/apple_client.lsrk) imports
AppleWorker, ApplePausedJob and AppleNestedCompletion separately from
their owners. No Apple declarations are needed in Ibex.

| Rust concept | Public K record and fields in declaration order |
|---|---|
| IbexAppCarrier | `IbexAppCarrier` with u64 worker, handle, serial |
| LocalCall | `LocalCall` with u64 worker, carrier, call, ticket, capability and u32 phase, live, sent |
| LocalRequest | `LocalRequest` with u64 call, id, package, operation, args |
| One invocation of LocalCall::complete | `IbxLocalResume` with u64 call, id, u32 kind and u64 payload |

## Ownership and sequence

1. Create one `ibx_shared_carrier(worker, handle)` for a worker generation.
   Bind a nonzero worker identity to one live carrier loan. Keep that
   owner while callbacks can arrive. Never recycle a worker identity
   or reset its serial in that interval. Each start issues a distinct
   nonzero call handle, failing before wrap. Start with zeroed job
   storage. `ibx_shared_start` takes the engine ticket and a nonzero
   loan of its original capability. Root the original VM LocalCall
   under the returned job.call. The plan, bytecode, source and invocation
   belong to that VM. Its private exports and promise survive suspension.
2. In phase 1 take a terminal reply first. Otherwise drain requests in
   order with `ibx_shared_request` on one private initialized row slice
   per job. Supply the original inner ID, nonzero loans for package and
   operation UTF-8 strings and the plan-encoded argument list. Empty
   objects also have handles. The owner pins the objects. On insufficient
   capacity grow the backing, preserving the live prefix, and retry.
   A duplicate live ID is refused. `ibx_shared_find` returns a zero-based
   index or the supplied length on a miss. Both outer and inner IDs may
   be zero. Handles are opaque identities, never raw K addresses.
3. `ibx_shared_dispatch` transfers the next typed request once. Its
   recipient owns the three data loans. The sent prefix now keeps just
   the call and ID. Capture the worker, outer ticket, call and inner ID
   for the callback. `ibx_shared_park` requires at least one outstanding
   request and all sends complete. Put (ticket, capability, call) in
   ApplePausedJob. Phase 2 forbids completion and release.
4. Compare the captured call handle with the row returned by
   `apple_shared_job_find` on the worker. Leave a replacement job
   untouched. Take the matching job with `apple_shared_job_take` before
   resumption. Pass the
   returned triple to `ibx_shared_detach` with the original owner. Phase 3
   permits `ibx_shared_resume` once, using the callback's worker, ticket,
   call and inner ID. Carry the captured call alongside AppleNestedCompletion
   if a ticket can be replaced. A stale callback must never borrow the
   replacement's call identity. The owner must provide the authoritative
   detached row. K value copies cannot prove external removal.
5. On success resolve only run.call and invoke its complete method with
   run.id and run.payload. Kind 2 borrows successful plan value bytes.
   Kind 3 borrows a UTF-8 error. The nonzero payload identifies even an
   empty result. The matching row is consumed before reentry and phase
   returns to 1. Other outstanding IDs remain sent. Repeat from step 2.
   A false result leaves the command and state unchanged. Kind 0 means
   cancellation and never runs a VM. Follow Apple's retirement policy
   for a missing result or invalid inner ID on the correct detached job.
6. Call `ibx_shared_release` on a terminal result, failed dispatch or
   detached cancellation. Retain any unsent loan handles for cleanup
   first. It clears the active rows and returns the original call handle
   once for dropping its native root. Zero means no release. Phase 0
   means free. Parked jobs, including displaced jobs, must be detached
   before release. Drop untransferred objects and release the capability
   according to its owner. A root never moves to the UI thread.

K owns the queue, loan identities, delivery order and resume decision.
The [native client](oracle/adapter/local_calls.rs) keeps the original
boxed calls and resolves the commands. JavaScript execution, tracing,
shape conversion, the worker transport and engine authority remain
external to this K module. This interface does not promote Apple's
waiting rows or replace the VM.
