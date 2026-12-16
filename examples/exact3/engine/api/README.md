# Engine API in Laser K

This is a partial port of `exact-engine-api`, `exact-image-api` and
`exact-collection-door` at the [Exact3 pin](../../PORTING.md). The
[coverage table](coverage.csv) separates source ownership from test
evidence. The [audit response](AUDIT-RESPONSE.md) records the findings and checks for each round.
[Recorded results](evidence.json) include per-case call counts.

## Floating-point comparisons

The clock comparator checks a generated NaN by class. A copy has a
stronger contract. A viewport projection or lookup must preserve the
original words, including signed zeros and the payload and sign of
incoming NaNs. These copies avoid conversion through K float records.

## Boundary and ownership

The check compiles three module graphs for clock and serial state,
inventory summaries and receiver comparisons. It also joins the files in
[order](order) to exercise the same cases alongside private helpers,
vendored libraries and the replay driver. Shared records live in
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
admission. The host lends a generated EaSerial under a mutex. K reserves
the next identity in place and leaves an exhausted counter unchanged.
RandomState supplies entropy for fresh reply generations.
K compares the one addressed owner and never searches other tickets.
An expired issuer returns a zero stamp. The adapter stops on exhaustion.

K validates whole image batches before applying any rows. For N live
slots K uses 3N + 1 u32 words. The first 2N + 1 are hash buckets
and the last N hold pending reports. K reuses the supplied words and
allocates any missing suffix in a local arena. Even a zero-length loan
works. EA_QUEUE_FULL indicates that the arena could not grow. Matching
compares the complete source on collisions.
Packed source arenas and slice lengths must fit u32. The example host
refuses larger arenas. The host supplies distinct live keys.

K reads and writes ImageSize JSON, DrawBox, DrawList and DrawFailure, including
nested arrays, duplicate and unknown fields, UTF-8 and size failures.
ea_decode_image, ea_box_read and ea_list_read take a mutable byte
stack as a hint. One byte per open container suffices. If it runs
short, K measures the maximum depth outside strings, grows a local byte
arena to that depth and retries base_ignore. Even an empty hint works.
Allocation failure still returns a failed read. The untagged Arrival reader
validates all JSON content under the ordinary serde recursion rules.
For generic Arrival values, a Rust serde visitor forwards primitive and
map events into EaClockFields. K selects the scalar or pair, rejects
duplicates and bad readings, and chooses the outgoing form.
K normalizes URLs, hashes collection names, selects operation and reply
kinds and formats store and origin refusals with their payloads. A
format adapter forwards primitive fields using K's keys, order and masks.
Rust serde still handles generic primitive and nested values, unknown
fields and public diagnostics for ImageSize, DrawBox, DrawList and
DrawFailure. ReplyStamp uses K validity checks and Rust u64 transport.
The producer supplies current scene rows and owns publication.

The host lends storage, performs requested lock and entropy operations,
dispatches typed Rust callbacks and runs the actual receiving engines.
The overlay calls K at runtime for the viewport constructors and
projections, drawing identities and acknowledgements. Seven viewport
methods lose Rust const qualification in this overlay. Static error
storage is generated from K literals. Each return checks the bytes from
K against the borrowed slice. A downstream
const expression using one of them still needs the Rust interface.
Rust still supplies generic serde derives in lib.rs for Viewport,
WindowIntent, Event, ScrollMotion, ScrollPosition, Question, Answered, Site,
ComponentUseSource, Mounted, Work, FailureKind, Reply, Call,
CallFailureKind, CallFailure, DurableWork, DurableFailureKind,
DurableFailure, DurableCompletion, Cause, Write, ReadKind, Read, Deadline,
Construction, ArmedDeadline, ClockFiring, LiveClockStep, ClockStep,
ShownIdentity, SessionActivity, SessionInput, SessionRecord and Turn. The adapter uses Rust's checked conversion to
return a borrowed str. K determines whether the byte range is valid.
The [reproducers](repro) document limits on generic Rust interoperability
and compiler-dependent test fixtures.

## Public items

