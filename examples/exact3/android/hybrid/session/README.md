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
native views and local calls. The non-product adapter supplies the provider
predicates. K checks images through links, then colour, then native
views and local packages. The product image remains outside this run.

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

## Pump lifetime

The session retains eight u64 words. In order they hold session ID,
snapshot generation, monotonically increasing ticket, outstanding
operation, completed rounds, build and carrier flags, time and first
failure. Zero-initialize once. The four-word start loan holds session,
generation, flags and time. The seven-word completion carries session,
generation, ticket, operation, status, verdict count and fence bit.
No reply may enter another session or outlive its ticket. Zero means
done. One requests a larger header and gives the byte size in the
upper word. Two reports invalid input or provider error, three rejects
a stale reply, four requests the next operation and five reports
cancellation after retirement. Failure and cancellation still ask
for retirement exactly once.

| Operation | Host effect |
|---|---|
| 1 | Synchronize the auth fence |
| 2 | Pump the loader with the captured time |
| 3 | Drive released Ibex calls and return count and fence bit |
| 4 | Drain the mixed queue through the local-call owner |
| 5 | Forget recorded turns |

## Retained storage

The isolated adapter supplies ten independent banks. Four node sets
keep scrollable, entry, inert and cover membership. The others keep
roots, generations, child lists, quiet intervals, UTF-8 labels and
popped visits. K chooses ranks, insertion, growth, removal, reset
and committed lengths. Each child list can be present and empty.
A generation of zero is present. Roots and visits keep their order.
The host resizes initialized storage and borrows views until refresh.

The aggregate binds the shared providers already installed by the
other groups. [NOTES.md](NOTES.md) maps each to its owner. The
disposable JNI callers use ah_handle_dispatch on opaque bits before
accessing a session. Only the host may dereference a handle.

## Paragraph measurement

Boot passes the text group's CachedMeasure into the engine. Each
measurement has its own six-word continuation, even when Android
reenters measurement from a callback. The K cache looks up the key,
requests metrics on a miss, then uses the current byte end after the
callback to reserve space and publish the result. The adapter releases
its cache borrow before invoking Android. The same provider source
is used for the standalone and aggregate checks.

## Reproduction

Source the lane environment and run `./check.sh` here. For an
independent checkout set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, RUST_TREE, K_PIN, EXACT3_PIN and the pinned Rust
toolchain. Run `./check.sh replay` for the committed vectors without
Rust, `./check.sh sweep` to sweep changed K files, `./check.sh audit`
for both the sweep and full checks, or `./check.sh bench` for raw
paired pump, target and membership samples. The replay buffers are fixture limits
of 2,048 words for colour and 4,096 for projected plans. The runtime
operates on slices. The receipt is [evidence.json](evidence.json).

## Session group interface and ownership

The group covers the five paths in [coverage.csv](coverage.csv).
The other group directories own the
listed re-exports. Their checks establish their individual coverage.

| Rust item | K counterpart or boundary | Owner and lifetime |
|---|---|---|
| core_engine::CoreEngine, ActiveEngine, LINKS | opaque engine loan, product link input | exact-core-engine owns typed engine and capabilities, exact-core-plan owns build selection |
| check_colour_boot_admission, refuse_unlinked_images, refuse_unlinked_video, refuse_unlinked_dialogs, refuse_unlinked_native_views | ah_core_engine_check_colour_boot_admission, ah_session_admit, ah_core_engine_boot | K selects first refusal. The plan provider lends projected tables for one boot |
| core_engine::boot, boot_with_plan, from_plan, boot_in_app | ah_core_engine_boot, ah_session_route 10 | K orders checks and installs. Provider owns plan decode, engine allocation, app reference and wake callback |
| open_ibc_carrier, refuse_unlinked_ibc | ah_session_admit 2 | K admits bytes. The engine opens the carrier and the session retains it |
| pump_loader_with_ibex, Session::pump_loader | ah_lib_pump_loader | K owns round count, pending effect, progress and trailing pump. Loader, transport and carrier are separate providers |
| Session, from_engine, engine_mut | AhSession contract, shared stores and Rust engine loan | Window retains the session. Session owns shown identity, loader, transport, snapshot and feature leases. Flight settles frozen bytes before release |
| boot, boot_with_kept, boot_with_kept_and_ibc, finish_boot | ah_session_admit, ah_session_route 8, ah_lib_boot_with_kept_and_ibc | Session consumes optional carrier, borrows kept bytes until open and publishes only after boot |
| last_error, snapshot, roots | ah_message_view, scene reader, ah_index_get | Borrow published diagnostic, provider snapshot and ordered roots until next mutation |
| set_dark | ah_session_route 1 | Session owns the dark bit, flight consumes pending refresh |
| take_http_requests, take_aborted_http | effects packet and ah_cancel_take loans | Transport transfers each prefix once |
| take_kept, field_edit_queued, back_top_visit, viewport_cover, take_surface_message | direct engine loans | Engine transfers kept bytes and messages once and owns the three queries |
| complete_http, fail_http, fail_http_with | effects retirement, ah_session_route 6 kind 9 | Transport retires each ID once. Loader consumes its response or failure |
| press, text, text_with_capture, submit | ah_session_target, ah_session_route 5–7 | Snapshot lends the captured target and hints. Engine consumes posted input, activation belongs to effects |
| native_event, scroll, drain_engine | ah_session_route 2, 5, 6 | Scene decodes event kind. Session retains last non-idle verdict, scroll runs once |
| back, back_if_visit, no_open_dialogs | ah_session_route 3–6 | Dialog host lends stack and pending state. Engine owns top visit and dispatch verdict |
| resize, set_surface_record | ah_session_route 6 kinds 7 and 8 | Engine owns geometry and surface bytes |
| quiet_interval | ah_lib_quiet_interval | Engine lends endpoints, session projects f32 |
| BODY_CEILING, MAX_SCENE_DEPTH, NODE_WIRE_FLAGS_MASK, AX_VALUE_TAIL_MAGIC, AX_VALUE_MAX | AH_LIB_ constants of the same names | Immutable K limits |
| FLAG_AX_SELECTED, FLAG_AX_CHECKED, FLAG_AX_PRESSED, FLAG_AX_EXPANDED, FLAG_AX_HIDDEN, FLAG_COVERED, FLAG_DIALOG_ROOT, FLAG_AX_LIVE_POLITE, FLAG_AX_LIVE_ASSERTIVE, FLAG_AX_LIVE_OFF, FLAG_AX_INVALID, FLAG_AX_VALUED, FLAG_AX_COLLAPSED | AH_LIB_ constants of the same names | Immutable wire bits consumed by delta |
| wire_role, FlightState, AndroidMeasure, FixedMeasure, CachedMeasure, ScheduledDeadline, WakeOutcome, QueueTransport, PendingHttp | ah_delta_wire_role, AhFlightState, text measurement loans, AhScheduledDeadline, AhWakeOutcome, effects transport and packet stores | delta, flight, text and effects groups |
| decode_http_headers, encode_http_headers, encode_http_requests, failure_kind_from_wire, launch_requests, launch_urls, preload_stands_in | corresponding ah_http_ exports | effects owns codecs and launch projections |
| modules deadlines, http, dialogs, dynamic_colours, entries_delta, fields, flight, gestures, native_views, symbols, tier2_text, transforms, vectors, video, window | respective group releases in ../GROUPS.tsv | Each module owns its private state and cancellation |

