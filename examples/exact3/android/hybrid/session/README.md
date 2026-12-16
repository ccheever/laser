# Session

The session asks K to select boot options, report missing Android
features, validate the bytecode carrier, gate input against a
borrowed scene row, drain engine verdicts and publish dark-mode
changes. A caller lends one numeric record per decision. Engine
calls, owned payloads and native platform handles remain with the
session. No pointer crosses a turn.

`ah_session_admit` borrows plan binding words and capability facts.
Each binding has its kind in the high half and its ID in the low
half. The unchanged core-link predicates find scheme and accent
bindings. The plan reader still supplies the semantic colour flag.
K returns the refusal length in bytes, zero for success or all ones
for short space.

`ah_session_target` borrows the scene header and the requested
node in the scene reader's eight-word format, plus effect, inherited
inert and submit information. The scene reader resolves ordinary
input. Rust supplies native chrome exceptions until the full scene
reader has those side tables.

`ah_session_route` returns the next engine action or final result.
The session retains its loader, transport, engine and snapshot.
Input payloads are opaque to the route selector.

## Records and actions

The admission tag distinguishes colour support, bytecode carrier
selection and missing platform features. For colour the first three
words are dynamic support, scope support and a semantic-role flag.
For bytecode they are carrier support, plan requirement and a value
of 0 for absent, 1 for empty or 2 for supplied. The high bit alone
requests opening the supplied bytecode. The underlying engine
decodes it and supplies corruption details. The platform check takes
supported and used masks plus one reserved word. Bits in order are
images, video, dialogs, vectors, layout motion, transforms, links,
native views and local calls. The current adapter uses this mask for
layout motion. Disabled native product variants still need a separate
build. The private checks cover the remaining mask order.

The route call takes five words. Unused words are zero.

| Operation | Input | Result |
|---|---|---|
| 1 | dark, pending, roots present, negative control, requested dark | dark, pending, changed in bits 0 through 2 |
| 2 | previous and current verdict | next verdict and bit 8 to stop draining |
| 3 | open dialog count, pending open, engine show | Back allowed |
| 4 | dialog gate, visit required, top present, top, expected | Back allowed for this visit |
| 5 | input kind, post verdict | stop, run once or drain |
| 6 | input kind, engine verdict, local support | success and loader or activation action |
| 7 | field hints present, secure | secure at capture |
| 8 | native, nonzero insets, kept present, length | resize and open-kept bits |
| 9 | last dialog time, requested time | nondecreasing dialog time |
| 10 | first tab, guards, native, native views | install button sizing, symbols, tab policy, guards, fields and receivers |

The adapter uses the pinned model's Verdict::ALL order. It retains
raw strings and transports. No JSON or bytecode parsing is claimed.

The K implementation has 111 lines. The 164-line replay uses a
2,048-word fixture buffer. This bounds only the packed fixtures.
The native input accepts slices. Adapter forwarding uses 28 Rust
lines plus 103 shared loan lines. Instrumentation and the generator
use another 129 Rust lines. Setup and replacement use 216 Python
lines. The launcher has ten shell lines. Vendor files and generated
bindings are separate.

Run `./session/check.sh` for the capture, differential comparison,
replacement and mutation review. Add `audit` for fresh edits or
`bench` for the three timing arms. All 255
distinct observations matched in the three native and Pilot paths
and in Wasm. One million generated target decisions matched Rust.
All ten bypasses and 18 directed edits were refused. There were
85 refusals in 86 mechanical edits. The remaining edit returns an
equal timestamp in the tie case. See [evidence.json](evidence.json).

## Session group interface and ownership

The group covers the five paths in [coverage.csv](coverage.csv).
The table maps the interface before widening the port. Planned entries
carry no coverage until exercised. The other group directories own the
listed re-exports. Their checks establish their individual coverage.

