# Apple inputs in Laser K

This experimental port is **partial**. [Coverage](coverage.csv) reports
file status. [Evidence](evidence.json) separates compiler results, differential
tests and mixed execution. None of these checks establishes full archive parity.

## Evidence boundaries

Three source modules are complete at rung 3. The 16 cases in worker_tests.rs
are replayed at rung 3. Four more source files have integrated evidence
only for the subsets named in coverage.csv. The module projection has
rung 2 evidence. Eight rows have no rung credit. The mixed run
matched 34 enabled input and 14 enabled dependent tests. Two ignored
tests in each remain ignored. Of those passing, 32 input and 13 dependent
test threads reached K directly. The worker thread is tracked separately.
`oracle/required-calls` lists the observed input ABI family. The gate
rejects a missing call family, a missing expected test thread, or a
leeway test that passes with the K result forcibly refused. The worker
may coalesce the tap and timer. Both builds therefore compare six
deadline identities against stock Rust in a separate executable, and
require the ai_same_arm trace there. That log adds no test-thread credit.

The evidence fields `runtime_exports` and `outside_integration` group local
public K functions by file. The former requires a call in the ordinary
mixed runs or the separately linked token check. The latter earns no
integration credit. A public entry with only a K-side check stays at rung
1. The mixed tests still use Rust for the resources listed in coverage.csv.

## Current boundary

The first library joins the sequence in `order` with the state entries.
The shared AiRow and AppleIdentifier definitions and the sorted map
provider compile as separate modules. Its exports
compute timer leeway, map clock samples, select run and settle operations,
check captures, classify verdicts, order producer requests, compact live
module stamps and notices, and choose whether to retain or discard work.
The second library handles UTF-8 fixture JSON, debug JSON and Apple URL normalization. It also
includes Apple link selectors, the engine observation formatter and the K
engine worker. It uses base snapshot 007. The build checks each vendor
source against the current dependency, including the worker driver.

The transport sibling now has a partial K implementation. Its unchanged
source is in vendor/apple/transport for the out-of-scope path reexport.
The default mixed run keeps the pinned carrier and exchange ABI. No
local K transport substitute exists to replace.

The caller lends bounded buffers. K specifies the used prefix and the
publication or refusal result. An insufficient loan leaves no published
result. A trap discards unpublished work with unknown charge. Slices are
limited to u32. The adapter assumes enough addressable memory for those
loans and uses Rust allocation for callback payloads, boxed tokens and
temporary rows. Rust still implements archive entry generation, feature
selection, session loading, location refusal details, turn retention, lock and thread
lifetimes, window and menu operations, engine execution, and unconverted
carrier calls. It also holds the actual callbacks and the worker's typed
messages. The typed worker mailbox can use the sibling K port in a separate
run. It is a dependency and earns no local source credit.

### Session entry checks

For each canvas clock the harness compiles entries.rs from the pin and
a second copy with the entry adapter. Both receive identical scripted
Session and engine completions. The Rust types for deadlines, tokens,
targets, events and verdicts come from Cargo. Traces cover missing
engines, every verdict, recorded and empty turns, token ownership, the
callback sequence, failed posts, settlement and the exact float bits
written to outputs. The check compares both traces, requires the K calls
and forces one early return per entry. This is an isolated canvas driver.
The default crate and dependent exercise the real desktop paths.

### Worker storage

The shared AiRow definition in state/rows.lsrk generates the Rust loan
type. The worker lends the live prefix for reads and adds one spare row
for insertion. K selects the ordered slot, shifts records, replaces
duplicates, compacts acknowledged edits and stores interval and offset
bits. The sign of the insertion result distinguishes a new slot from a
replacement. Rust moves the corresponding opaque Exchange into the chosen
slot, running its destructor on removal or replacement. The native oracle
compares the same adapter with BTreeMap and the pinned SharedClock and
arm implementations. Direct WebAssembly calls exercise short and full
loans including the unchanged bytes on refusal.

