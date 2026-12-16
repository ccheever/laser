# Requests for the owning crates

The rows below use paths under `engine/core-engine/src/`. Counts are the
physical lines in each group's coverage.csv. Each row may need more than
one interface. Do not sum these counts across requests. SEAMS.tsv lists
the individual interfaces. A private declaration or wire reader alone
does not give a consumer ownership of live values.

| Owner | Rust types or methods | K interface still needed | Rows and lines |
| --- | --- | --- | --- |
| exact-engine-api | Event, Arrival, ArmedDeadline, reply_authority::ReplyStamp | Publish importable records or owned table handles with retain, borrow and release. Keep capture identities and opaque construction stamps valid through move, firing and drain. Use the existing arrival codec and authority checks. | lib.rs 1374, lifecycle.rs 554 |
| exact-engine-api | Engine, Turn, Cause, ClockFiring | A selected dispatch surface and a borrowed range of committed turns exposing cause, schedule, verdict and wake owner. Preserve the journal lifetime through forgetting. | lib.rs 1374, lifecycle.rs 554 |
| exact-engine-api | SessionInput, SessionRecord | Project tag, ticket, activity and wake fields including a stamp handle into a contiguous borrow for session_records. | lifecycle.rs 554 |
| exact-plan | Value, Code | Stable table handles for evaluated values and code, including collections, property arguments, lexical slot reads, row keys and release. The existing postorder value transport is used for kept images. | style_snapshot/mod.rs 1353, style_snapshot/builder.rs 488 |
| exact-core-eval | Scope, run | Execute code over a borrowed evaluation context with slot, resource, path and tracked-read requests. Return a value or the original trap. | style_snapshot/mod.rs 1353, style_snapshot/builder.rs 488 |
| exact-kernel-style | style_tree::StyleTree, StyleOp | Apply the actual operations, query roots and nodes, and release a tree with the snapshot. | style_snapshot/mod.rs 1353, style_snapshot/builder.rs 488 |
| exact-kernel-style | StyleProps, theme | Patch, mask and bind a tuple-scoped theme, tracking token reads including missing values. | style_snapshot/builder.rs 488 |
| exact-plan-kernel-helpers | bridge::KeyframesTable, theme_table_at, prop_value, set_binding_style | Lookup selected tuple, convert properties and style bindings, resolve keyframes and return refusals in binding order. | style_snapshot/builder.rs 488 |
| exact-core-plan | Admitted, Links, Session, RootSettings | Admit and boot a product selection, lend the live session for work and layout updates and install a settings provider with release. | lib.rs 1374 |
| exact-core-data | kept::KeptImage | Expose the image's resource entries as an ordered retained K table usable directly by boot. The vendored image reader already checks the byte representation. | lib.rs 1374 |
| exact-core-route | Routes | Retain booted router state and dispatch a navigation against the admitted session with refusal and release. | lib.rs 1374 |
| exact-core | style_ir::BorderGrid, layout_seam::LayoutRetirement | Install the private border resolver and poll the detached release queue through exhaustion. | lib.rs 1374 |
| exact-core | scene_names::NodeNumbers, PublishedRows | Resolve host numbers to held row indexes while the projection is borrowed by the scene matcher. | lib.rs 1374 |
| exact-scene | text::StyledPlatform | Measurement operation and completion protocol for the selected text platform. | lib.rs 1374 |
| exact-core-plan | paint::Reader, PaintInputs, table_work | Bridge live sessions to cp_reader_paint with property rows, dynamic stores, parent site lookups and a shared comparison counter. | border.rs 441, stacking.rs 240 |
| exact-core | scene_delta::TextNode | Borrow live layout, text paint and parent slot identities from a retained row. | border.rs 441, stacking.rs 240 |
| exact-plan | Plan.binding, Plan.str | Iterate the admitted node's bindings and resolve code and literals to bytes without reconstructing the plan. | border.rs 441, stacking.rs 240 |
| exact-scene | Sides, Tables | Mutable side insertion by key and reverse reads of items and children on the same live scene table. | border.rs 441, stacking.rs 240 |

