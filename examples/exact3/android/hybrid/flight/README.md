# Publication flight

## Interface and ownership

The session supplies storage to one K writer. The writer owns the
publication identity, next sequence, recovery bit, fault switches and
retry cursor. The theme owner may queue a refresh. Delta owns the
frame until publication and keeps its completed prefix frozen until
settlement. The helper's returned byte copy belongs to its caller.
The engine and scene supply revisions and apply results. Feature
owners release their caches when requested. Session teardown drops
the storage and any outstanding loan together.

| Rust item in flight.rs | K counterpart | State or effect |
|---|---|---|
| FlightState, Idle, InFlight | AhFlightState, AhFlightKind | Seven public fields in frozen declaration order. Zero initializes Idle. |
| FlightState::is_in_flight | ah_flight_is_in_flight | Read kind |
| FlightState::seq | ah_flight_seq | Read current sequence or zero |
| Session::flight_state | ah_flight_state | Borrow the current header |
| Session::in_flight_seq | ah_flight_step 10 | Read current sequence |
| Session::has_pending_revision | ah_flight_has_pending_revision | Borrow theme, recovery and dialog flags |
| Session::invalidate_encoder_caches | ah_flight_invalidate_encoder_caches | Order per-feature retirement |
| Session::acknowledge_delta | ah_flight_acknowledge_delta | Match identity before engine or local settlement |
| Session::refuse_delta | ah_flight_refuse_delta | Invalidate and schedule recovery |
| Session::acknowledge_in_flight | ah_flight_drive 5 | Use live identity for settlement |
| Session::take_delta | ah_flight_take_delta | Select revision and lend frame |
| Session::take_and_acknowledge_delta | ah_flight_drive 8 and ah_flight_copy | Copy before settlement |
| Session::set_seed_eager_ack_for_test | ah_flight_drive 6 | Store eager switch |
| Session::set_seed_skip_encoder_reset_on_refuse_for_test | ah_flight_drive 7 | Store reset switch |

## Commands and completions

The release graph follows [join.txt](join.txt). The session lends
18 u64 words. Words 0 through 6 hold the public header. Words 7
through 12 hold the last sequence, queued theme, whole recovery,
two fault switches and the take-attempt count. Words 13 through 17
hold the requested operation, ticket, owner session, owner generation
and helper phase. Zero initializes the loan. The session synchronizes
the queued theme when entering the writer.

Use `ah_flight_step` for read-only queries 4 (pending), 9 (live)
and 10 (sequence). Use `ah_flight_drive` for calls that can change
state. Zero and one are terminal false and true. Two rejects malformed
input. Three rejects a stale completion without spending the pending
ticket. Larger results identify the next effect. Echo that operation,
the ticket and the issuing session and generation exactly once.
Capture the owner before applying a scene that can advance its header.

| Operation | Effect |
|---|---|
| 1, 2, 3 | Start a take, acknowledge or refuse |
| 5, 6, 7, 8 | Settle current, set either fault switch or start the copy helper |
| 20 | Poll the engine. Status 0 is empty, 1 ready, 2 error and 3 unsupported colour |
| 21–24 | Apply, refuse unsupported colour, refuse bad snapshot, reset after failed apply |
| 25–27 | Capture or clear navigation, then capture auth and renewed views |
| 28–30 | Reconcile dialogs, synchronize presentation, flush before encoding |
| 31–34 | Encode normal, forced whole, local whole or dialog-only frame |
| 35, 36 | Eager acknowledgement or deferred invocation before a dialog-only tail |
| 37–40 | Acknowledge via engine or dialog channel, apply commands, flush invokers |
| 41, 42 | Invalidate after UI refusal, then request engine refusal |
| 43, 44 | Copy the finished prefix, or resolve Rust's overflow policy on a sequence carry |

The facts loan has 13 u64 words. Settlement takes sequence, revision
and generation in the first three. A fresh revision supplies session,
revision, generation and whole in the first four. The next four are
root presence, pending tail, pending invokers and command support.
Status and detail follow. The final three hold snapshot session,
revision and generation. Detail reports entries after apply, changed
presentation after reconciliation and commands after acknowledgement.

Only a matching sequence, revision and generation can settle. Engine
denial preserves the live identity. A UI refusal invalidates before
contacting the engine. A local refusal queues a theme refresh.
A successful acknowledgement retires the loan before commands.
The helper returns the owned bytes even when acknowledgement fails.
After two bad snapshots the caller can still get a local whole.