The reader and list-placement adapters lend K the same ordered index
as the worker's live exchanges. K selects a prior frame, decides which
removals and generation changes require work, and compares source bytes
before retaining a document stamp. Rust holds the Arc and typed objects.
The isolated comparison builds exact-scene with `--cfg exact_native` for
its WebViewSource rows. The engine supplies scripted grants. The test
compares requests, retained documents and lookup results on each update.
It also compares collection of repeated placement keys against BTreeMap.
The stock desktop suites do not contain a native AppKit reader.

The frame adapter lends two AppleIdentifier arrays and separate byte
buffers. K stores each visited name, compares slots, IDs and UTF-8 spans
and chooses whether the visible allocation and stamp are reusable. K
also compacts the engine API's EaCapabilityInfo rows after replacing or
removing module stamps. The host moves opaque notices and sends them to
Swift. The isolated Projection check uses four Rust-derived vectors
on three native/interpreter arms and WebAssembly. It also runs a local
record test and a native 100,000-step projection comparison. The carrier uses K-selected work and reply slots and a K abort
cursor, advancing it before each callback.

### Publication and callbacks

The host gives the enabled producer mask to ai_commands. Each completion
updates the K cursor and the accumulated wake bit. ai_batch requests a
lock only for nonempty input. A closed queue discards the batch. Growth
and copying use byte windows so a host count can exceed u32. A receiver
detaches the batch before the first callback. The return of each callback
authorizes the next one-based slot. Zero ends the loan. Rust keeps the
foreign context, the mutex, and backing storage for bytes and UTF-8
strings. The host performs the callback or buffer transfer K selects.

The command driver compares original and mixed Rust modules over 512
combinations of producer results, prior queue contents, closed state,
wake and drop callbacks. Its log includes the actual callback bytes,
lock availability, order, wake results and final queues. One bypass
per entry must change the log. A separate Cargo run enables both
clipboard-writer and worker-haptics and compares the real unit suite.

## Interface and ownership

This is the target interface. A name in the table alone carries no
implementation claim. The entries ai_identity, ai_select,
ai_transport, ai_worker, ai_start, ai_output, ai_request and
ai_calls are still planned. Names in a row share the listed K entry family. Braces expand each
alternative. The captured exports use the prefix exact_clock_shown_.
Indices and slice lengths are u32, identities, sequences and byte charges
are u64. Text is UTF-8. The host serializes each state transition under
the corresponding session or metadata lock and invokes callbacks after
unlocking. K returns a request or terminal result, the bridge returns
the completion with its original identity.

| Rust modules and items | K interface | Owner |
|---|---|---|
| lib.rs captured, entries, worker | ai_ exports of the named modules | Build selects the archive and feature set |
| transport | apple/transport/carrier.rs, external to the 17 rows | Apple session owns transport |
| captured Selected, both::E, shown::E, ArchiveRegistry, Now | engine handle, registry handle, clock request | Apple session holds objects, host supplies time |
| exact_links_create, exact_links_create_deferred, exact_links_lists, exact_links_list_seek | apple_links_create, apple_links_select | Registry transfers once to constructor |
| unstyled_engine_with, unstyled_engine, unstyled_engine_paired, styled_engine_with, styled_engine, styled_engine_paired | ai_plan | K checks plan and measurer, Apple session constructs engine |
| both, shown plain, styled, plain_scroll, styled_scroll (create, create_styled, create_inputs, create_styled_inputs), corresponding _dialogs and _back_guards exports | ai_plan, ai_open | Session publishes loaded engine or boot error |
| create_in_app, create_styled_in_app, select_dialog_carrier, select_back_guard_carrier | ai_open, ai_select | Window owns initial location and engine selections |
| both and shown core_entries, drive_entries, window_entries, viewport_entries, native_entries and native_input_installers expansions | apple-session dependency | Session owns these macro bodies and native callbacks |
| capture_shown, shown_identity, exact_shown_identity_release, exact_shown_identity_same, live_alert_target, alert_target | ai_token, ai_identity | Caller holds snapshot until release |
| press, text, exact_clock_shown_submit, exact_clock_shown_text_with_capture | ai_post_shown | Session queues one capture with its privacy flag |
| run_captured, run_recorded, drain, run_shown | ai_recorded, ai_turn | K decides settlement and continuation, loader owns log |
| lend, live_clock, deadline, read_deadline, fire, run_wake | ai_clock, ai_arm, ai_issue, ai_ran, ai_wake | Session drains before posting one retained token |
| exact_armed_deadline_same, exact_armed_deadline_release | ai_same_arm, ai_token | Caller releases each retained arm |
| scrolled, scroll_quiet, scroll_interactive, take_renewed, list_placement (list_placement_v2), image_sizes | ai_scroll, ai_projection, ai_image | Engine owns current node and source revision |
| carrier_poll, carrier_deliver, carrier_open_kept, carrier_take_kept | ai_transport, ai_kept, ai_location | Loader owns work and cancellations, caller owns taken bytes |
| deliver_dialog_commands, acknowledge_dialogs, set_presented_dialogs | ai_dialog | K validates whole batch before first delivery |
| exact_clock_shown_field_edit_queued, exact_clock_shown_field_completed, exact_clock_shown_field_completed_with_cursor, exact_clock_shown_field_verdict | ai_field, ai_head | Session pins history on admission, releases on matching verdict or refusal |
| entries arm | ai_arm | K publishes due time and leeway together |
| exact_session_scrolled, exact_session_scroll_quiet, exact_session_scroll_interactive, exact_session_take_renewed | ai_session, ea_scroll | Engine supplies scroll observations and renewed IDs |
| exact_session_live_clock, exact_session_deadline, exact_session_wake, exact_canvas_deadline, exact_canvas_wake | ai_clock, ai_arm, ai_issue, ai_ran, ai_wake | Host retains callback, K selects clock and wake operations |

