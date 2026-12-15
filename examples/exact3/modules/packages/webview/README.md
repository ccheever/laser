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

## Coverage and platform scope

The table above and coverage.csv cover the five Rust files assigned
to this lane. The Swift, Kotlin and JavaScript host code that runs the
platform WebViews is outside both tables. The tests inspect those files
as inputs. They do not execute a browser or a mobile WebView.

The three complete source rows cover WebView behavior. Rust owns
the serde wire forms of seven public types in the adapter. Matching
serialized values for these types gives no independent evidence about K.

| Rust source | Types whose Serialize and Deserialize implementations remain in Rust |
|---|---|
| artifact_jail.rs | SheetDetent |
| lib.rs | PartitionKey, PartitionKind, WebViewHandle, DelegatedPermission, IsolatedMessage |
| native.rs | NavigationPolicy |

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
The OS owns directories, file types and the root path.

## Verification

Run from this directory with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR
and CARGO_TARGET_DIR set. The full check and benchmark take RUST_TREE
and RUSTUP_TOOLCHAIN=1.100.1. Use absolute paths in the environment so
the copies under the build directory use the same tools. The runner reads
K_PIN (or LASER_PIN) and EXACT3_PIN. When a pin is absent it uses git
rev-parse at the binary or source tree, then falls back to the KPORT
pin files. Evidence records the compiler executable hash and the
output of rustc --version.

All generated files below go under `$CARGO_TARGET_DIR/wv`. The files
in this checkout are recorded results. Validation leaves them unchanged.
Each command needs its own build directory if run concurrently with
another copy of the same command.

* `./check.sh` compares fresh answers from the original Rust package
  against `oracle/vectors.txt` before testing. It runs optimized native,
  ASan/UBSan and Pilot, checks targeted mutations, verifies native64 and
  wasm32 with Lean and executes Wasm in Node. For the integration replay
  a generated binding logs each native call after it returns. The harness
  requires a call to every exported WebView binding. K calls the private
  wv_css helper from wv_style. The runner restores the generated bindings
  without tracing for both Cargo suites. The copied crate uses all three
  adapter modules in place of the original implementations. The runner
  records commands, counts, pins, hashes and observed entry points in
  `evidence.json`.
* `env -u RUST_TREE ./check.sh k` uses only the K sources, committed
  answers and private K tests. The Rust toolchain can supply the Wasm
  linker if wasm-ld is absent. Output goes to `standalone/evidence.json`.
* `./check.sh bench` times seven alternating pairs of 100,000 batches
  of four iOS resource decisions per arm. It writes `timing/baseline.json`.
  Peak RSS comes from GNU time on Linux and BSD time on macOS. Both
  report fields are in bytes after conversion. TIME_BIN can name the tool.
* `./check.sh survey` runs kmutate from PATH with seed 1 and up to 40
  edits per local K file. Each isolated copy replays the committed
  answers and private tests in a Lean-checked native development build.
  The survivor set must match the kmutate rows of `mutation-survivors.tsv`.
  The audit row records a separate equivalent comparison. Per-file tables
  and `survey.json` are under `survey/`. WV_SHELL_ENV optionally names a
  shell environment file for child shells.

Float results are compared bit for bit, including signed zero, except
that any NaN matches a NaN regardless of sign and payload. The sheet
tests use adjacent f32 bit patterns around 100, 48 and the computed
resize cap. The full check also regenerates the schema escape table
from the pinned Rust toolchain and checks it against the vendored K.

The harness and check.sh total 2,169 lines (Rust, Python, JS, private K
and shell). The three Rust adapter modules add 1,361 lines. These counts
exclude generated bindings, vendored helpers, mutation data, recorded
vectors and reports. The ten local implementation files total 948 lines
of K. Only original Rust lines count toward coverage.

The adapter retains Rust types, constants, trait signatures and derives.
Rust projects typed values into frames, including compact JSON supplied
by serde_json. K scans and edits the projected JSON. Pass previously
published state, complete typed frames and disjoint output space.
The frame format reserves u32::MAX. K checks requested loan sizes before
allocation and the generated ABI checks incoming slice lengths. The
signed Android result reserves a bit for errors, limiting a nonce to
2,147,483,623 bytes. Private tests check these boundaries via scalar
counts without allocating gigabytes. Rebuilding a session can copy its
entire image on one update. Borrowed Rust projections and the old image
can coexist with the new image. Rust allocator exhaustion is outside the
retry contract.
