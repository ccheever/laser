# Exact data seam

Experimental port at Exact3 fa6a2bcc. Run `./check.sh` in this directory with the toolchain environment sourced.
Run `./check.sh bench` for alternating release samples of preload name validation on the same manifest names.
Compare nanoseconds per batch after warmup and peak process RSS. Do not infer replacement parity.

## Current scope

This is a partial port. The table below records the destination of
every public item, including work that still runs in Rust. Each prefix
groups related operations. Several Rust methods can share one K entry point.
[Coverage](coverage.csv) names the implemented files.
[Evidence](evidence.json) lists executed replacements under
`rung3.replacements`. Every installed method must produce its required
successful ABI calls from [the per-method list](oracle/edges.tsv).
This includes calls from nested methods and from the bodies of lazy
iterators and callbacks. The trace associates each return with the active
methods on that thread. A table-size check alone never counts.
The four original named controls remain. The new
[per-method controls](oracle/controls.tsv) change K output for one
active method per process and repeat that experiment on a separate
Rust fallback build. See `rung3.result_controls` for the observed
differences, assertions and fallbacks refused. Private methods whose
callers were replaced get
additional tests in the temporary overlay.

See [the audit response](AUDIT-RESPONSE.md) for the failures reproduced,
the new tests and what the trace can establish. A partial row's highest
rung applies only to the operations attributed to K. The original crate
and its dependents remain necessary. Of the 28 files, 15 source files
are complete at rung 3, nine are partial at rung 3 and one is partial
at rung 2. All three test files are replayed at rung 3.

### DataSource and Store for contract/cli

Vendor [shared/data.lsrk](shared/data.lsrk) as described in
[EXPORTS.md](EXPORTS.md). A K session owns the authorized read snapshot,
source and argument bytes, dispatch state, observation counters and
answer slots. A named application operation produces the answer. The
consumer owns Plan encoding and type checking. The sibling caller tests
exercise the real module separately from the library adapter. They do
not establish integration into the CLI. The full checks collect 15
additional Rust cases, then compare the shared K caller on the three
test arms and Node. The K-only check uses the committed cases.

### DataSource and Store for semantics/difftest

Vendor [shared/state.lsrk](shared/state.lsrk) together with
[shared/data.lsrk](shared/data.lsrk). The runner retains source
declarations, grant text, a deterministic query transcript, STATE
entries, an ordered write journal and a checkpoint in K. Source calls
use the existing dispatch and completion tickets. App reads cannot see
the runner's slot bytes. [EXPORTS.md](EXPORTS.md) describes the lifetime
and tags. [The sibling caller](oracle/state_client.lsrk) exercises 81
stock vectors and two direct tests. Three additional tests exercise
capacity and publication in a separate copy. The consumer owns its
generator, canonical argument encoding, slot types and persistence limits.
These tests do not establish integration into semantics/difftest.

### Native session

The separate [native slots module](shared/native.lsrk) owns registration
IDs and a replaceable ordered table of cached bytes for one K session.
The caller chooses a named operation by ID. The Rust adapter still keeps
thread-safe slots, callbacks and a map. See [EXPORTS.md](EXPORTS.md)
for the contract and [the caller](oracle/slots_client.lsrk) for its tests.

### Reproduction

Source the toolchain environment. Set `LASER`, `LASER_LEAN_CHECK`,
`LASER_CACHE_DIR`, `CARGO_TARGET_DIR` and `RUST_TREE` to absolute paths.
The compiler identity is read from `K_PIN` or `LASER_PIN`. The Rust
version comes from `rustc --version` with `RUSTUP_TOOLCHAIN` set by the
environment. Without `RUST_TREE` the full check uses `EXACT3_BASE`.

Run `./check.sh k-only` to build both Wasm libraries and the native
hosted archive with no Rust sources. The default `./check.sh` runs
the entire comparison. It prints a unique working directory under
`CARGO_TARGET_DIR` at startup and the path of its fresh evidence.json
on success. It writes the generated vectors.txt there as well. Neither
command edits the checkout. The committed vectors were collected on
macOS. The Linux collector uses its native 108-byte sun_path capacity,
while macOS uses 104. Each collector asks its own Rust reference for
the results at and around that limit. Numeric results compare by bits
including signed zero, with NaN results matched by class. JSON output
and error messages compare byte for byte.

