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

For live submission please provide the immutable command cursor, retained
resource delta and readback payload owner listed in NEEDS.md. The queue
needs a finished frame loan until commit, with byte spans for ordered
readback and timing groups. A reply token alone cannot own that storage.
The queue copies the current base text snapshot locally. The older
vendor/manifest/vendor/base/001/text.lsrk differs from snapshot 007.
Please refresh that shared provider on the next lead update.

The validation_view directories now cover descriptor bindings, mips,
entry names and reflected bindings. For lib.rs supply the immutable
finished device frame, a registry builder tied to that frame and typed
backing for GvEntryView.interface, vertices and layouts with per-read
errors. Keep them alive through the final chunk. Supply the mapping
from a GvReadbackSlot ID to mapped bytes, result kind and timing group
and an operation to transfer that payload to the reply owner exactly
once. The new GvFlightLoan protects the slot range and pool identity.
Neither record owns mapped memory. The queue still needs the native
command, presentation, allocation and release executor to acknowledge
those transitions and preserve uncertain submissions through closure.

For generation.rs the old and new chain rows can now be kept apart.
We still need the replacement provider to bind each actual recovered
window, format, extent and swapchain to the private context and signal
release completion on the retiring one. The context idle and lost flags
cannot acknowledge worker join or keep a loader mapping alive after an
abandoned call. Supply those effect owners plus the callbacks carrying
the original deadline. Offscreen ownership transfers only on success.

For host.rs the typed shader record now locates a compact word span
and reflection directory. The queue keeps native module identities per
stage. Please provide a retained native module table keyed by generation,
interned key and stage ordinal with create and destroy acknowledgements.
Keep the context and its callback log alive while dropping those modules.
GvShaderEntry has no native module or callback lease. The current surface
and offscreen rows suffice for bounds, conflict and attachment decisions.

No frozen schema change requested. Keep bundle/host.lsrk on the separate
manifest graph after vendor/manifest/order, as in oracle/extend.py. The
joined graph already supplies a subset of the same symbols. A successful
gv_queue_manifest publishes packed entries without the file header. Upper
word 1 publishes error text, 2 discards a short loan. Lower word is byte
count. Set pinned independently of the pin's length. The baked census is
constant K data. The checker compares it with the Rust fixture.

Keep device/commit.lsrk on the separate record graph in oracle/owner.py.
The consumer imports the device handles and shared object records.
Before submission lend a matching queue generation, handle table, staged
objects, flights and retirement storage. The eight state words carry
flight and retired counts, first staged row, candidate object, pass and
hazard roots, consumed flag and staged count. Call gv_queue_reserve first.
If three flights are pending, update the count after settlement. Pass
the terminal submit result and the same loans to gv_queue_commit once.
Discard private storage on ordinary rollback. Retain the uncertainty
list until closure. The trial assumes validated table rows, separate
candidate roots and a stable generation. It does not parse commands.

The current root ./check.sh build stopped at the manifest check.

    workers/join.txt omits ['workers/owner/compiler.lsrk', 'workers/owner/compiler_owner.lsrk', 'workers/owner/handoff.lsrk', 'workers/owner/warm_queue.lsrk']

Please coordinate the manifest search with the workers owner. These
four graphs now live under workers/owner. The queue lists all sources
from its own root and owner directories in join.txt. The separate bundle
and device graphs require the manifest and handle providers.

### Production manifest diagnostics

The worker source list in oracle/combined.py should resolve compiler,
handoff, warm_queue and compiler_owner under workers/owner. The current
access/join.txt already lists all six owner files and access/owner/order.txt
does not exist. windows/live.lsrk imports surface_entry.lsrk for
GvSurfaceEntry and gv_surface_install. This combined graph stages
surface.lsrk instead. In scratch I applied those three path adjustments
during assembly and checked that every group root and owner file was
included exactly once. All 113 production sources from 15 manifests
with 32 shared modules built on native64 and wasm32. Both reported
Lean 5506/8605. The official build remains blocked at workers. No
lead, workers, access or windows sources were edited.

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

## Session and registration

