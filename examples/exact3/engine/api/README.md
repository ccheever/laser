# Engine API in Laser K

This is a partial port of `exact-engine-api`, `exact-image-api` and
`exact-collection-door` at the [Exact3 pin](../../PORTING.md). The
[coverage table](coverage.csv) separates source ownership from test
evidence. [Recorded results](evidence.json) include per-case call counts.

## Boundary and ownership

The build joins the files in [order](order). All shared types live in
[types.lsrk](types.lsrk). A node, length or row index is u32. A ticket,
session, lease, construction generation or byte charge is u64. The caller
lends disjoint byte and word slices for one synchronous operation. An
EaRange is a start and count in the owner's table. The owner must retain
the table while a range is live. Expected failure returns a verdict, an
absent value or a negative length. Discard unpublished scratch on failure.
A trap leaves the charge unknown.

K owns the viewport constructors, staging, validation and lookups. It
owns reading validation, arrival equality, the compact arrival forms,
scroll formatting, UTF-8 slicing, capture policy, record mapping and
default receiver decisions. K mints reply and drawing stamps and checks
admission. The host serializes the process counters and supplies entropy.
K compares the one addressed owner and never searches other tickets.
An expired issuer returns a zero stamp. The adapter stops on exhaustion.

K also validates image batches against supplied live rows and applies
updates only after validation, writes ImageSize JSON, normalizes URLs,
hashes collection names, selects operation and reply kinds, and formats
fixed origin reasons, store remedies and oversize refusals. The caller
provides the scene rows and owns publication.

Rust still supplies typed trait selection, generic serde and formatting,
the containers backing the Rust interface, store payload tables, dynamic
origin refusal details, and the actual receiving engines. The adapter
keeps Rust const value construction, the checked conversion to borrowed
str, and the public Rust vocabulary. It bypasses runtime bodies for
viewport validation and lookup, arrival checks and equality, scroll and
observation helpers, engine defaults, reply issuance and admission, and
drawing stamp allocation and acknowledgement. Image and collection
operations have differential evidence only. A K request describes an
external receiver call. No engine queue, Contract interpreter, journal
or platform implementation is provided by this API.

## Public items