The seeded native generator compares a million rounds of field lookup,
duplicate keys, strings, numbers, Booleans, quoting, base64, auth URL
parts, origins, percent decoding, preload validation and HTTP mode
parsing against stock Rust. It stops at the first difference. A second seeded generator exercises the public stock and
overlay APIs for a million rounds each. It combines grant specifications,
origin and fixture forms, sessions, callbacks, encoded queries, socket
protocols, listener paths, binary input, canvas replies, templates and
JSON trees. It compares 1,000 blocks of 1,000 results by digest and
replays a differing block to print the first unequal input and result.
Fixed vectors cover deeper trees and the large-input probes time
duplicate detection, session parsing and grant validation.

The script uses Laser and Lean, Cargo and rustc, Python 3.9 or later,
clang, system ar and Node. It creates stock and integrated
workspaces under that directory, including independent
copies of the lock file and separate Cargo target directories. It runs Cargo metadata offline to prune unrelated
members before using offline locked builds. The integration workspace
copies the seam sources and replaces method bodies. The tests and
three dependents are unchanged. A generated bindings crate links the native
static archive. The driver verifies test text against the source copy.
After running the seam and logic ABI tests it relinks the vector collector
against the overlay and checks every record against the stock output.
A matching output still includes unreplaced Rust code. The next
stage runs the Caltrain data and plan analysis tests on the same
integrated workspace. Their counts appear in
`rung3.additional_dependents` in the evidence. The last stages run the result controls, the
standalone DataSource comparison, native slots and runner state.

The portable source order is in `order`. The hosted build appends
`order-native`. The internal library records are in `types.lsrk`.
The existing library build joins the sources for its single ABI and
removes the individual imports. The join rejects duplicate declarations
and unresolved prefixed calls. The separate CLI interface defines all
its public records in `shared/data.lsrk` and uses direct sibling imports.
The earlier non-base dependencies come from the integrated tree at
513a16a27. Every direct and nested base copy must match the newest
snapshot by content (007 for this run). Both library builds check
these copies against the repository's base inventory. Hosted replay runs
in native mode and under Node on wasm32.

The oracle has 6,598 lines of Rust, K, Python, shell and JavaScript at
its top level, with 1,644 more under adapter and a 29-line check script.
These totals exclude data, logs, bindings and generated batches. None
counts toward the port. The main mutation pass changes
one unique expression at a time and replays its dependent vectors on
the three arms. A compile failure fails the gate. The complete positive
suites run with all dependencies joined.

Run `./oracle/audit.sh` for the separate seeded kmutate audit, or give it
a module such as `store/socket` to run a single file. The default list covers every local implementation module.
The command copies the crate per fault and runs a focused join in that copy. It uses the
transitive callers and callees of the module, committed Rust vectors
and direct K tests for ABI boundaries. For modules under `shared/`
the audit runs the sibling callers against the copied modules. The
runner state audit first executes both Wasm replays. It runs the native
and Pilot comparisons on every edit that passes Wasm. A separate test copy lowers
the byte limit to exercise allocation refusals. The audit checks each survivor
against [the equivalence notes](mutation-survivors.tsv). See
[the sampled mutations](oracle/kmutate.tsv) and their
[compiler pins and input snapshots](oracle/sweeps.json). The
[compiler probes](repro/README.md) are outside both build orders.

### Live interfaces