| Rust item or method | K counterpart | Writer and lifetime |
|---|---|---|
| Node, MAX_NATIVE_KEY_BYTES | u32, EA_MAX_NATIVE_KEY_BYTES | native input boundary |
| Viewport, DEFAULT_VIEWPORT, SafeAreaInsets | EaViewport, ea_default_viewport, EaSafeAreaInsets | host sample, copied by session |
| observation_text, scroll_observation | ea_observation_text, ea_scroll_observation | caller lends bytes or output space, K validates or fills before publication |
| WindowIntent (Open, Close) | EaWindowIntent | commit drains once |
| Event (Native, Press, Text, Back, DismissModal, Scroll, Clock, Observed, Shown, Submit) | EaEvent | session input queue, Shown addresses an earlier inner event |
| Arrival (try_from, ms, observed_ms, with_observation, From, Eq, Debug, serde) | EaArrival, ea_arrival, ea_ms, ea_observed_ms, ea_with_observation, ea_equal_arrival, ea_arrival_write, ea_arrival_read, ea_clock_field, ea_clock_finish and ea_clock_emit (Rust supplies Debug and generic serde events) | caller owns checked copy, zero complemented bits mean absent |
| ScrollMotion, ScrollPosition | EaScrollMotion, EaScrollPosition | posted input, settled by turn |
| Question, Answered, Site, ComponentUseSource, Mounted | corresponding Ea records | synchronous caller, development data retained by session |
| Work, Call, DurableWork | EaWork, EaCall, EaDurableWork | engine issues, carrier drains and keeps until answer or cancellation |
| Reply, FailureKind, CallFailureKind, CallFailure, DurableFailureKind, DurableFailure, DurableCompletion | EaReply and corresponding Ea types | carrier submits, engine checks before spending authority |
| Cause.map_firing, Turn.map_record, Write, ReadKind, Read | EaCause, ea_map_firing, EaTurn, ea_map_record, EaWrite, EaReadKind, EaRead | journal retains ordered ranges, caller supplies transformed firing and arrival |
| Deadline, ArmedDeadline, ClockFiring, LiveClockStep, ClockStep | corresponding Ea records | session arms, carrier retains a copy, journal owns samples |
| Construction, ShownIdentity | EaConstruction | epoch issues, carrier returns unchanged |
| ShownInput.text, key, observation, into_parts, From | EaShownInput, ea_shown_text, ea_shown_key, ea_shown_observation, event and secure_at_capture, ea_shown_input | capture owns policy until dispatch |
| DialogCommand, SessionActivity, SessionInput, SessionRecord | EaDialogCommand, EA_RUNNING / EA_SUSPENDED_ACTIVITY, EaSessionInput, EaSessionRecord | publisher releases commands, session orders records between turns |
| reply_authority.ReplyStamp.scene_generation, Comparison | nonzero u64, ea_stamp_read, ea_stamp_write, ea_scene_generation, EA_COMPARE_* mask | process issuer, never recycled |
| ReplyEpoch.rotate, construction, issue_for_owner, issue_durable, check_construction, admit, admit_durable | EaReplyEpoch, ea_rotate, ea_construction, ea_issue_for_owner, ea_issue_durable, ea_mint_locked, ea_check_construction, ea_admit, ea_admit_durable | single issuer serializes minting, epoch owns cached identity, table owner supplies addressed status |
| ContentOwnerId, OwnerSample, ScrollTerms, ScrollClearance | corresponding Ea records | route owner |
| SegmentRect.new, is_valid | EaSegmentRect, ea_rect, ea_valid_rect | copied value |
| ViewportFold.continuous, validate, segment | EaViewportFold, ea_continuous, ea_validate_fold, ea_segment | sample owns four row-major slots |
| LayoutRegions.none, some, validate, edges_or | EaLayoutRegions, ea_no_regions, ea_regions, ea_validate_regions, ea_edges_or | sample owns five edge sets |
| LayoutEnv, ViewportSample.from_viewport, viewport, layout_env, validate | EaLayoutEnv, EaViewportSample, ea_sample, ea_viewport, ea_layout_env, ea_validate_sample | stage complete value before committing |
| ImageSize | EaImageSize | platform supplies batch, session owns accepted sizes |
| DrawSession.new, advance, DrawIncarnation.session, stamp, DrawStamp | EaDrawSession, ea_draw_session, ea_advance, EaDrawIncarnation fields, ea_reserve on EaSerial | session factory, incarnation retained across replies |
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
ea_begin checks the byte range, selects one of 53 slots in a caller
supplied table and issues a serial. ea_complete consumes only a matching
receiver and serial, releasing the payload even on cancellation. Each
independent receiver needs a separate EaDispatch for overlapping calls.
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

Run from this directory with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE set. RUST_TREE points at the pinned Exact3
checkout. The standalone build needs no Rust source tree.

```bash
./check.sh k
./check.sh
./check.sh faults
./check.sh bench
```

The full gate uses Python 3.9 or newer, Node, offline locked Cargo, the
Exact3 Rust toolchain, Clang with contraction disabled and the toolchain
Wasm linker. Build products and the scratch Rust overlay stay under
CARGO_TARGET_DIR. Use the pinned RUSTUP_TOOLCHAIN for copies outside
the reference checkout. The gate records rustc --version and uses K_PIN
or LASER_PIN for the compiler revision. Without a pin it uses the
Git checkout containing LASER. For a relocated
binary set LASER_SOURCE to the matching compiler checkout. For a Rust
tree exported without Git, EXACT3_PIN identifies the supplied snapshot.
The gate writes evidence.json to CARGO_TARGET_DIR/engine-api-check.
Set EA_RUN to append a suffix for a separate scratch run. A check
never refreshes tracked evidence or vectors. The benchmark prints
paired raw samples.
Run npm run check from the Laser root for repository checks.

