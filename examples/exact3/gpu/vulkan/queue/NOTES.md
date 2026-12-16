# Queue integration

The joined queue uses the published numeric lanes. A pending operation
borrows words 0–7 as a compact request and completion. They carry generation,
last ticket, opcode, echoed generation, echoed ticket, raw unsigned VkResult,
returned value and request target. Initialize with a nonzero generation,
the session's last ticket and zeros. Preserve all other words across calls.
Status 1 suspends, 0 completes, 2 refuses, 3 requests storage or ticket
space and 4 rejects an invalid echo or completed row. Transfer the updated
ticket to the next operation. A repeated or late completion spends nothing.
Keep a single deadline through every attempt and sleep.

| Opcode | Requested effect or provider |
|---|---|
| 2817 | End compile workers and observe warming loss in value |
| 2818 | Finish pending idle wait. Value 0 needs idle, 1 proves idle, 2 reports observed loss |
| 2819 | Wait for idle within the remaining bound |
| 2820 | Finish the indicated surface in key order |
| 2821 | Close the retiring generation for recovery |
| 2822 | Obtain a replacement context with restored shaders |
| 2823 | Rebuild the indicated surface for that candidate |
| 2824 | Drop the private failed candidate, retaining old descriptions |

The release decision covers all chains. The recover path delivers completed
transfers before finishing surfaces. A refusal can thus publish a completed
prefix and still forbid release. Only a successful replacement transfers
old replies and offscreen ownership. Use gv_queue_retry for destructor
and end-presentation retries. Retain on timeout. The host still executes
teardown and log collection.

## For the lead

No frozen schema change requested. Keep bundle/host.lsrk on the separate
manifest graph after vendor/manifest/order, as in oracle/extend.py. The
joined graph already supplies a subset of the same symbols. A successful
gv_queue_manifest publishes packed entries without the file header. Upper
word 1 publishes error text, 2 discards a short loan. Lower word is byte
count. Set pinned independently of the pin's length. The baked census is
constant K data. The checker compares it with the Rust fixture.

## Ordered delivery

The poll row stores generation, completed serial, loss token, flight,
fault and reply counts, queries, completed flight count, raw error, new
loss token, three inspection statuses and fault capacity in words 0–13.
Flight slots start at 14. Each holds serial, submission, encoder, passes,
held resources, transfer and timestamp span tokens, and uncertainty.
The fault table at 38 holds serial, submission, command and reason.
The reply loan after the fault capacity stores generation, submission,
body tag and two arguments. Zero transfer and timing tokens mean empty.
Tag 9 denotes a transfer span to expand in order, tag 4 a timing span.
Tag 1 carries command and reason. Tag 5 carries the generation.

Lend enough room for both spans per flight, every fault, an oldest
submission fault and loss. A short loan returns 3 before publication.
Poll appends to the outbox. Its consumer takes the prefix and resets
the reply count. Statuses 0, 1 and 2 mean pending, complete and held
in the inspection projection. Supply a nonzero reason token. Use lose
after settling for externally requested loss. The live driver binding
must distinguish held from a raw timeout. No uncertain flight may be
settled after loss. The host still owns the underlying reply bytes.

## Submit after validation and staging

Pass work and tail recording from gv_commands_classify. Preserve command
and batch storage across all requests. Provide per-image acquisition
from gv_present_acquire and keep gv_present_queued's ownership result
when executing presentation. Operations 2830 and 2838 settle before
and after waiting, returning the remaining depth, with nonzero raw
status on logical loss. 2831 waits on the indicated oldest serial.
2832 obtains the acquisition batch. Value bits 0 and 1 mean skipped
and pictures respectively, or the failing command on error. 2833 begins
an encoder, 2834 timestamps for the pass count, 2835 records, 2836 ends,
and 2837 submits the indicated serial. At 2835 return the failing command
in value. At 2837 value 1 means the queue call, 0 a prior failure.

Keep the private pass delta, transfers, timestamp loan, held presentation
views and encoder in 35–39 as their owners supply them. Word 40 names
the oldest serial. Observe counters 18–20, hazard commit, belt acceptance,
abort, present and uncertainty in 21–25. The result gives command and
reason in 26–27, then submission, unaccepted passes, transfers, timing,
held views, encoder and serial in 28–34. On queue loss keep this flight
and staged objects through teardown. Only accepted work publishes live
changes. Do not turn a post-submit present fault into refusal.
