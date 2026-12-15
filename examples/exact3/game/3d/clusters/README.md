# Local lights and clustered shading

The lead owns this group. Its assignment is frozen in the root GROUPS.tsv.
The table defines the K interface. The local coverage ledger distinguishes
implemented operations from planned ones. Import the records from the
root types.lsrk without changing their layouts.

| Rust item | K entry and ownership |
|---|---|
| Lamp, Lamp::new | G3Lamp and g3_lamp_new return five light words by value |
| Spot, Spot::new | G3Spot and g3_spot_new store an index into the caller's G3Lamp bank and two cone angles |
| Lamp::illuminance, Spot::illuminance | g3_lamp_illuminance and g3_spot_illuminance borrow the resolved lamp, offset, normal and optional axis, and write three lux words |
| Lamp::sample | g3_cluster_sample owns range, distance floor, window, incidence and spot interpolation |
| lamps::list | g3_lamp_list supplies the look registry in Lamp and Spot order |
| Lamps, Hooks, HOOKS, Solids::lamps, Solids::socket_lamps | g3_lamp_hooks selects ordinary or socket callbacks. Per-producer state owns sorted keys, live rows, retained poses, tiles and per-view grids. Registration exposes only requests to the renderer |
| Lamps::sync, frame, frame_with | g3_lamp_sync validates a complete batch before changing rows. g3_lamp_visit, g3_lamp_plan and g3_lamp_pose select rows and request poses for g3_lamp_socket and g3_lamp_tile |
| ClusterFault, Solids::cluster_seed | g3_lamp_seed checks the producer and returns its G3ClusterFault. The release path uses no fault |
| ClusterWork, Solids::cluster_work and clear_cluster_work | g3_lamp_work reads, accumulates and resets all seven G3ClusterWork counts |
| clusters_wasm::lit3d_frames | g3_room_stream selects a frame loan. g3_room_capacity and g3_room_frame size and serialize the GPU frame, then publish the completed prefix |
| clusters_wasm::cluster_cpu | g3_room_begin and g3_room_complete issue the prepare and draw requests, track the phase and accumulate byte totals |
| Light, Projection, Grid, nearest | g3_cluster_light packs 16 words. g3_cluster_bounds, g3_cluster_score and g3_cluster_nearest handle projection, clipping and stable ranking. g3_grid_update maintains the masks and emits ordered buffer writes |

The grid owner retains each view until the producer forgets it. It owns
3,456 cells of four 64-bit membership words, each stored as two u32 lanes. The renderer accepts the
header, depth boundaries, changed light slots and consecutive 16-byte
cell runs. The sender keeps its output loans alive only through the
corresponding write. No camera, socket or GPU pointer enters a saved row.

## Grid protocol

A new view borrows a zeroed bank of 33,314 words. The first word holds
the initialisation flag and count. The next 33 store the camera and
header. Slots 34 and 4,130 start the packed light rows and integer
bounds. Slot 5,666 begins the membership masks. K owns the layout,
the before and after comparisons, membership changes, stable ordering
and the submitted spans. The next update reuses this bank. Forgetting
the view releases the loan.

Call g3_grid_words with 0, 1 and 2 for the state, commands and data
capacities. A successful g3_grid_update fills the command count and
overflow count, then triples of binding, byte offset and word count.
The words for each triple immediately follow the previous payload.
An undersized command loan produces no output. Other malformed requests
set the count to 0xffffffff without changing the retained view.

g3_cluster_nearest needs three u32s per input light. Its result is the
visible prefix length, with original indices sorted by squared distance.
Equal keys keep input order. The frame owner applies the 256-row limit.

## Admission

The batch interface borrows eight u32 words per change. The tag is
zero for removal, one for a point or two for a spot. Five lamp words
and two half angles follow. K validates all cones first, then every
lamp value, before writing any output. Each result row holds the
five words, the outer and inner cosines and the packed draw tint.
The status is zero for success, one for a malformed request, two for
an invalid cone and three for an invalid lamp. The caller waits for
success before publishing even the first draw or removal.

## Retained index

