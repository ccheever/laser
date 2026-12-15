# Engine API in Laser K

Experimental interface for the Exact3 pin in [PORTING](../../PORTING.md).
The table describes the target interface. [coverage.csv](coverage.csv) records
what actually runs. The split image and collection libraries share this directory.

## Boundary and ownership

Join the files in build order. K names start with Ea for records and sums,
ea_ for operations and EA_ for constants. Fields use the Rust names where
possible. A node and an index are u32, a ticket, session, lease, generation
of a construction or byte charge is u64. The caller lends UTF-8 bytes for
a synchronous operation. Persistent text and vectors use ranges into the
owning session's K arenas. A caller must keep that storage alive until the
last consumer finishes. Expected refusals are values. After a trap discard
the unpublished job, including its storage, with unknown charge.

| Rust item or method | K counterpart | Writer and lifetime |
|---|---|---|
| Node, MAX_NATIVE_KEY_BYTES | u32, EA_MAX_NATIVE_KEY_BYTES | native input boundary |
| Viewport, DEFAULT_VIEWPORT, SafeAreaInsets | EaViewport, ea_default_viewport, EaSafeAreaInsets | host sample, copied by session |
| observation_text, scroll_observation | ea_observation_text, ea_scroll_observation | caller lends bytes or output space, K validates or fills before publication |
| WindowIntent (Open, Close) | EaWindowIntent | commit drains once |
| Event (Native, Press, Text, Back, DismissModal, Scroll, Clock, Observed, Shown, Submit) | EaEvent | session input queue, Shown addresses an earlier inner event |
| Arrival (try_from, ms, observed_ms, with_observation, From, Eq, Debug, serde) | EaArrival, ea_arrival, ea_ms, ea_observed_ms, ea_with_observation, ea_equal_arrival and wire codec | caller owns checked copy, zero complemented bits mean absent |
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
| location_of, Refusal | location dependency, EaRefusal | router owns canonical URL |
| CapabilityInfo, Class, InstanceKey, Kind, Life, Owner, OwnerId, OwnerKind, Recovery, Source, Ticket, Verdict | EaCapabilityInfo, EA_* tags, model owner records, EaSource, u64 tickets and owner IDs | session model owns leases |
| Acknowledgement, Metrics, Observation, Observed, Phase, Revision, DialogAction, Measurement | EaAcknowledgement, EaMetrics, EaObservation, scene tags and revision and text handles | scene owns tables and run contents |
| collection_id, Edit, EditDelivery, EditReply, OperationId, OriginHead, OriginRefusal, OriginWindow, Write | ea_collection_id, origin payloads and EaOperationId, EaOriginHead | collection store owns rows, windows and detailed refusals |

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

From the lane root with the pinned tools and Rust checkout, in Bash

```bash
source "$PWD/lane-env.sh"
export TMPDIR="$LANE_ROOT/scratch"
(cd rust && cargo test --offline --locked -p exact-engine-api)
cd laser/examples/exact3/engine/api
bash oracle/check.sh
python3 oracle/mutate.py
(cd ../../../.. && npm run check)
```

The Rust program in oracle is test scaffolding. It links stock release
libraries with generated K bindings. Wasm runs the same boolean tests under
Node. The script uses the Rust toolchain's existing Wasm linker under
Clang's versioned name inside scratch.