## Host boundary

The adapter translates the public Rust enum, lends storage, performs
requested engine, scene, delta and feature operations, and propagates
Rust's configured overflow panic. K detects the carry and performs
wrapping arithmetic where allowed. No original flight method body
is installed. The engine and scene remain separate owners.

## Shared state in the joined package

[The provider installer](oracle/joined.py) composes text, motion,
colours, media, views, navigation, dialogs, delta and flight. Each
row below points to the shared API in [the release list](join.txt).
The owning group holds the backing loan. Flight borrows it or
dispatches the retirement request. An engine acknowledgement
is a separate operation from lending a frame.

| Session data | K operations at the boundary |
|---|---|
| Frame and last dialog tail | ah_buffer_view at offset zero, ah_buffer_begin on invalidation |
| Error | ah_message_write for engine and scene errors or the unsupported colour diagnostic |
| Roots | ah_flight_roots reads the actual directory with ah_index_get at key zero |
| Generations, children, quiet rows, gesture styles | ah_retained_update or ah_index_set by the writer, ah_index_reset on refusal |
| Entry and inert membership, covered roots | Distinct row directories cleared by ah_index_reset |
| Gesture, media, dialog and native view membership | ah_live_reset on the owner's node bank |
| Path flags | ah_path_reset alongside native view membership |
| Accent subscribers and ancestors | One ah_accent_reset clears both directions |
| Tier-2 sent faces | ah_face_reset discards both sent count and pending write |
| Open dialogs | ah_modal_view and ah_modal_publish in command order |
| Deferred invokers | ah_invoker_view and ah_invoker_detach before callbacks |
| Popped visits | ah_popped_publish after the engine reply or on an empty update, ah_popped_view during encoding |

In the isolated group check the reference session still exposes its
own Vec fields. Its one-row conversion and chunked visit publication
are excluded from the joined package. See [NOTES.md](NOTES.md)
for limits on shared prefixes.

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
EXACT3_PIN and RUST_TREE for the pinned trees and use the pinned Rust
toolchain. The lane environment supplies these except RUST_TREE,
which defaults to the lane's Rust copy. Run `./check.sh` here to
rebuild both targets, capture the reference, replay the committed
vectors, run bypass and mutation checks, compare product settings
and test the full package. It writes [evidence.json](evidence.json).
Run `./check.sh audit` to regenerate the sampled mutation receipts.
Use `./check.sh bench` for paired sequence timings. Results and
limitations are in [research.md](research.md).

The five release K sources total 282 lines. The table counts physical
lines of scaffolding separately. FlightState conversion in loan.rs is
also used by the adapter. Shared providers, the parent runner and
generated bindings are outside these counts.

| Scaffolding | Lines |
|---|---:|
| Rust adapter files | 317 |
| Rust observation, conversion and native tests under oracle/ including standalone conversion | 531 |
| Python under oracle/ excluding probes | 666 |
| Shell | 20 |
| K trace replay | 374 |
| Test-only K consumers and fixed cases | 461 |
| Test-only Rust comparison code in probes | 481 |
| Probe Python and JavaScript | 147 |
| K host input reproducers | 23 |

## Device test consumers

The group check builds these modules separately from join.txt.
No application process or adb command is started by a host comparison.

| Rust test helper | Test-only K entry | Data and lifetime |
|---|---|---|
| filter_pkg_event_line, has_pkg_content_event, required_event_checks | ah_flight_events | One borrowed UTF-8 log. Returns matching flags and API-level verdict. |
| parse_uiautomator_xml, parse_bounds, by_id, verify_outside_process_journey | ah_flight_tree | K writes decoded ranges, flags, signed bounds and one-based parents in a per-dump loan. The result packs the count above a stage verdict. |
| capture_framebuffer, sample_region, verify_home_beacon_visible, verify_active_route_paint | ah_flight_paint | Borrow the raw screenshot and rectangle. Return counts, ratio bits, readiness flags and first failure in eleven words. |

The comparison harness can run one consumer with
`python3 oracle/probes/run.py paint 500` or
`python3 oracle/probes/run.py assistive 500`. Set TMPDIR to a private
build directory and RUST_TREE to the original tree. Normal checks
verify the stored hashes. To refresh a changed consumer only, export
the K_PIN reported by the compiler and run
`python3 oracle/probes/sweep.py paint` or
`python3 oracle/probes/sweep.py assistive`. The full audit command
is for the coordinated freeze.
