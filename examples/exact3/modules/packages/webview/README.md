# exact-pkg-webview

Experimental portable interface for Exact3 modules/packages/webview. The
Rust spelling on the left includes the public fields of each value. The
prefix of each function on the right is `wv_`. Lengths and positions are
u32, identities and clocks u64. Text uses UTF-8 byte slices. The caller
lends space. K chooses slots, writes, commits and retires records. A short
output is unpublished and retryable. A trap discards the invocation.

| Rust item | K counterpart and owner |
|---|---|
| PACKAGE_ID, GRANT_ATTACH, GRANT_ADMIN, WEB_PARTITIONED_REFUSAL, native::WEB_PARTITION_ADMIN_REFUSAL | constants and schema ROM owned by K |
| ANDROID_EMBED_SOURCES, ANDROID_PARTITIONED_SOURCES, IOS_EMBED_SOURCES, IOS_PARTITIONED_SOURCES | ordered path pairs in schema ROM |
| schema | schema copies the complete ModuleSchema wire value to the recipient |
| PartitionKey {app_id, partition_id}, PartitionKind {Persistent, Ephemeral {session_id, ephemeral_id}} | store and mount consume paired text or session-local serial |
| WebViewHandle {session_id,generation,view_id}, DelegatedPermission {Camera,Microphone,Geolocation,ProtectedMediaId} | session checks all three words, view owns permission bits in declaration order |
| IsolatedMessage {origin,channel,payload} | update appends framed bytes to the view inbox |
| WebViewError | store, session, navigate return refusal codes with offending values or spans, host supplies OS text |
| PartitionStore::new, ensure_persistent_for_attach, list_partitions, clear_partition_data, delete_partition | store and io issue relative path and ordered filesystem requests, names orders results. Host holds opaque root and OS handles |
| WebViewSession::new, attach_persistent, create_ephemeral | init and mount own counters, partition associations and view publication after attach completion |
| set_current_origin, post_isolated_message, set_zoom, delegate_permission | session and update select the view, edit origin, append messages, clamp zoom and union permissions |
| live_count, partition_of, messages, destroy | info, session and destroy select borrowed projections and release live rows |
| WebViewReducer::initial_state, step (L1Reducer) | initial and reduce own session and durable edits and ordered replies |
| native::NavigationPolicy {allowed_origins,allow_https_only}::origins, validate_url | names and navigate normalize, check policy and return origin or diagnosis |
| native::NativeWebViewHost::new, session_id, generation, is_destroyed, live_count, store | init, session and host gate share the session image and root capability |
| mount_persistent, mount_ephemeral, navigate, current_url, post_isolated_message, messages, clear_partition_on_sign_out, destroy | host, navigate, session, store. The same view owns URL, policy and committed origin |
| native::DoorCallOutcome {Settled,Queued}, Woken | door actions and FIFO of request and lease pairs. ModuleDoor owns admissions and leases |
| call_through_door, settle_through_door, drain_woken, take_resumed, cancel_queued, destroy_through_door | door, queue and wake own operation dispatch, pending arguments, cancellation order, forwarding and resumed publication. Host performs requested calls on the supplied door |
| artifact_jail::MAX_ARTIFACT_EVENT_BYTES, MAX_VIEWPORT_HEIGHT_FRACTION, MIN_RESIZE_INTERVAL_MS, MAX_EVENTS_PER_WINDOW, ARTIFACT_SANDBOX_CSP, IOS_WK_BLOCK_ALL_RULE_LIST_JSON | K constants, settings and bridge limits |
| SheetDetent {Medium,Large}, ArtifactJailError | sheet tags and jail result codes with payload projections |
| WebIframeJailConfig {parent_origin,sandbox_origin,sandbox_attr,referrer_policy,allow_attr,csp}::hardened, validate, verify_post_message | defaults, iframe and source check mutable public parameters on each call |
| IosWkWebViewJail {non_persistent_data_store,base_url_is_nil,injected_meta_csp,content_rule_list_json,js_can_open_windows,allows_link_preview,inline_media_enabled,quarantined}::hardened, decide_policy_for_navigation, allow_subresource, verify_script_message, on_web_content_process_terminated | defaults and ios own settings and the quarantine transition |
| AndroidWebViewJail {synthetic_origin,document_url,renderer_priority_bound,allow_file_access,allow_content_access,dom_storage_enabled,database_enabled,geolocation_enabled,support_multiple_windows,javascript_interface_count,web_message_allowed_origins,quarantined}::hardened, validate_settings, should_intercept_request, should_override_url_loading, verify_web_message_origin, on_render_process_gone | android, settings and intercept own synthetic identity, checks and crash state |
| ArtifactSessionController {allowed_actions,active_sheet_artifact_id,active_detent,viewport_height_px,last_resize_ms,clamped_height_px,events_in_window,forma_vars,attribution_label}::new, live_in_row_webviews, attempt_mount_in_chat_row, open_detent_sheet, dismiss_sheet | sheet and sheet_id own defaults, detent, reset and dismissal. Public fields are caller-editable between calls |
| inject_forma_css_var, handle_resize_request, receive_widget_event | css, style, resize and event decide admission and commit updates only on success |