| Area | K operations and ownership | What still crosses into Rust or the host |
|---|---|---|
| Requests | `seam_request_class` computes ordered, plain, effectful, held, native, auth and process bits. HTTP setters publish the checked preload name and prefetch bit. Upload messages include the event, NUL id and body. The body, ceiling, timeout and long-poll routines select failures. Protocol diagnostics use the native Plan string writer. `seam_request_reply` consumes the delivery state. | Request and response allocation, headers, message aggregation, callbacks, trait implementors and some static error strings. |
| Launch | K manages cached rows and text offsets, context registration, marker and URL checks, indexed secrets and template assembly. | Process lock, environment reads, opaque URL comparison, callback objects and the launch thread. |
| Auth | K selects environment fields, parses and validates sessions, queries and origins, selects callbacks and writes responses. | Reading named environment variables and binding fields to borrowed Rust views. |
| Wire values | `seam_fetch_template_write` consumes tagged events. `seam_lib_untyped` imports Plan values and releases them after writing. `seam_fetches_body` processes shared shape rows. `jv_project_source` projects successful responses. | Borrowing the plan and arguments, constructing the row and event loans, assembling request objects, header iteration and handling some invalid plans. Both native and Wasm use Plan and js/value arenas. |
| Graphics | `seam_canvas_draw`, `limits`, `reply`, `fetch`, `image`, `read` own formatting and parsing. `seam_canvas_capture_step` describes serialized job transitions. | Loans for geometry, settings and Plan values, capture job locks, weak lifetime tokens, recorder and image storage. |
| Grants and I/O | K scans ordered rows, requests validation, collects diagnostics, selects names, detects duplicates, normalizes and seals, admits origins and checks scope. K owns listener defaults, addresses and limits, local permission decisions, process request construction and clock actions. | Lent source lines, validator calls, path resolution, atomic primitives, connections, clock reads and delivery. |
| Store | `seam_store_step` owns a caller-backed transaction slab, byte frontier, slot offsets, undo and write logs. `seam_store_change` and `seam_store_read` select integrated actions. Presence and socket functions select occupancy, byte limits, stale tickets and failure. | The overlay applies actions to the existing Rust map. Snapshot lifetime, grant scopes, kept records, retained socket payloads, canonical projection and full checkpoint storage remain Rust. Socket operation staging, overload and presence snapshot decisions run in K. |
| Source | K selects native handler, sync key, cache action and target text. A standalone session also owns the slots and sync rows. K tracks retirement generations, wake transitions and lease actions. The adapter replaces both secret provider defaults. | Arc, Weak, Mutex, dynamic traits, actual publication and cancellation, cross-thread identity and callback release. |

All portable wire lengths and offsets use u32. Byte charges, timestamps
and tickets use u64. A caller supplies disjoint byte and metadata loans.
Only a successful result publishes the specified prefix. The u32
maximum denotes a missing span or exhausted destination where allowed
by the individual API. A trap discards unpublished work. The test
facade assumes bounded inputs and is unsuitable for production use.

## Interface and ownership plan

The table specifies destinations. See [coverage](coverage.csv) for implementation and evidence.
Each module maps to its filename with `.lsrk` and each family to the indicated prefix.
Methods follow their receiver. Fields and variants travel with that receiver.
Aliases in lib and request share the original binding. Text is validated UTF-8, indices
are u32, byte totals and tickets are u64. Calls borrow slices synchronously.
One owner commits a completed prefix. Expected errors carry a status, traps discard
unpublished work. A callback crosses as a request and completion with an identity.