Reserve g3_lamp_words(old_slots, change_count) u32 words. A zero result
refuses the size. Reserve the previous byte count plus incoming key
bytes in the separate pool. The first three bank words count slots,
live rows and retained bytes. A zeroed bank starts empty. The caller
passes the validated batch plus one eight-word key per change. A key
stores scope presence, view, owner kind, two identity words, byte offset,
length and part. Entity generations and every byte of an instance key
participate in the comparison.

K keeps the sorted permutation and the insertion-ordered slots. Each
slot contains a one-based cache token, eight key words, seven lamp and
cone words, a permutation cell and a relocation cell. A token through
old_slots selects an existing opaque render-core pose pair. Larger
tokens index incoming changes. Zero means a hole. After a successful
call, rebind the selected cache loans in slot order and drop the rest.
The action for each input is zero for a miss, one for removal or two
for a new or updated draw. On a short loan, discard no previous state
and apply no action. g3_lamp_visit excludes holes, zero radii and
other views before requesting a pose.

## Per-view inputs

g3_lamp_pose borrows two ten-word poses in translation, quaternion and
scale order. It returns a complete pose and requests a moving frame
when the endpoints differ before phase one. A tick-pose seed changes
the chosen pose while preserving the notification. g3_lamp_socket
consumes the unbound, unresolved or matrix response. An unresolved
socket suppresses the light. A matrix replaces position and direction
using the asset provider’s point transformation.

g3_lamp_tile borrows the sorted atlas descriptors, each with eight key
words and two tile words. It selects by scope, owner and part, preserving
an unshadowed row on a miss. The Rust adapter supplies pose pairs,
socket matrices and the atlas loans and executes the requested writes.


## Hooks and view lifetime

g3_lamp_registration publishes the sort class, the ordered look slots,
then fragment buffer bindings and byte counts. g3_lamp_name supplies
the names. g3_lamp_report borrows the matrix, viewport and translation
and asks render-core to project a two-pixel square. A different sort
class or an invisible point yields no report. g3_lamp_capacity sizes
the output of each g3_lamp_text pass. The three passes append the kept
source, install the local term and apply the requested development edit.

The first word of the view loan counts the live IDs that follow it.
Allow one spare slot on acquisition. g3_lamp_view selects the grid by
slot, creates a slot on the first request and shifts subsequent slots
on release. The host binds a grid to the returned index, retaining each
view's bank across frames. A forget miss is 0xffffffff. A short or
invalid loan returns 0xfffffffe. g3_lamp_plan selects pose refresh, tick,
buffer refresh and work sampling. g3_lamp_limit caps the nearest list.

## Browser room

The K interface uses caller loans in place of a leaked native pointer.
Start g3_room_stream with kind zero, the number of frames provided by
the room and three state words. Status 1 requests the frame at state[0].
The host lends its device session words, including the 128-word session
prefix, and provides g3_room_capacity(state[2], words) output bytes.
Complete with kind 1 and the requested index. Keep the published prefix
on refusal and retry the same request. Status 2 publishes state[2] bytes,
starting with a little-endian length and one length per encoded frame.
The caller releases the storage. An empty sequence publishes four zeros.

The CPU owner uses seven words. Its responses are 1 for prepare, 2
for the warm-up, 3 for a timed draw and 4 for completion. Supply the
actual frame byte count to g3_room_complete after each draw. The last
word contains the wrapping u32 total. The first draw has no charge.
A zero response refuses a short loan or a completion out of order.

The native harness uses the stock room fixture. The device oracle's
unchanged Flat trait source and two macro templates live under
oracle/device. The installer selects just the value conversions and adds
them to a temporary device crate. It retains the original wire encoder
for comparison. The K path uses the device provider's gd_encode and
the base checksum. The full suite also supplies the recorded frames
from the revision and depth-slice cases.

## Loss comparison

The independent loss client calls g3_cluster_loss with the two
positions and range in 28 bytes. A 22-word loan receives a tolerance
and up to 21 samples for seven directions and three gaps. An empty
interval returns zero samples. The short-range variation uses the
same inputs as the original refusal case. Both the K replay and the
native client compare the 185 light rows against the pinned Rust
calculation. Neither supplies an expected value to the calculation.