The following table omits the exact_worker_ prefix on C exports.

| Rust worker items | K interface | Owner |
|---|---|---|
| WorkerSession | ai_worker | One worker per session, one shared publication and one consumer |
| WorkerStyledMeasure, WorkerPlainMeasure, WorkerCtxCreate, WorkerCtxDrop | ai_measure request | Host holds context and invokes callbacks during loan |
| create_styled_ctx_inputs, create_inputs, create_styled_inputs, create_mac_fonts, create_mac_window | ai_plan, ai_start | Worker takes plan copy and platform context on start |
| set_wake, take, acknowledge, refuse, free | ai_notify, ai_wait, ai_recovery, ai_publish | K sequences wake replacement, drain, close and join |
| scrolled, scroll_quiet, scroll_interactive, take_renewed | ai_scroll, ai_nodes | K tracks live nodes, offsets and next take budget. Last two exports are inert |
| fixtures, open, resize | ai_fixture, ai_location, ai_advance, ai_height | Worker consumes pending fixtures and kept seed once |
| run, run_shown, shown_identity, press, text, back, dismiss_modal | ai_input | Mailbox owns accepted event, identity side queue rolls back on refusal |
| error, url | ai_output | Consumer owns borrowed result until next output |
| carrier_poll, carrier_release, carrier_deliver | ai_route, ai_abort_next, ai_retry, ai_delivery | Consumer matches cancellations before callbacks, retains undelivered suffix |
| carrier_ticket, carrier_url, carrier_method, carrier_request_body, carrier_header_count, carrier_header_name, carrier_header_value, carrier_request_debug | ai_request, ai_debug | Host borrows work fields or takes allocated JSON |
| carrier_open_kept, carrier_take_kept | ai_kept | Consumer transfers kept bytes once |
| live_clock, deadline, wake | ai_origin, ai_sample, ai_arm, ai_issue, ai_signal | Shared clock owns monotone time and epoch |
| image_sizes, image_sizes_try | ai_image | K validates source ranges before admission |
| commands::exact_worker_take_clipboard, take_haptics | ai_commands, ai_progress, ai_woken, ai_batch, ai_next, ai_take, ai_haptics, ai_emit, ai_callback | K selects producers, controls FIFO transfers and chooses callbacks. The host lends byte and string storage. |
| take_window_intent, text_scale, window_page, shortcut, take_window_updates, set_presented_dialogs, key_needs_wake | ai_window, ai_key | Worker owns pending window effects, keys and acknowledgements |
| webview_policy, webview_sizes | ai_reader, ai_reader_previous, ai_reader_refresh, ai_reader_removed, ai_reader_since, ai_reader_source | K owns frame reuse and validity. Host retains document payloads and calls the engine |
| font_ref, list_placement_v2, identifiers (also carrier fallback), field_settled, draft_ready | ai_store_name, ai_project_names, ai_identifiers, ai_field_settled, ai_pending_edits, ai_ready | Projection owns visible frame, pending edits and identifier rows |
| mac_calls_pump, native, submit | ai_calls, ai_input | Worker owns leases and reply queue |
| resize_with_insets, viewport_cover, frame_resized, scroll_clearance, update_owner | ai_window, ai_projection | K checks revision and admission before exposing geometry |
| app_modules_take, app_modules_live, app_modules_publish, app_modules_reply | ai_start_module, ai_reply_module, ai_module_delivery, ai_module_publication | Worker owns live stamps, FIFO notices and completion transfer |

