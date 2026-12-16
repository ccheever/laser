## For the lead

The ledger imports the canonical shared owners directly. Please include
shared/{frames,files,digests,readings,captures,summaries,nodes,visitors,
clusters,witnesses,session,declarations,html,messages}.lsrk in oracle/check.py
SOURCES next to shared/keys.lsrk. Collecting canonical paths from the
import graph in integrated_code would also work. aggregate.py already
collects them. The group cannot name ../shared in join.txt under the
aggregate path check. Joining a copy from a vendor directory exports
arena parameters and breaks Wasm. Both local drivers in oracle/inputs.py
and oracle/connected.py load the missing canonical paths for their own
builds. The isolated join also loads captures/paths.lsrk before
captures/captures.lsrk. The connected build needs shared/messages.lsrk
for lc_message_box. There are no private copies of these definitions.

In shared/captures.lsrk change the mode 1 count check from 64 to 32
and change the 63 and 64 byte test boundaries to 31 and 32. The pinned
captures.rs uses the first 16 SHA-256 bytes as lowercase hex. The K
producer lc_captures_is_digest also requires 32 bytes. Recovery uses
lc_capture_put for the ordered development arena and borrows a checked
LcCapture span for each held-out digest. No padding or widening.

Browser::start_for combines spawn and ready, capture_candidates combines
write and read, and Drop closes then waits without reporting wait errors.
The K session cannot discover which half of such an operation failed.
Expose separate completion statuses from the capture transport for
operations 0 through 4, including wait. The reduction caller can then
preserve the failing phase and stop advancing on the first failure.
An already-started borrowed Browser also needs a persistent session
handle for the live test, which continues using that child after reduction.

A typed reading gives us the result of a solve. It does not expose a
callable solver over a K tree. Ledger replay, reduction and representative
verification need that call with a retained job and frame owner, plus
release on refusal, cancellation and completion. Seed shifts belong at
the engine's frame publication point. Applying them to a returned
Reading here would shift the same coordinates twice. See ../NEEDS.md.