| Rust module | Public items | K family | State owner and lifetime |
|---|---|---|---|
| auth | AUTH_URL, WEB_CALLBACK_PATH, Session, MESSAGE_CHARS, from_json, to_json, summary, summary_with, Url, parse, origin, query_pairs, decode, same, declared_fixture, session_grant_refusal, origin_admits, callbacks, carrier_callback, check_grants, loopback_callback, accept, one_code_or_error | `seam_auth_*` | Session owns decoded fields. URL views borrow text. Carrier supplies environment facts. |
| canvas | Geometry, Settings, Limits, WEB, native, DrawRequest, json, Drawn, DrawReply, from_seam | `seam_canvas_*` | Draw call borrows geometry, frame and values. Reply owns lists and diagnostics. |
| canvas_capture | ViewId, CANVAS_URL, MAX_PIXELS, MAX_PATH, DEFAULT_QUALITY, Encoding, new, lossy_quality, CapturedImage, CanvasCapture, captured, CaptureJob, CaptureState, weak, fail, snapshotted, complete, unmount, canvas_capture_pending, take_canvas_capture, capture_canvas, capture_canvas_as, from_fetch, path_refusal, media_type_of, refused, captured_image | `seam_canvas_capture_*` | Job owns pending result and mount identity. Snapshot claims it once, answer or retirement closes it. |
| encoding | base64, unbase64, untyped_json, value_json, num, Num, quote, field_str, field_num, field_bool, after_key, has_duplicate_top_level_key | `seam_encoding_*` | Caller lends input and output. Codec owns validation, scratch and published length. |
| failure | FailureCode, ALL, name, from_name, seam_error, of_kind, Failure, exposed_code, error | `seam_failure_*` | Failure owns code and text. Exposed name borrows the reason or static vocabulary. |
| fetch_template | encode, request_json, Part, expand, argument, graphql_error, pointer | `seam_fetch_template_*` | Expansion owns cursor and output prefix. Filler supplies bindings synchronously. |
| fetches | decode_source_reply, decode_reply_of, declared_request, request_of | `seam_fetches_*` | Builder owns request and failure until publication. Plan and arguments are borrowed. |
| grants | Grants, lines, secrets, presence, declared, with_declared, GrantsLink, validate, parse, parse_with, admitting, redacted, admitting_request, refusal, own, LAUNCH, launch_names, normalized_json, is_service_type, DEVELOPMENT, LOCAL_NETWORK | `seam_grants_*` | Parser owns ordered lines and errors. Original grant text stays with caller. |
| launch_env | value | `seam_launch_env_*` | Launch owns the read-once cache including misses. Host supplies environment reads. |
| lib | auth, canvas, canvas_capture, encoding, failure, fetch_template, fetches, grants, launch_env, listen, local_network, presence, process, request, retirement, secrets, source, store, upload, exact_canvas, Items, Str, Value | `seam_lib_*` | Public aliases retain their defining module's owner. |
| listen | LISTEN_STATUS, MAX_FIRST_LINE_TIMEOUT_MS, DEFAULT_LINE_BYTES, MAX_LINE_BYTES, DEFAULT_CONNECTIONS, MAX_CONNECTIONS, SUN_PATH, Listen, refusal, unix_path, grant_prefix, grant_refusal, under, admitting, EndReason, name, Standing, ConnectionView, ListenView, ListenReader | `seam_listen_*` | Listener owns limits and connection snapshots. Resolver supplies physical path. |
| local_network | CallOrigin, word, State, parse, launch, launch_once, prompts, fact, report, Reach, refusal, static_risk | `seam_local_network_*` | Launch owns permission and prompt state. Reach borrows the fact or substitutes a local one. |
| presence | Occupancy, word, from_word, locked, Policy, Presence | `seam_presence_*` | Occupancy is a value. Store owns marker bytes, policy comes from grants. |
| process | PROCESS_URL, ProcessOp, size, name, declared, WorkClock, advance, due, owed, process, is_process, KINDS, declared_name, summary | `seam_process_*` | Request owns body and flags. Host implements work clock operations. |
| request | MAX_HOST_WORK_BYTES, io_grants, Answer, stream, HttpScheduling, Request, LONG_POLL_REPLY, LongPoll, refusal, Retrying, RetryReader, MAX_BODY_FROM_BYTES, MAX_BODY_FROM_PATH, MAX_BODY_TO_BYTES, BODY_TO_HELD_BYTES, BODY_WRITTEN, MAX_TIMEOUT_MS, NATIVE_URL, native, auth, is_auth, is_native, has_effects, is_ordered, is_plain_http, get, socket, post_json, storage, capture_surface, restore_surface, check_surface_grant, header, independent_http, long_poll_refusal, long_poll, due, wake, cache, timeout, idle_timeout, held, is_held, body_from, body_from_refusal, body_to, body_to_refusal, ceiling_refusal, idle_timeout_refusal, timeout_refusal, listen, listen_refusal, continuation, SurfaceRequest, SurfaceOutcome, Response, body_written, Message, SocketOp, size, name, connection, SocketOrigin, words, SocketSend, Outcome, messages, summary, FailureKind, Placement, parse, Reply, new, boxed, notification, message, send, drop, Work, Dispatch, again_outcome, RequestClass, CompletionTiming, RequestOut, CacheMode, Redirect, Launch, LaunchContext, LaunchRequest, Preload, PreloadFillError, PreloadPart, PreloadWhen, secret_in_origin | `seam_request_*` | Request owns payloads. Reply consumes one delivery token on terminal send or drop. Handler owns callbacks. |
| request_http | Redirect, parse, name, CacheMode, prefetch, prefetch_refusal, preload, preload_refusal | `seam_request_http_*` | Request owns HTTP mode and preload text. Vocabulary names are static. |
| request_preload | LaunchContext, secret, set_secret, forget_secret, preload, fetch, Launch, LaunchFunction, new, LaunchRequest, PreloadPart, PreloadWhen, Preload, PreloadFillError, fill, secret_in_origin | `seam_request_preload_*` | Launch owns bindings. Fill owns candidate until origin and secret checks pass. |
| request_socket | protocols, protocols_refusal, check_protocols | `seam_request_socket_*` | Request owns ordered protocols. Validation borrows URL and names. |
| retirement | ModuleIdentity, ModuleInstance, instance, retire, failure, strong_count | `seam_retirement_*` | Identity publishes generations. Instance retains the first retirement failure until final release. |
| secrets | SharedSecrets, acquire, SecretWait, take, SecretLease, read, write, begin_effect, finish | `seam_secrets_*` | Broker owns acquisition. Wait transfers lease to caller, lease holder finishes effects. |
| source | Interrupt, new, trigger, PreloadWake, set, ask, Native, NativeSlots, SyncAnswers, Announce, NativeCall, NativeHandler, handler, host, host_call, hosted_call, sync, synced, hosted, on_changed, changed, BACKGROUND, BackgroundState, InFlight, Write, Overlaid, Target, text, mutation, SnapshotModule, DataSource, selects_timer_index, numbered_subscriptions, answers_accounts, header_secret, DataSourceWrapper, query, prepare_snapshot, take_storage_changed, note_storage_changed, set_document_owner, render_web, configure_storage, configure_secrets, continuation, host_continuation, placement, dispatch, release, discard, keeps_sent, module_delivery, background, background_landed, keep_sent, timer_before_reply, module_landed, background_state, take_logs, take_aborted, parse_tool, module_identity, abort_wake, activate, activate_for_validation, preload, when_preloaded, replacement, app_id, answer, parse, answer_for, parse_for, grants, launch, preloads, revision, bind, adopt, forgotten, overlay, interrupt, native, ready, canvas_surfaces, draw_2d, draw, canvases_retired, more_for, parse_fetch_for, DataError | `seam_source_*`, `SeamDataSource`, `seam_data_*`, `SeamNative`, `seam_native_*` | Source owns dispatch, native slots, wakes and subscriptions. Calls borrow plan, store and arguments. |
| store | Store, StoreWrite, StoreError, StoreCheckpoint, StoreChange, new, new_linked, module_mirror, granted, unparsed, with_grants, KEPT, KEPT_DATA_BYTES, MAX_KEPT_BYTES, KEPT_TOTAL_BYTES, STATE, runner_owned, kept, kept_lengths, keep, forget_kept, forget_unread_kept, opened_with_secrets, get, read, set, forget, check_exclusive, set_durable, forget_durable, names, refresh_snapshot, snapshot, take_writes, observe_external_read, observe_entropy, entropy_draws, observe_topic, stage_socket, stage_answer_socket, take_answer_sockets, set_socket_buffered, socket_buffered, set_clock_ms, clock_ms, staged_sockets, take_sockets, take_topics, announce_topic, take_announced, reads, revision, checkpoint, restore, copied_bytes, writes, project_canonical, StoreCanonicalSink, tag, count_item, u8, u64, bool, str, bytes, seed_kept, take_kept_writes, kept_entries, count_reads_into, Socket, SocketCall | `seam_store_*`, `SeamStore`, `seam_data_*` | Store owns values, undo, scopes, reads, revision and write queues. Checkpoint identifies the rollback point. |
| store/presence | PRESENCE, presence_of, presence_names, occupancy, presence_capable, set_presence_capable, has, locked, adopt_occupancy, call_snapshot, opened_locked, take_locked_read | `seam_store_presence_*` | Store owns occupancy, capability and locked-read latch. Broker receives locked writes. |
| store/socket | Socket, SocketCall, new, resource, ticket, send_text, send_binary, close, send, is_open, buffered_amount, socket, socket_call, set_socket_call, end_socket_call, socket_overload, note_socket_overload, set_socket_open, socket_open | `seam_store_socket_*` | Store owns open tickets, staged bytes and overload. Handle borrows one resource generation. |
| upload | UPLOAD_PROGRESS, UPLOAD_SENDING, upload_progress, upload_progress_refusal, upload_start, upload_started, sent | `seam_upload_*` | Request owns progress flag. Message owns event, sentinel and encoded counters. |
