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

### Slot and observer consumer

order_route.lsrk consumes the live RcSlotTable and RcRegistrationState
from renderer/sync.rs. It checks the committed index and renderer before
dispatch and reads selector 4 through rc_registration_has. The sibling
sync group owns Y-coordinate comparison. Add shared/slots.lsrk after
shared/registered.lsrk in the isolated records dependency list.

notices.lsrk embeds RcOwnerChange in a group-local RcPoseNotice.
Please publish this companion for sync with pose and subscribed index
as u32, kind, view presence and part presence as u8. Kinds are Sync 0,
Break 1, Order 2 and Bound 3. Bound notifications from spatial can lack
a part. The owner index is local to the parallel page of actual Owner
loans. To remove that page, lend the renderer's live owner resolver,
spatial observer and the registered rule for the current Pose. The
committed slot alone cannot call an open producer callback.

### Joined control list

Several formerly direct ABI calls are now internal K calls. Please
update oracle/adapter/required.tsv and the payload replacements in
oracle/adapter/bypass.py to target the following public callers. The
per-entry passing witnesses are in records/evidence.json.

| Former ABI controls | Current callers |
|---|---|
| rc_payload_vacant, rc_payload_issue | rc_lease_issue |
| rc_payload_named | rc_lease_named |
| rc_next_generation, rc_payload_retire | rc_lease_give |
| rc_clip_alloc, rc_records_alloc_clip | rc_clip_issue |
| rc_clip_change, rc_clip_split | rc_clip_edit, rc_clip_plan |
| rc_count_next, rc_count_vertices, rc_count_step, rc_count_push | rc_count_page |
| rc_count_select, rc_count_layout, rc_count_policy | rc_count_choose, rc_count_admit |

The scoped checker verifies that no adapter call reaches the internal
entries and that the production K still invokes each one. It checks
both bypasses and changed successful replies on every direct entry.