## Reproduce

Use the pinned Rust toolchain with a locked offline Cargo cache. Supply
RUST_TREE, LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
EXACT3_PIN and K_PIN. The driver also uses Python 3, Node, kmutate and
the platform linker. Only scratch and the compiler cache need to be
writable. The driver writes `$CARGO_TARGET_DIR/inputs-check-$K_PIN/evidence.json`.
Publishing that file into the repository is a separate step. The Rust
version comes from `rustc --version` and the compiler commit from `K_PIN`.
Deadline NaN results compare by class. Other results compare bit for bit,
including both signs of zero. A small optimized Rust probe records all
four signed-zero min/max pairs. The adapter supplies the target architecture
to K for the zero tie in SharedClock. Both tie rules run on every host. The local K modules use f64 for time and
pass f32 measurements as raw u32 words.

- `./check.sh` runs the build, all differential and seeded checks, then
  stock and mixed suites. It writes evidence after successful completion.
- `./check.sh build` builds both libraries without the Rust tree.
- `./check.sh verify` compares the isolated bodies and vectors on native
  optimized, ASan/UBSan, Pilot and wasm32. It updates portable evidence.
- `./check.sh seeds` checks the raw mutation reports against each source
  line and the equivalence notes. A report is reusable only with the same
  compiler pin, vendored sources, replay driver and selected test program.
  Missing or stale reports trigger kmutate with seed 1 and at most 40
  faults per implementation file. Two independent copies run one job each.
  The fast stage runs the affected WebAssembly exports or typed loan
  probes on a development build. Survivors also face a release build.
  The unchanged copy must pass. New reports go to `mutations.json` in
  scratch. The full check and `./check.sh local` use this same gate.
- `./check.sh integrate` combines verification with linked and mixed checks.
  The adapter changes a scratch copy of implementation bodies. It checks
  test source identity, compares test names and results and observes
  successful runtime K calls by thread. A separate negative control refuses
  every arm call and requires the original leeway assertion to fail.
  For each complete entry the harness perturbs a K answer, then restores
  the Rust body with a discarded K call. Only the latter may match stock.
- `./check.sh bench` runs nine pairs of 500,000 optimized deadline calls.
  The timings include K ABI overhead. See [research](research.md) for RSS.

The mixed build keeps the Rust C symbols and uses the generated K bindings
only in scratch. The dependent is exact-apple-vectors, which uses the
shared apple/images source. The ordinary default build omits the native
product, Apple canvas, module provider and host AppKit configurations.
A Rust test thread calling K does not show that all its assertions depend
on K. Anonymous worker calls are listed separately.

A lock completion goes through `ai_access`. Poison returns -1 before
the producer checks the closed flag. An empty batch issues no lock.
Consumers detach even when the session is closed. The host maps -1 to
the original Rust unwrap panic. Eight separate poisoned-lock traces
compare the panic text, order of producers and final queue contents,
including empty batches. A forced early return in the lock adapter must
change this trace.

## Size

Physical lines exclude generated bindings and original Rust sources.
The local K modules contain 1,097 lines and vendored K contains 4,695.
The adapter has 1,364 lines. The vendored worker driver and tracer have
747 lines. Other oracle files contain 1,380 Python, 1,081 Rust, 604 K and
294 JavaScript lines. The shell entry has seven lines. The four vector
files contain 382 rows. Scaffolding and shared code earn no port credit.
