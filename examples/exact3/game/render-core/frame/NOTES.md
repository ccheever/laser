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