The standalone k option runs with RUST_TREE unset. It uses the 776
committed sample calls and 68 committed matrix expectations. The full
gate regenerates the matrix and checks it against that snapshot, and
replays the entire fresh call log. It runs 94 API and three matrix
mutations. With EA_PILOT set to the runner built by oracle/pilot.sh,
API faults first run just the affected tests in Pilot. The unmodified
suite must pass first. Remaining faults use batched three-arm tests,
with isolated runs for ambiguous outcomes. Without EA_PILOT all API
faults take the three-arm path. Each variant has its own changed
function, transitive callers and tests.

The default gate also builds the seeded generator against unmodified
Rust libraries and the generated C ABI. Each of nine input families
gets a million comparisons. For each accepted record the harness checks
the decoded data and serialized JSON. It compares collection display
output over every Unicode scalar. The separate integration probes
require matching output and successful K calls. For each binding in
a probe they also simulate a default-valued early return. The gate
rejects a missing K call even when the result happens to match.

The additional faults option needs kmutate on PATH and the compiler
source. It builds a checked Pilot runner from that commit offline.
Each temporary copy joins its own K and tests against committed inputs.
Pass file names after faults for a subset. With no names the sweep covers
all files in order and the matrix implementation. The gate compares the
results with [per-file totals](mutation-results.tsv) and rejects any
unexplained change to the [survivor list](mutation-survivors.tsv).
[Per-file pins](mutation-pins.tsv) distinguish retained results from
files swept after a compiler update. The wire and collection sweeps
include two extra tests in oracle/fault-guards.lsrk for private input
ranges and detail tags. Those tests are counted separately from the full
gate. The four current sweeps refused 156 of 160 faults at 3214567e.
The remaining four edits are equivalent. The other 33 records are
historical, including 21 at 91ed8193 and 12 at 3214567e. Both checks
verify the [sweep inputs](mutation-inputs.json) and all per-file hashes.
The active digest covers the compiler pin, shared and vendored K, tests,
vectors, runner scripts and results. Each new sweep tries at most 40
edits with two jobs, first running the affected direct tests and
committed vectors. Only survivors need the full replay.

The stock matrix test prints the group it selected for each active
inventory row. K checks those groups, comparison flags and both drawing
selections. The names helper captures the enabled Event, Reply,
Observed and NativeEvent variants in declaration order. It compares
the K set against the stock sorted, qualified set. An index arena grows
in K for distinct names. Fixed row arrays also hold the completion
inventory, family site counts and protocol offsets. The gate regenerates
inventory_tests.lsrk and receiver_tests.lsrk from the original Rust
summary and comparison functions. Cases include the full table, mixed
families, disabled receivers, missing forwarding targets and duplicates. It also evaluates
the stock configuration match for all eight flag combinations. Both
sets of expectations are committed in tests/names.lsrk. The stock private capability
helper and independent parts of the test harness supply the expected
mutations, metrics, response bodies and refused-delivery observations
in tests/fixtures.lsrk. The same file covers Cargo unit fingerprints
and 64 scene acknowledgement and refusal combinations. A test double
supplies scene producer results to the unmodified Rust flight methods.
The harvest instruments temporary copies of receivers and the
test-only image publisher. The stock oracle also supplies boundary and
seeded examples. K processes typed helper calls, authority and scoped
batch data. For open receiver calls it checks routing and payload lifetime
using the fixture's argument bytes. The receiver's result is a host
completion. A replayed file means each case supplied API inputs to K.
It gives no independent result for the application handler or scheduler.

The generated bridge package version includes a digest of the archive,
binding source and scratch path. This keeps the link search directory
with the overlay that produced it when Cargo reuses a target directory.
The adapter restores the test and receiver sources and diffs them against
the reference before testing both API configurations and exact-engine-worker.
Each API profile also runs a Cargo test that compares public results
with stock and checks entry into eleven generated native functions.
For each function the test changes a successful answer and requires
the corresponding public field to change. It then deliberately runs
the original Rust body after the K call. This must restore the exact
stock result and trip the same check with all eleven entry bits set.
The six probe modes independently exercise all 69 production exports,
including the separate K byte path in ea_extra. Each probe replaces
one answer at a time after success and requires a different output or
exit status. The full gate also tests two skipped calls inside Cargo. The selected build enables native, typography and canvas drawing. Two
ignored native tests fail on stock, harvest and adapter. A separate check
compares their names and observations. They are excluded from pass totals.

Harness and adapter code under `oracle/` contributes no ported lines.
See [research.md](research.md) for scope and timing.