| Rust item | K counterpart or planned boundary | Owner and lifetime |
|---|---|---|
| core_engine::CoreEngine, ActiveEngine, LINKS | opaque engine loan, product link input | exact-core-engine owns typed engine and capabilities, exact-core-plan owns build selection |
| check_colour_boot_admission, refuse_unlinked_images, refuse_unlinked_video, refuse_unlinked_dialogs, refuse_unlinked_native_views | ah_core_engine_check_colour_boot_admission, ah_session_admit, planned ah_core_engine_boot | K selects first refusal. The plan provider lends projected tables for one boot |
| core_engine::boot, boot_with_plan, from_plan, boot_in_app | planned ah_core_engine_boot, ah_session_route 10 | K orders checks and installs. Provider owns plan decode, engine allocation, app reference and wake callback |
| open_ibc_carrier, refuse_unlinked_ibc | ah_session_admit 2 | K admits bytes. The engine opens the carrier and the session retains it |
| pump_loader_with_ibex, Session::pump_loader | planned ah_lib_pump_loader | K owns round count, pending effect, progress and trailing pump. Loader, transport and carrier are separate providers |
| Session, from_engine, engine_mut | AhSession, shared stores and engine loan | Window retains the session. Session owns shown identity, loader, transport, snapshot and feature leases. Flight settles frozen bytes before release |
| boot, boot_with_kept, boot_with_kept_and_ibc, finish_boot | ah_session_admit, ah_session_route 8, planned ah_lib_boot_with_kept_and_ibc | Session consumes optional carrier, borrows kept bytes until open and publishes only after boot |
| last_error, snapshot, roots | ah_message_view, scene reader, ah_index_get | Borrow published diagnostic, provider snapshot and ordered roots until next mutation |
| set_dark | ah_lib_set_dark | Session owns the dark bit, flight consumes pending refresh |
| take_http_requests, take_aborted_http | effects packet and ah_cancel_take loans | Transport transfers each prefix once |
| take_kept, field_edit_queued, back_top_visit, viewport_cover, take_surface_message | direct engine loans | Engine transfers kept bytes and messages once and owns the three queries |
| complete_http, fail_http, fail_http_with | effects retirement, ah_session_route 6 kind 9 | Transport retires each ID once. Loader consumes its response or failure |
| press, text, text_with_capture, submit | ah_session_target, ah_session_route 5–7 | Snapshot lends the captured target and hints. Engine consumes posted input, activation belongs to effects |
| native_event, scroll, drain_engine | ah_session_route 2, 5, 6 | Scene decodes event kind. Session retains last non-idle verdict, scroll runs once |
| back, back_if_visit, no_open_dialogs | ah_session_route 3–6 | Dialog host lends stack and pending state. Engine owns top visit and dispatch verdict |
| resize, set_surface_record | ah_session_route 6 kinds 7 and 8 | Engine owns geometry and surface bytes |
| quiet_interval | planned ah_lib_quiet_interval | Engine lends endpoints, session projects f32 |
| BODY_CEILING, MAX_SCENE_DEPTH, NODE_WIRE_FLAGS_MASK, AX_VALUE_TAIL_MAGIC, AX_VALUE_MAX | planned AH_LIB_ constants of the same names | Immutable K limits |
| FLAG_AX_SELECTED, FLAG_AX_CHECKED, FLAG_AX_PRESSED, FLAG_AX_EXPANDED, FLAG_AX_HIDDEN, FLAG_COVERED, FLAG_DIALOG_ROOT, FLAG_AX_LIVE_POLITE, FLAG_AX_LIVE_ASSERTIVE, FLAG_AX_LIVE_OFF, FLAG_AX_INVALID, FLAG_AX_VALUED, FLAG_AX_COLLAPSED | planned AH_LIB_ constants of the same names | Immutable wire bits consumed by delta |
| wire_role, FlightState, AndroidMeasure, FixedMeasure, CachedMeasure, ScheduledDeadline, WakeOutcome, QueueTransport, PendingHttp | ah_delta_wire_role, AhFlightState, text measurement loans, AhScheduledDeadline, AhWakeOutcome, effects transport and packet stores | delta, flight, text and effects groups |
| decode_http_headers, encode_http_headers, encode_http_requests, failure_kind_from_wire, launch_requests, launch_urls, preload_stands_in | corresponding ah_http_ exports | effects owns codecs and launch projections |
| modules deadlines, http, dialogs, dynamic_colours, entries_delta, fields, flight, gestures, native_views, symbols, tier2_text, transforms, vectors, video, window | respective group releases in ../GROUPS.tsv | Each module owns its private state and cancellation |

No replacement of the deployed Rust code is proposed. The benchmark
compares a live button target across Rust, prepacked K and the full
loan path. Compare paired elapsed times after warm-up, retain the
raw ratios and require an upper uncertainty bound below one on the
integrated path for a win. A tie or an incomplete workload retains Rust.