Host files and OS debug error strings in `engine/core-engine/build.rs`
(55 lines) are a host boundary. There is no Exact3 crate that can publish
those types. The outstanding buffer sizes are recorded in BLOCKERS.md.

## Additional consumers at e8e8008207

SEAMS.tsv lists every affected path and its group-ledger count. The
requests below extend the earlier boot and paint requests to live turns.
A loan includes the generation for which the rows are valid.

| Owner | Requested interface | Consumers |
| --- | --- | --- |
| exact-core-plan | Session with action dispatch, changed slots, journal writes, route and surface effects, per-frame measure and settle, reveal_row, shown-base access and refusal. Expose ordered reader rows with their virtual keys. | data, input, routes, projection, publish, drawing |
| exact-core-plan | Session.due, defer_due_mutation, run_due_at, reschedule_live_due and ticket, journal and transaction completions. Clone host_facts::HostFacts into an unpublished candidate, call Session.update_host_facts and release on refusal. Supply Session.set_intrinsic_sizes for an atomic image batch. | data, projection |
| exact-core-plan | Site and paint::Reader loans for dynamic and authored rows, palettes and media. Resolve surface_resource_reads from the original argument expressions. | projection, drawing |
| exact-core | scene_delta::ReaderProjection with TextNode and PendingChange, scene_names::HostRow, NodeNumbers, StagedNumbers and PublishedRows. Need lookup in both directions, clone, stage, transfer and discard with the generation. | projection, input, routes, publish, drawing |
| exact-plan | Value equality, string and list access, encoding, literal and operand reads over the admitted Plan including Plan.str. Retain the handles until the candidate is retired. | input, drawing |
| exact-scene | Tables, Sides, Revision, Header, Snapshot and Acknowledgement. Lend generation-aware node, side, child and root spans. Apply a revision or a folded sequence transactionally and expose the shown base for input. | projection, publish, input, routes, drawing |
| exact-engine-api | Event, Turn and reply_authority::ReplyEpoch with the current stamp, refusal and capture checks. Expose the move and release paths for DrawIdentity, DrawList and DrawRequest. | input, routes, data, drawing |
| exact-core-route | Routes with tab-order URL bytes, navigation dispatch and typed reply loan for a pending drop or pop. | routes, input |
| exact-image-api | ImageSize rows tied to the image source and measured dimensions for the session transaction. | projection |

The dialog flight uses the same three-part receipt as the host batch.
The exact-engine-api owner must provide DialogCommand and its target
Node loan with the original identity through acknowledgement. This
affects input.rs (1,496) and publish.rs
(620). The shared flight stores the receipt and count.

## Stock integration fixture

The exact-core-link owner needs to regenerate the tests/fixtures/body.expr
initializer for exact-core-plan::Links at the reference pin. Both the
unmodified and the adapted contract targets report E0063 for clipboard.
The separate scratch diagnostic in oracle/adapter/run.py never changes
the pinned fixture and cannot qualify the original target for rung 3.

## Geometry test dependencies

The viewport bridge does not receive calls from six of the assigned
tests. For layout_env_1245.rs, exact-core-layout needs the scalar
environment path of math::eval_ops and contract-lower needs the
keyboardgeometrychange placement rule from nodes.rs. The geometry
group has temporary providers for those two paths. The owners test
uses the attribute and value checks from contract-lower. The grouped
replay checks mapped origins and shorthand errors on projected
declarations. The inspector replay checks route lowering and edited
plan decoding. The six cases have differential evidence. Replacing
the capture harness still requires complete mapped source compilation
and the combined route and plan providers.

## Origin and inspection at 03cc742837

