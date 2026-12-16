## For the lead

The root join.manifest() fails before building with
`AssertionError: game/render-core/src/faults.rs`. inventory.csv counts
238 lines there and values/coverage.csv counts 237. Please switch
inventory.csv and the 41,416 total in manifest() to physical line counts
as in BRIEF.md, or allow both conventions. The records ledger follows
the brief (3,527). The scoped driver checks records ownership and line
counts and uses GROUPS.tsv order with join.join and overlay.prepare.

The production and isolated joins omit shared/contracts/declarations.lsrk
and instance_rows.lsrk. Please include their provider closures in both
before passing RcPipelineBook and RcInstanceLook through to consumers.

RcOwnerChange currently has owner, part, scope and removed. Please add
a companion shared pose-use request with fields change: RcOwnerChange,
pose: u32, kind: u32 and index: u32, with kind 0 Sync, 1 Break, 2 Order,
3 Bound. Please supply the live scope and owner token resolver to both
records and sync. RcRecords needs a producer-issued epoch and scope token
at Store::set time. The current Store::set signature supplies neither.
A call-local fabricated producer would fail the identity contract. K now
publishes ordered action bits and the adapter transports the typed owner.

The stock release Store assertions at tests/unit/reaches.rs lines 225
and 233 fail on this pin. Both compare 1,168 with 1,152. The registration
test also needs the workspace's Bun 1.4.5, absent on this machine.
The previous adapter passed the field-sum check, but the 64-bit check
at line 233 reported 1,008 bytes against 1,152. The new adapter fails
both after replacing the map and lease storage. Please decide the release
layout contract with the storage and upstream test owners. This group
keeps the original assertions and withholds rung 3.

### Records consumer of the published contracts

leases.lsrk imports RcPayloadLease and the shared issue, retire and
vacant operations. The host uses rc_payload_extent for the backing
loan. It passes the caller's real producer and renderer through
RcRecords for producer-wide payloads. Its scope field is unused here.
Please add shared/payload.lsrk to the records branch of group.source.
oracle/linked.py supplies it for this group's isolated check. The
combined production source list already supplies it.

A per-scope Store::set still has no issued registration, scope table,
or epoch. Please provide the renderer-owned mapping from Option<ViewId>
to RcRecords.scope, including ViewId(0), and the stable GcPayloadPool,
cells and bytes owner for shared/contracts/instance_rows.lsrk. The
published operations need Arena loans. The production join has no
issuer for a retained GcInstanceKey and the ABI cannot carry the arenas
across calls. The local ordered directory consumes the actual canonical
owner bytes in chunks while this boundary remains open.

### Clip consumer

clip_store.lsrk uses RcRecords for producer-wide clip loans and
RcClipId for publication. The scope field does not select the table.
Please expose an Emit command sink that accepts the fixed or dynamic
draw, a scissor reset, and the ordered wake scopes. RcRecords contains
no emitter or wake queue. The renderer still holds both typed loans.

### Counted consumer

admission.lsrk imports RcRegistrationState and reads RcPipeline.
The isolated link adds shared/registered.lsrk with the same Arena
visibility as the production join. Please include that file in the
lead's group.source branch for records. oracle/units/admission.lsrk
imports RcPipelineBook, rc_pipeline_book and rc_pipeline_register
from the published declarations. It registers a real row and uses
that live prefix and descriptor in the consumer.

The combined join does not include shared/contracts/declarations.lsrk.
The producer has no API that lends its RcPipelineBook, matching
Slice[RcPipeline] and sample name table for Pass::draw. Please publish
that loan and the target filter and ordinary-pass continuation with
the checked batch, spans, clip ranges and scope. Today the adapter
projects a selected descriptor and UTF-8 samples from the registered
Rust pipelines. RcCheckedBatch is already nested in every K request.