gv_queue_open accepts capabilities, validation, timeline, paced, launch
error, native display timing, vendor, device, physical type and context
token. Words 10–25 are generation, capabilities, validation, timeline,
display timing, queries, backend, vendor, device, physical type, serial,
completed, last view, loss, compiles-source and context. gv_queue_info
selects a field with word 26 and writes 27. gv_queue_counters accepts
read 0, reset 1 or add 2, then column, delta, validation reads and 27
debug columns. Use it only for the debug counters. gv_queue_cache uses
the shared worker predicate and returns the loaded flag, refusal source
and cold-launch explanation class.

Stage bundle/projection.lsrk with the same manifest provider. Project a
verified packed record with gv_queue_project. Retain the bytes. The first
two words identify the interned 32-byte key and complete artifact, using
exact equality. Words 2–8 hold F16 use, group and location bounds, module
count, vertex count, local-size failure and publication. Each following
five words name a module by byte offset and word count, then its local
dimensions. Only use these rows after provenance verification.

gv_queue_register takes capabilities, group and attribute limits, live
and incoming counts and loss in words 8–13. Reserve 22 header words,
nine per live and incoming record, and one lease word per new module.
Use the verified, strictly ordered input. Copy the live rows before
the candidate rows. Request 2840 creates the module for artifact target
at entry 17's zero-based index. Return its lease in value. 2841 drops
the targeted private lease after failure. Keep all loans unchanged
through cleanup. On success words 14–15 count new rows and modules,
word 20 counts vertex entries, and published rows and leases transfer
to the generation together. On failure word 19 names loss, F16,
conflicting key, slot, local size (1–5) or 2^32 plus raw VkResult.
Repack the retained published rows when starting a fresh batch.

## Combined completion and retirement

Stage owner/drain.lsrk with shared.lsrk, shared/flight.lsrk and
shared/device_fault.lsrk as siblings. The K owner takes one writable
loan. The header contains generation, completed serial, legacy rendering,
flight, retirement and fault counts, inspections, raw error, retirements,
released views, replies and consumed flights. The initial three counts
select the input tables. Each flight has a serial, submission, inspection,
transfer span, timing span and encoder index. Retirement triples are serial,
view class and view ID. Class 2 retires an attachment in the legacy cache.
Fault triples are serial, submission and command index. Lend zero span
indices when a result is absent.

On completion read the view IDs immediately after the original input,
followed by reply rows of generation, submission, kind and payload. K
compacts all three retained tables behind the header and clears their
unused tail. Read those tables using the updated counts. A failed
inspection returns 1 and publishes earlier completions. A short output
returns 3 before modifying the loan. Supply the original backing objects
until each release or a generation close. The trace exercises one readback
and one timing per flight. A production consumer must still expand spans.

Counter word 31 is optional. Zero or absent enables wrapping updates,
one enables checked updates, and two disables debug counters. Code 5
indicates the Rust panic boundary. A checked subtraction can fail after
an increment has already taken effect.

## Loss journal

Stage bundle/journal.lsrk with shared.lsrk, shared/device_fault.lsrk and
the byte functions from vendor/manifest/bytes.lsrk as in oracle/extend.py.
Pass generation, oldest-present flag, oldest submission, loss byte count,
then submission, command and reason length per fault. Use 2^32 for
an absent command. Text contains the loss then the queued reasons in
order, all already valid Rust strings. K publishes optional oldest fault,
queued faults, then loss. Before reading the final loss, deliver any
pacing replies from the clock owner. Decode a reply as little-endian
generation (4), submission (8), kind (1), command or generation (8),
byte count (4) and reason. The return value is a published byte count,
2^32 for invalid metadata or 2^33 for a short destination. Discard
unpublished bytes. Retain the loss input with the generation.

## Host-owned data in K

Use bundle/targets.lsrk with the surface and offscreen shared modules.
The target call accepts limit, native view count, first lost operation
(u64::MAX when live), native IDs and view, width and height triples.
Supply the retained loss text separately. Successful operations emit a
zero byte and the attached view. Errors emit a one and length-prefixed
UTF-8. After the operations, read the map count and sorted triples. Each
field other than the tag and text occupies four little-endian bytes.
The result can be carried forward by feeding the sorted triples before
new updates when reconstructing a snapshot. Ignore replayed attachments.