| Rust item or method | K counterpart | Writer and lifetime |
|---|---|---|
| Node, MAX_NATIVE_KEY_BYTES | u32, EA_MAX_NATIVE_KEY_BYTES | native input boundary |
| Viewport, DEFAULT_VIEWPORT, SafeAreaInsets | EaViewport, ea_default_viewport, EaSafeAreaInsets | host sample, copied by session |
| observation_text, scroll_observation | ea_observation_text, ea_scroll_observation | caller lends bytes or output space, K validates or fills before publication |
| WindowIntent (Open, Close) | EaWindowIntent | commit drains once |
| Event (Native, Press, Text, Back, DismissModal, Scroll, Clock, Observed, Shown, Submit) | EaEvent | session input queue, Shown addresses an earlier inner event |
| Arrival (try_from, ms, observed_ms, with_observation, From, Eq, Debug, serde) | EaArrival, ea_arrival, ea_ms, ea_observed_ms, ea_with_observation, ea_equal_arrival, ea_encode_arrival and ea_decode_arrival (Debug and generic serde remain Rust) | caller owns checked copy, zero complemented bits mean absent |
| ScrollMotion, ScrollPosition | EaScrollMotion, EaScrollPosition | posted input, settled by turn |
| Question, Answered, Site, ComponentUseSource, Mounted | corresponding Ea records | synchronous caller, development data retained by session |
| Work, Call, DurableWork | EaWork, EaCall, EaDurableWork | engine issues, carrier drains and keeps until answer or cancellation |
| Reply, FailureKind, CallFailureKind, CallFailure, DurableFailureKind, DurableFailure, DurableCompletion | EaReply and corresponding Ea types | carrier submits, engine checks before spending authority |
| Cause.map_firing, Turn.map_record, Write, ReadKind, Read | EaCause, ea_map_firing, EaTurn, ea_map_record, EaWrite, EaReadKind, EaRead | journal retains ordered ranges, caller supplies transformed firing and arrival |
| Deadline, ArmedDeadline, ClockFiring, LiveClockStep, ClockStep | corresponding Ea records | session arms, carrier retains a copy, journal owns samples |
| Construction, ShownIdentity | EaConstruction | epoch issues, carrier returns unchanged |
| ShownInput.text, key, observation, into_parts, From | EaShownInput, ea_shown_text, ea_shown_key, ea_shown_observation, event and secure_at_capture, ea_shown_input | capture owns policy until dispatch |
| DialogCommand, SessionActivity, SessionInput, SessionRecord | EaDialogCommand, EA_RUNNING / EA_SUSPENDED_ACTIVITY, EaSessionInput, EaSessionRecord | publisher releases commands, session orders records between turns |
| reply_authority.ReplyStamp.scene_generation, Comparison | nonzero u64, ea_scene_generation, EA_COMPARE_* mask | process issuer, never recycled |
| ReplyEpoch.rotate, construction, issue_for_owner, issue_durable, check_construction, admit, admit_durable | EaReplyEpoch, ea_rotate, ea_construction, ea_issue_for_owner, ea_issue_durable, ea_check_construction, ea_admit, ea_admit_durable | single issuer serializes minting, epoch owns cached identity, table owner supplies addressed status |
| ContentOwnerId, OwnerSample, ScrollTerms, ScrollClearance | corresponding Ea records | route owner |
| SegmentRect.new, is_valid | EaSegmentRect, ea_rect, ea_valid_rect | copied value |
| ViewportFold.continuous, validate, segment | EaViewportFold, ea_continuous, ea_validate_fold, ea_segment | sample owns four row-major slots |
| LayoutRegions.none, some, validate, edges_or | EaLayoutRegions, ea_no_regions, ea_regions, ea_validate_regions, ea_edges_or | sample owns five edge sets |
| LayoutEnv, ViewportSample.from_viewport, viewport, layout_env, validate | EaLayoutEnv, EaViewportSample, ea_sample, ea_viewport, ea_layout_env, ea_validate_sample | stage complete value before committing |
| ImageSize | EaImageSize | platform supplies batch, session owns accepted sizes |
| DrawSession.new, advance, DrawIncarnation.session, stamp, DrawStamp | EaDrawSession, ea_draw_session, ea_advance, EaDrawIncarnation fields, unique issuer serial | session factory, incarnation retained across replies |
| DrawIdentity, DrawBox, DrawCause, DrawEnvironment, DrawRequest, DrawList, DrawFailure, CanvasDrawing, CanvasPublication | corresponding Ea types | engine releases request, carrier returns lists, publisher owns revision |
| CanvasAcknowledgement.new, for_incarnation | EaCanvasAcknowledgement, ea_canvas_ack, ea_for_incarnation | publication owns stamp and shown header |
| CollectionKind, CollectionOp.kind, CollectionReply.kind, CollectionWork | EA_COLLECTION_* tags, EaCollectionOp, ea_op_kind, EaCollectionReply, ea_reply_kind, EaCollectionWork | engine issues ordered work, origin carrier answers |
| PageCommit, PageAck, PageRefused, ReplaceRefusal, Display | corresponding Ea records and ea_refusal_text | store commits whole page or caller retains original |
| location_of, Refusal | ea_location_of, EaRefusal | router owns canonical URL |
| CapabilityInfo, Class, InstanceKey, Kind, Life, Owner, OwnerId, OwnerKind, Recovery, Source, Ticket, Verdict | EaCapabilityInfo, EA_* tags, EaInstanceKey and EaOwner, EaSource, u64 tickets and owner IDs | session model owns leases |
| Acknowledgement, Metrics, Observation, Observed, Phase, Revision, DialogAction, Measurement | EaAcknowledgement, EaMetrics, EaObservation, scene tags and revision and text handles | scene owns tables and run contents |
| collection_id, Edit, EditDelivery, EditReply, OperationId, OriginHead, OriginRefusal, OriginWindow, Write | ea_collection_id, EaCollectionEdit, EaEditDelivery, EaEditReply, EaOperationId, EaOriginHead, EaOriginRefusal, EaOriginWindow, EaOriginWrite | collection store owns rows, windows and detailed refusals |