## The host boundary

Each session has one private image. The header holds identity, counters,
destroyed and Web flags. The app frame precedes the live view frames.
A view holds its serial, zoom, permission bits, partition key, origin,
navigation policy, current URL and ordered message triples. K validates
handles against the header before addressing a frame. Publication replaces
the prior image. An unsuccessful mount or update retains it. Destroy
retires all views but leaves pending door arguments for their cancellation
or error settlement. The door driver stores three separate K row sequences
for queued calls, pending wakes and resumed results.

Rust lends byte buffers and drops them, projects Rust public values,
retains borrowed return values until mutation, and converts typed
ModuleSchema, Json and DoorError values at the ABI. Rust debug formatting
of an external DoorError remains part of the ModuleDoor boundary. The
adapter executes the filesystem requests and calls the supplied ModuleDoor.
The public writable jail fields are loans on every method call. K rebuilds
the sorted CSS map, computes event credit and produces each new sheet state.
The OS owns directories, file types and the root path. This experiment
does not replace a Swift, Kotlin or browser implementation.

## Verification

Run in this directory with the lane environment sourced. For a standalone
checkout set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and
RUST_TREE. Supply the exact compiler and reference revisions in LASER_PIN
and EXACT3_PIN or supply KPORT with compiler-pin and exact3-pin files.
Use the reference toolchain 1.100.1. All writes to the copied workspace
and compiler output go under CARGO_TARGET_DIR or LASER_CACHE_DIR.

* `./check.sh` rebuilds K, harvests and replays Rust vectors, runs the
  three Laser arms, checks each targeted mutation against its named
  vector, verifies both targets with Lean, executes the Wasm tests in Node
  and tests both Cargo packages. It writes `evidence.json`. The scratch
  copy contains all three adapter modules instead of their originals.
  The original test sources stay byte-identical.
* `./check.sh bench` samples four iOS resource decisions per batch using
  optimized builds. Seven alternating pairs record elapsed nanoseconds
  and peak process RSS in `oracle/baseline.json` on Linux.
* `./check.sh survey` runs the slower separate kmutate survey with seed
  1, up to 40 edits per local source, in scratch. It requires kmutate on
  PATH. Each single edit runs the committed vectors and private checks
  in a Lean-checked native development build. The command checks any
  survivors against `mutation-survivors.tsv` and records counts in
  `oracle/survey.json`.

Scaffolding totals 1,826 lines in check.sh and the oracle harness
(Rust, Python, JS and private K), plus 1,343 lines in the three Rust
adapter modules. These figures exclude generated bindings, vendored
helpers, mutation data, recorded vectors and reports. The ten local
implementation files total 933 lines of K.

The adapter retains the original Rust types, constants, trait signatures
and derives. Rust projects typed values into frames, including compact
JSON supplied by serde_json. The compact scanner and edits belong to K.
Only pass state previously published by K, complete typed frames and
nonaliasing output space. Sessions and individual buffers must fit u32.
Rebuilding a session can copy its entire image on one update. Borrowed
Rust projections and the old image can coexist with the new image.
Storage exhaustion in the Rust allocator is outside the K retry contract.