Origin hooks, terminal handling, reload and development inspection add
716, 684, 150 and 1,266 group lines respectively. They need a live
exact-core-plan Session including terminal carry, the exact-engine-api
Turn records and the exact-core reader and scene loans above. Terminal
and inspection also need typed exact-plan values. Projection needs
exact-scene Tables to borrow node, generation, kind, flags, four frame
bit fields and child span until acknowledgement. Install moved items
and fresh sides atomically, retaining the old generation on refusal.
For Session.set_intrinsic_sizes supply a batch of slot, width bits,
height bits and clear flag with one commit or refusal.

Web's engine request is published in shared/web.lsrk. The live
exact-core-eval operation remains the evaluator owner's responsibility.
The four web callers account for 2,295 lines outside this crate.

## Cross-crate requests at aa4e82d684

* Core-plan should accept an ordered loan of canvas Plan IDs for
  evaluate_canvas_surfaces and expose surface_by_node until mutation.
  Data needs the typed HostFacts candidate, plan values, kept keys,
  due transaction and answer delivery. Input needs shown_target,
  pending-drop and measurement operations on that same session.
* Core and scene should project an active entry by visit, node, outlet
  and generation, with the matching NodeNumbers. Give the publication
  owner an install or release operation for StagedNumbers with the
  PublishedRows, child and native tables and moved Sides. Input needs
  access to the Revision apply and fold operations for this token.
* Engine API should lend authenticated Turn, ReplyEpoch, DrawIdentity,
  DrawRequest, DrawList and dialog payloads, and run registered
  collectors on the typed revision with its numbering grant.
* Core-eval should consume CeDevScope with its live route metadata,
  returning either a plan Value handle or the original trap and pc.
  Kernel-style should provide ks_style_tree_node and ordered theme
  token reads including missing names. Plan helpers still own property
  conversion, keyframes, theme lookup and icon and face resolution.
* Contract should transfer compiled source locations and directory
  payloads together with the Plan. The live reader, token set and
  active regions must refer to the same epoch for inspection.

## Additional requests at 9103dc16d5

* For input's gesture_commit.rs, exact-core-plan must lend the session
  reader at delivery. The core reader must expose the current carried
  HeightDragFor type and bytes, parent, display, disabled flag, ID and
  computed height at one generation. A release must recheck the branch.
* For terminal_reload.rs, core-plan must transfer the result of
  Session::extract_terminal_carry with its Value rows to
  Admitted::boot_terminal_with_carry. Preserve the sibling plan,
  host, window and projected route entries until success or disposal.
* Inspection and origin require one retained API Turn loan with writes
  in commit order, even when a slot repeats. Include arrival and work
  events, and retain the payload through ce_inspect_patch. The journal
  prefix and release count are shared independently of this payload.
* Projection and publication need NodeNumbers to accept StagedNumbers
  with PublishedRows, PendingChange, native tables and moved Sides at
  the accepted epoch. Release the stage on rejection. Provide typed
  Snapshot item, entry, apply, side comparison and removal, including
  table 6. The current packet reports status 26 there. The engine API
  also owns the typed host commands, ShareRequest and dialog payloads
  for the receipt lifetime.

## Input scroll at 2eb275736a

The shared covered set now supports both caller-lent slices and
persistent K arenas. The remaining cross-crate requests for
input_scroll.rs are exact-core-plan Session window measurements and
reach actions, the ReaderProjection ancestor walk in leaf-to-root
order and exact-plan Value conversion for journal writes. The
gesture_commit.rs path no longer waits on these providers.

## Android Hybrid and Apple consumers

The engine-side IbexAppCarrier and LocalCall operations in shared/ibc.lsrk
require exact-js-ibex to retain the actual plan-bound VM, IBC image
and invocation roots. Its invoke and local-ticket kernels alone do
not execute guest bytecode. The adapter needs from_plan, start_local_call,
take_requests, complete, take_reply and release on a live invocation.
Keep the VM loan valid through the final reply or explicit drop.
The API owns the underlying capability admission, window intents,
Mounted and Site payloads. Use its EaWindowIntent, EaMounted and EaSite
from engine/api/types.lsrk in that provider's joined graph.