The tag names and default behavior are in [engine.lsrk](engine.lsrk).
Method arguments use the row in the selected table and an optional
arrival. Drains return ordered ranges. A payload tag only identifies a
row type. The receiver must supply that row and preserve its lifetime.
The generic clock mapping is split into ea_needs_firing and ea_map_record
so callers invoke the transformation only for an actual firing.

## Trait translation

Each receiver is a synchronous typed call or an explicit request to a
selected implementation. A request identifies the operation and its input,
and a result carries its output or refusal. Only the implementation can
commit its state. The API does not implement Contract execution, layout,
native I/O, durable storage or scene production.

| Rust trait and entries | K form and state owner |
|---|---|
| Platform.measure, StyledPlatform.measure | measurement request and EaMetrics result, synchronous host owns font data |
| Engine.Capability, info, post, post_worker, run, sync, completions_held, deliver, replay_delivery | EaCapability and EaEngineRequest operations, engine owns queues and ticket table, K defaults return worker input and reject timed replay |
| Engine.take_work, take_cancelled, resize, resize_recorded, acknowledge, refuse, take_revision | drain and publication requests, single session publisher owns flight and resends, default recorded resize rejects replay |
| Engine.open, url, turns, next_turn_index, forget_turns, retire_step | navigation and journal requests, engine owns history, defaults count all turns, retain all, finish retirement |
| ShownInputs.shown_identity, post_shown | capture and enqueue requests, session retires raw receiver |
| Deadlines.live_clock, deadline, armed_deadline, post_deadline | clock requests, host supplies readings and retains one arm |
| Calls.take_calls, Durable.take_durable | separate ordered drain requests owned by engine |
| DialogCommands.acknowledge_dialogs, set_presented_dialogs | settle and presentation requests, publisher drains once |
| InsetViewport.resize_with_insets, EnvViewport.resize_with_sample | complete resize requests, session stages sample before layout |
| SessionLifecycle.post_session_activity, post_viewport | activity and viewport requests, session owns suspension and FIFO |
| KeptAnswers.open_kept, take_kept | open and image requests, host keeps one opaque image |
| ImageObservations.image_sizes | ea_image_sizes, atomic validation and application by image owner |
| Draws.take_draws, take_draw_retirements, draw_failure, take_canvas_revision, acknowledge_canvas, refuse_canvas | canvas requests, publisher owns flight and engine retires recorders before draining draws |
| Collections.CollectionCapability, collection_info, take_collection_work, deliver_collection | EaCapability plus kind, collection requests, engine retains ticket on malformed reply |
| OriginPort.open, head, edit, read | origin requests, single store writer owns partition |

## Reproduce

From the lane root in Bash with the pinned compiler and cached Rust
dependencies, run

```bash
source /home/ccheever/k-port/lanes/engine-api/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/engine/api"
./check.sh
./check.sh bench
```

The first command in the crate runs the entire gate. The second runs
one named optimized arrival workload. Build products, traces and Cargo
overlays live in lane scratch. The gate uses offline locked Cargo, the
Exact3 Rust toolchain, Clang with contraction disabled and the toolchain
Wasm linker under Clang's versioned name. All compiler bindings are
generated. Run `npm run check` at the Laser root for repository checks.

The harvest logs argument words in a temporary implementation and
batch metadata in a copy of the test-only image publisher. The stock
binary generates boundary and seeded answers. Authority and scoped image
results come directly from traced execution. The adapter restores the
fixture and checks the whole test tree against the reference with diff.
The selected build enables native, typography and canvas drawing.
Two ignored native tests are run separately on stock, harvest and adapter
builds. The script reports their failures and checks for any change in
the failing cases or observations. They count as failures in the separate
probe, never as passes.

The oracle has 1,220 lines across `oracle/*.*`. The adapter adds 235
lines in `oracle/adapter/`. These counts exclude generated bindings,
vectors and the top-level shell driver. Neither contributes ported lines.
See [research.md](research.md) for limits, scope and timing.
