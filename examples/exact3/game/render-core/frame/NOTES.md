## For the lead

The frame overlay now integrates the published shared/contracts modules
directly. Keep them as sibling modules with types.lsrk. Add the consumer
entry points in frame/contracts to the common graph once the shared
driver can stage those imports. The lead inventory still uses 5,670
lines here where the assigned physical count is 5,652. Align the manifest
with physical line counts across all groups, including faults.rs.

### frame.rs

The scratch lifecycle adapter lends real seats to rc_seat_take, feeds the
sync owner's rc_seat_finish result to rc_seat_publish even on unwind and
uses rc_seat_visible before consuming view resources. A seat holds its
generation and slot in one ticket. rc_seat_forget retires the slot. The
session keeps RcPassHooks for rc_post_install, rc_post_actions and
rc_layer_install. The writer holds a single RcWriter. Buffer uploads,
texture copies and shader bytes take their prefixes from rc_writer_buffer
and rc_writer_append. The host still converts typed commands and lends
Vec backing. Please give sync ownership of the session's frame_slots and
frame_hooks fields once its adapter adopts these same steps. Do not
reserve a seat twice.

The shared epoch authorizes the device, but it does not allocate or
encode exact_gpu_device::Command. Please publish a generation-checked
command output table for typed attachments, pipelines and resource
retirement. RcReachTable is an index reach cache. It lacks Geometry's
per-view membership set, clear and insert operations and a way to report
probes. RcProducerCalls currently covers pending and until. Frame still
needs the draw, prepare and view_moving requests, live batch spans and
the typed callback results. The existing overlay already routes uniform
time through RcUniformState and rc_displayed_tick.

### frame/report.rs

Import RcLookReport, RcPassHooks and RcSeatSlot. The report opens
against the serial and generation held by the live seat. K publishes
the header and picks the count operation. Registration selector 3,
rc_deadline_first and rc_deadline_resume are already connected in
the production join. The overlay still needs producer report and
draw request and response types, including a borrowed Pass, culling
matrix, blend order and fault status. RcLookReport provides integer
indices for outputs without an append API for Seen, particles,
rejections, capacities or effects. Please publish the typed output
tables and their allocation and rollback protocol. The slot table
does not enumerate the actual seat resources for target retirement.

### frame/plan.rs

Import RcPlan, RcCheckedBatch and RcPipeline. Use rc_plan_new,
rc_plan_push and rc_plan_draws on the active batch subrange. The
committed registration header supplies the producer index. K also
selects variant, lazy and sampled work and orders the sampled ids
for frame.rs. The producer owns registration. RcPipelineBook has
no operation to look up the committed pipeline by renderer, slot and
id along with its immutable names, sample kinds and step pipelines.
Please expose that loan and the actual post-culling batch, span and
clip arrays. At present Rust collects and may rewrite those arrays
during callbacks. K consumes the current lengths and batch descriptors
at the draw query. Span and clip offsets start at zero per vector.

### report.rs

Import RcPayloadId and RcMirror. The three report visitors now use
rc_mirror_get on the live prefix. A present id outside the prefix
gets fill even if a held lease remains. An absent id gets empty
bytes. No new generation test belongs in this read. The store still
needs a drawn(scope) cursor returning each original Owner, Record,
pose pair and optional payload in draw order. The shared store index
and lease rows alone do not supply those values. Please publish the
cursor and scope loans plus the nested placement and effect sinks.

### Owners used across rows

The production overlay keeps rc_slot_bind and rc_slot_commit with the
renderer. The frame uses the committed owner index. It does not rebuild
a second routing table. The GPU provides the epoch admitted through
rc_device_restore or rc_device_retarget. Records owns rc_payload_issue,
rc_payload_named and rc_payload_retire. The frame only needs the active
mirror extent. The instance lookup in instance_rows.lsrk compares
retained identities but has no traversal over all drawn owners. In
particular, frame/plan.rs and frame/report.rs still rely on Store::len
for the selected scope. Please provide the live list length and its
draw-order range together, including entity owners and empty scopes.

When integrating the frame consumers into the main graph, resolve
mirror and dirty from storage once. The Linux overlay removes the
duplicate provider objects from the companion archive and links both
callers to the production definitions. No provider source was edited.