No replacement of the deployed Rust code is proposed. The target benchmark
compares a live button target across Rust, prepacked K and the full
loan path. Compare paired elapsed times after warm-up, retain the
raw ratios and require an upper uncertainty bound below one on the
integrated path for a win. A tie or an incomplete workload retains Rust.

## What the counts cover

The two source rows are partial on rung 2. The three test rows stay
partial on rung 0. A successful Cargo case may inspect Kotlin, a build
script or a sibling engine without calling the Android session. The pin
has no Cargo consumer of exact-android. Neither the direct test run nor
the joined run supplies dependent evidence.

The group contributes 336 lines of release K across boot, input,
pump and sets. The following scaffolding is excluded from that count. Counts
are physical lines including comments and blanks.

| File set | Lines |
|---|---:|
| oracle/adapter/*.rs | 361 |
| oracle/*.rs outside adapter, including harnesses and probes | 829 |
| oracle/*lsrk replay and focused tests | 464 |
| oracle/*.py including installation templates | 1110 |
| check.sh | 19 |
| Lead's shared/oracle/{rows,retained}.rs | 68 |
| Lead's shared/oracle/diagnostic.rs in the joined run | 42 |
| Lead's oracle/trace.rs and oracle/adapter/build.rs | 35 |

These counts exclude generated bindings, the common parent driver,
the sibling adapters, vendor files, test data and receipts. The Python
templates replace code only in a disposable Cargo package. The driver
checks each assigned test file against its original bytes. Capture
records individual operations, deduplicates identical records and keeps
the ordered trace for each scripted pump. The positive run and the
joined run execute the original tests. The generated target, fixed
measurement and paragraph key comparisons run only during capture.

For a narrower rerun use `./check.sh variants` for the Ibex, plain
and image-disabled cases or `./check.sh joined` for the full hostless
suite with the complete GROUPS.tsv release graph. The joined check also runs all
three assigned test targets with Tier 2 enabled and requires the Shop
glyph test by name. In the image-disabled case
`oracle/no_images.py` strips the presenter flag for the Android
library and apps test while leaving the engine build unchanged.
The harness requires the conditional Shop test to run by name.


## Reading the receipt

The shared models run a million generated trials each on the joined
archive. Every export those models exercise has two negative runs.
One skips dispatch and returns a default. The other corrupts the
native answer. The isolated controls compare fixed, correct answers
with native dispatch disabled. A dispatch counter must detect the
omission. These are synthetic tests. The activity logs separately
report calls made on the named threads of the original suites and
any extra adapter tests. They cover selected exports, so a missing
log entry alone cannot show that no K ran on another thread.

Only sets and input changed in this pass. Their focused receipts bind
the current vectors, test source, compiler and runner. The retained
boot and pump samples still bind their K and replay inputs. Their
historical metadata lists two superseded host integration scripts.
Those scripts assemble Android adapters and never execute a mutation
replay. The samples for boot and pump were not rerun.


The two engine boundary examples use CeHostInputs and CeEngine from
the core-engine provider. Copy vendor/engine/core-engine/types.lsrk
beside the example in scratch and run laser check on the example.
The rejection illustrates where an integer key needs a provider.
The examples are excluded from the release manifest.