For log delivery the first word is the surviving native context count
after destruction. Further words are message lengths in a separate
frozen byte loan. The published bytes hold a zero and length-prefixed
messages, or one followed by abandonment text. Clear the native log
only on successful handoff while the caller still has exclusive access.

Use bundle/catalog.lsrk with shared.lsrk and the device handle and
shader_key siblings. Supply the exact packed records from provenance
verification in append order and one byte length per record. The first
32 bytes hold the seal. The next 32 hold the complete key. For each
record K returns a pair of u32 identities, then the distinct pairs in
key order. Tokens identify the first matching key or packed record
by byte offset plus one. Feed these pairs into the projection before
registration. Keep the immutable byte loan stable for the generation.
Exact duplicates share both tokens. A changed artifact with the same
key retains a distinct token so registration can report a conflict.
Use the strictly sorted manifest admission path for registration.

The three byte outputs use the same short-loan and malformed metadata
results as the loss journal. Their adapters pass the input and output
slices directly. The providers of retained native objects, dynamic
validation callbacks and immutable frame reads are still required.

## Queue imports after the registry update

The join includes the flight, frame, drain and replacement graphs.
The device handle and manifest graphs need separate provider imports. oracle/owner.py stages frame.lsrk with
its typed providers. Hold the backing slices immutable for the whole
descriptor call. An invalid generation, index or span returns 4 and a
failed read propagates its own code. Dispatch completions spend a ticket
once. Publish the accepted pass, object and hazard changes into scratch
tables and swap roots only on success. Keep the previous table for
retirement. A failed submit returns 1 for uncertainty, 2 for rollback.
Use the caller's retained loan until teardown for uncertainty. A callback
post request is an effect for the host to execute. These typed operations
have composition tests only. The driver path remains open.

In turn.lsrk the first seven words are generation, completed serial,
flight count, inspection count, raw error, retired count and reply count.
Each flight has serial, submission, buffer, pool, dedicated flag, accepted
flag, number of readbacks, inspection result, echoed serial, encoder
index, pool, dedicated flag and retired bit. Follow with flattened u64
readback IDs and space for submission/ID pairs. The encoder index is
local to this queue snapshot. Only the acknowledged front prefix can
publish. Rebuild a fresh snapshot for the remaining suffix. A capacity or
identity failure leaves the caller's buffer unchanged.

## Replacement tables

Use owner/renew.lsrk after collecting closure, opening and rebuild
results. The ten-word header holds generation, loss, close, open, native
and offscreen counts, refusal class, rebuild count, candidate native loss
and attached count. Each native entry carries view, result, old chain,
proposed chain and output chain. Append the offscreen view IDs and one
output slot per native view. K emits the attempted views in order,
including a failing view. A failed attempt leaves every old chain in
the result. A malformed loan leaves every output unchanged. The typed
end helper publishes remaining faults once even after a timeout and
reports the completed prefix separately from permission to release.

## Host registry

Stage bundle/registry.lsrk with shared/shader.lsrk and the manifest
providers as in oracle/extend.py. The caller supplies the admitted
records in append order, live entries first. Use the earlier catalog and
registration checks to eliminate duplicates and conflicts. Each key must
be unique for the generation. Supply generation, live count and total
count, followed by a pair of words per record for its interned key and
byte count. Native result and handle pairs follow in module order through
the first failure. Keep the same immutable packed loan through publication.

The receipt starts with two little-endian u32 values for raw failure and
visible count. Each visible shader has generation and key token, 32 key
bytes, u64 capabilities, stage mask, word count and module count. Each
module has a u64 handle, u32 length and all u32 words. Counts and masks
are u32. A nonzero failure returns the live prefix. No staged module
becomes visible. Registration handles native cleanup in its existing
order. As with other byte outputs, discard the entire buffer on a short
loan or malformed input.
