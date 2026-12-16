# Exact SDUI host

This is a partial port. [Coverage](coverage.csv) describes the file-level
boundary. [Evidence](evidence.json) records the pinned compiler, Rust
revision, differential results, failures deliberately induced by the
harness and the calls observed in the integrated tests.

The build joins [order](order) with unchanged dependency declarations.
A host function named `mount` below is `sh_mount`. The interface uses
u32 lengths and indices, u64 byte totals and identities, and byte slices
for UTF-8. Span words contain the offset in the low half and the length
in the high half. Before the adapter packs a span, `sh_extent` bounds
its offset and remaining space separately, without summing two unchecked
sizes. Oversize spans return BudgetExceeded on fallible wire paths.
Infallible Rust convenience APIs have no error channel for a caller
that exceeds the u32 slice ABI. The adapter checks the span and stops
before packing it. K writes private work buffers and returns status before
the caller publishes their contents. A trap discards unpublished work
and leaves the charge unknown. Successful push frames preceding an error
keep their progress.

The table maps all public items. Names for payloads describe the fields
in caller-lent arrays. The ABI exposes scalars, numeric records and slices.
Rows in [types.lsrk](types.lsrk) describe the scene and chart layouts.
The Rust shim materializes the public return types, keeps ownership of
persistent object storage and performs the actual core transactions.
The JVM controls references and the platform performs pointer conversion.
K owns the portable chart, leaf, serialization and request logic described
below. The remaining Rust is detailed after the table.

| Rust module and public items | K counterpart | State and publication |
|---|---|---|
| lib.rs modules chart, leaf_scene, scene_project, runtime, remote_runtime, ffi, jni and reexports | joined host entry points below | Defining module owns each item. Rust retains the module and reexport surface. |
| chart FLAG_NON_SCALING_STROKE, FLAG_LINEAR_GRADIENT, FLAG_SCRUBBABLE, ChartMark and from_u8 | flags, mark | K constants and checked tag, Line through Sparkline |
| ChartHitTarget, ChartVectorLowering, lower_chart | seven-word target, ShDomain, lower_chart | Chart owns record bytes, domains, paints, sorted targets, tick and legend strings until output transfer |
| ChartVectorLowering::scrub_lookup, scrub_nearest | scrub | Borrow target abscissas for one query, return index or absent |
| encode_base64, encode_hit_targets_wire | base64, hits | K writes counted prefixes and controls escaping |
| leaf_scene SDV1_MAGIC, SDV1_FLAG_BOLD, SDV1_FLAG_CENTERED, MAX_SDV1_BYTES, MAX_SDV1_RUNS | SDV1 constants | Immutable format and admission limits |
| LeafTextRun, LeafVectorScene, encode_sdv1, decode_sdv1 | seven-word run, leaf header, sdv_encode, sdv_decode | K owns run order, text spans and vector bytes, publishes after validation |
| lower_math_leaf, lower_diagram_leaf, lower_node_leaf_scene | math, diagram, leaf | Leaf job owns temporary layout, paths and labels |
| scene_project ROLE_REGION, ROLE_TEXT, ROLE_BUTTON, ROLE_SLIDER, ROLE_SWITCH, ROLE_TEXTBOX, ROLE_COMBOBOX, ROLE_TABLIST, ROLE_TABLE, ROLE_IMG, role_for_kind, semantic_tag | role, tag | K read-only role and tag tables |
| ProjectedAction, ProjectedChartSpec, ProjectedNode, ProjectedScene | action and chart columns, 29-word node, four-word scene header | Scene owns ordered nodes and text spans. Slot handles belong to the core arena |
| ProjectedScene::visible_texts, to_json_bytes, to_prj1_bytes, from_prj1_bytes | visible, json, prj_encode, prj_decode | K selects fields and delta membership, owns counts and refusals |
| PRJ1_MAGIC, PRJ1_VERSION, PRJ1_KIND_FULL, PRJ1_KIND_DELTA, PRJ1_PROFILE_FIRST_PARTY, PRJ1_PROFILE_SANDBOXED, PRJ1_MAX_NODES, PRJ1_MAX_NODES_SANDBOXED, PRJ1_MAX_NODES_FIRST_PARTY, prj1_max_nodes_for_profile | PRJ1 constants, limit | K selects ceiling before allocation |
| build_widget_nodes, build_remote_nodes, commit_projected_scene | parent, fallback, read, show, node, find, series, commit, id, assign, arena | K stages visibility, attributes, removals and slot updates. Core owns the transaction and slot generations |
| runtime WidgetRenderState, WidgetStepOutcome, WidgetRegion::new | render, mount and edit commands, Rust typed constructor | Region owns skeleton, graph, quota, slots and last projection |
| WidgetRegion::mount_skeleton_frame, remount_preserving, set_cell, set_bool_cell, set_string_cell, press_node, lower_charts, evict_saving_snapshot | mount, edit_guard, edit, checkpoint, cells_changed, node, walk, lower_chart, release | Region publishes after commit. Failed edits restore graph state, unchanged values retain revision |
| FilePoisonLedger::new, path, PoisonLedger::load, save | load, ledger_read, ledger_write, ledger_step, temp | Rust stores the path and sequence. K advances the sequence. Platform performs requested open, read, write, sync, rename and cleanup |
| WidgetHost::new, with_poison_ledger, with_quarantine_path, next_revision, acknowledge_committed_revision, acknowledge_and_bless | host, revision, ack | Host owns session, poison ledger, arena table and revision clock. Only acknowledged turns release settled outcomes |
| remote_runtime ClientIslandInstance, KeepSnapshot, DispatchedServerAction, RemoteRegion::new, with_canonical_url | find, island, children, child, cursor, snapshot, dispatch, Rust constructor and URL storage | Region owns registrations, actions, canonical URL, slot map, live and staged skeletons, islands and decoder |
| RemoteRegion::resume_cursor, begin_push_connection, reset_push_stream, cancel_stream | cursor, ShPush, connect and receive | K owns generation floor, pending epoch, cancellation and resume sequence |
| deliver_frame, deliver_frame_with_rev, feed_stream_bytes, feed_stream_bytes_with_rev, feed_push_chunk, feed_push_chunk_detailed | receive, connect, advance, apply, ShPatch | One commit per finite stream, per live delta or cold Done. Revision provider runs only on demand |
| set_island_local_state, invoke_server_action, save_keep_snapshot, restore_keep_snapshot, visible_texts | find, island, dispatch, cursor, snapshot, restore, visible | Preserve local state by component and slot, verify envelope before action and restore |
| ffi SDUI_OK, SDUI_ERR_INVALID_ARG, SDUI_ERR_PROFILE_MISMATCH, SDUI_ERR_BUDGET_EXCEEDED, SDUI_ERR_INVALID_DATA, SDUI_ERR_BUFFER_TOO_SMALL, SDUI_ERR_QUARANTINED | status constants, wire_error | K chooses status, platform checks foreign pointers |
| ExactSduiHost, set_quarantine_path, exact_sdui_host_create, exact_sdui_host_destroy, exact_sdui_set_quarantine_path | host, index, lookup, viewport and Rust handle storage | One serial handle per session owns all regions, pending events and last two scenes per arena |
| exact_sdui_register_component, register_action, mount_x3wd_widget, unmount_arena (same exact_sdui_ prefix throughout) | register, broadcast, profile, install, mount, unmount | Host propagates registrations and releases arena data |
| widget_set_number_cell, widget_set_bool_cell, widget_set_string_cell, widget_press_node, widget_take_event, widget_lower_chart | edit, changed, cells_changed, pending, copy, lower_chart | The widget event loan survives probes and clears on consumption |
| deliver_x3rs_frame, deliver_x3rs_stream, remote_push_begin, remote_push_feed, remote_resume_cursor, remote_invoke_server_action, remote_set_island_number, remote_get_island_number | receive, connect, advance, tally, dispatch, find, Rust dictionary storage | Host routes to the region and publishes changed revisions |
| open_artifact_sheet, dismiss_artifact_sheet | sheet | Session-owned webview controller |
| copy_last_texts_json, copy_projected_scene_json, copy_arena_projected_scene_json, copy_arena_projected_scene_bin, copy_arena_leaf_scene | ShHistory, publish, export, copy, select | K rotates packed scene generations and writes the selected view |
| jni Result, ThrowRuntimeExAndDefault, JByteArray, JClass, JIntArray, JLongArray, JString, jboolean, jbyteArray, jdouble, jfloat, jint, jlong, Env, EnvUnowned, android_sdui_jni!, optional_byte_array, handle_from_jlong, examples/sdui_android.rs | platform ABI | JVM owns local references, Rust owns raw conversions and exports |
| jni handle_from_jlong, create_host, destroy_host, set_quarantine_path, register_component, register_action, mount_x3wd_widget, unmount_arena, set_number_cell, set_bool_cell, set_string_cell, press_node, take_widget_event_framed, invoke_server_action_framed | jni_handle, jni_index, reply and the corresponding FFI | K frames event and action replies. Rust converts JVM arrays |
| jni deliver_x3rs_frame, deliver_x3rs_stream, remote_push_begin, remote_push_feed, remote_resume_cursor, set_remote_island_number, get_remote_island_number, lower_chart_bytes, open_artifact_sheet, dismiss_artifact_sheet, copy_last_texts_bytes, copy_projected_scene_bytes, copy_arena_projected_scene_bytes, copy_arena_projected_scene_bin_bytes, copy_arena_leaf_scene_bytes | jni_handle, jni_index, jni_copy and the corresponding FFI | Rust owns JVM arrays and pointers |

## Remaining ownership

* The chart adapter supplies `cfg!(target_arch="aarch64")` to
  `sh_lower_chart`. Both rules for equal zeros live in `sh_domain`.
  The arm64 rule takes negative zero for the minimum and positive zero
  for the maximum of opposite signs. The pinned x86-64 fold takes the
  right operand on finite ties, including the zero baseline of bars
  and areas. The full x86-64 Linux run is outstanding.

* K controls registration, mount requests, history rotation and leaf
  selection. The FFI session lends each mounted widget a byte buffer
  and two size words. `sh_pending` writes the frame, publishes its
  length and decides whether a take consumes it. Dropping the widget
  also drops its event. `sh_publish` promotes the current scene in
  place and rebases its UTF-8 offsets. `sh_export` writes JSON or PRJ1
  from the loan. Rust holds raw pointers, typed regions, physical
  buffers and the lifetime of the boxed session. Some FFI routing stays Rust.
* During a remote update, K validates each patch and compares successive
  writes. It merges the last write per key with the old sorted rows.
  Only live strings enter the next byte buffer. The adapter holds
  the physical buffers between calls. At publication it materializes
  the public Rust map. Live maps, islands, skeletons, keep snapshots and
  the caller's revision callback are still Rust values.
* Widget presses compare cell snapshots with K wire equality. The
  vendored wire library handles the graph and evaluator. Rust retains
  the public graph. K snapshots all wire words and bytes and prepares
  the old cell rows for comparison. The shim converts the saved image
  to a typed view only on rollback. Rust lends buffers and executes the
  requested operations on file paths and core handles. The direct quota
  replay uses the merged K core accounting functions. The host integration
  issues K-planned turns to the pinned Rust core.
* JNI helper tests call K for tagged handle alignment, signed index
  bounds and the probe and completion phases of sized copies. Rust
  performs the FFI calls and keeps Java array conversion and exports.
  K chooses whether a second call is needed and frames the status,
  action digest, saturated name length and event bytes. The Android example only expands the
  export macro on Android. No simulator or device run is included.

## Verification

Supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
K_PIN, EXACT3_PIN and the pinned Rust toolchain in the port environment.
Set RUST_TREE to the pinned Exact3 export. Run these commands serially
from this directory.

```sh
./check.sh
./check.sh bench
```

The full report is written to `$CARGO_TARGET_DIR/sh/evidence.json` and the
benchmark report to `$CARGO_TARGET_DIR/sh/bench.json`. Other modes
use `trial.json` there. The tracked reports are snapshots copied from
successful runs. Running the check leaves the checkout untouched.
The full report includes SHA-256 hashes of the joined K units and edge
tests. The runner checks Rust file membership and newline counts and
rejects duplicate rows elsewhere in the port.

The full run compares fresh recording against committed vectors, checks
vendor files, executes optimized, sanitizer and Pilot tests, requires
named fault refusals and verifies Lean sites. It runs Wasm exports in
Node when Node and wasm-ld are available. Otherwise the report names
the missing tools and omits the Wasm results.
It compares generated inputs to the stock library, builds a separate
overlay with the K wire and host adapters, and runs exact-sdui-host and
exact-sdui-server. The latter declares the host as a development dependency.
The upstream tests are unmodified. The stock and integrated case
lists must be identical. The trace gate also records every entry missing
from the unmodified stock runs, including the supplemental routes.
For each K test invocation the driver checks
the process status, report version, path, complete test inventory,
arm names, result counts and named failures. For every distinct direct host
binding in their traces the harness reruns a caller with that binding
returning an error before entering K. It requires both a skip marker
and a failed test. A second run discards a successful result and
  substitutes a binding error after the native call. This also has to
  fail on the selected caller. The separate sh_routes program exercises remaining
public paths, compares the same program's output on stock and K, and
checks the remaining controls. It includes actual JNI helpers from
each workspace, with no Java VM. The route gate rejects the stock
executable with identical answers and no K calls. sh_lower_bound,
sh_stage_slots and sh_delta_gate are internal K calls in the adapter. The audit checks the other generated host names.
No serialization derives are used to calculate the adapter's results.

The native comparison mutates fixtures and composes grammar fields
independently. Each of PRJ1, SDV1, DGL1 and math gets one million
inputs from each generator. A million additional ledger images use the
stock FilePoisonLedger reader on a scratch file. Arithmetic NaNs compare
by class. Other numbers compare by bits including signed zero. Wire
payloads, including numeric words that codecs only transport, compare
byte for byte.

The [writer comparisons](oracle/writers.rs) exercise a million inputs
each for JSON output, PRJ1 encoding, hit strings and chart lowering.
Both scene writers also run through retained histories on every input.
They compare all six marks, including the sign bits of domain extrema.
A second million PRJ1 histories
vary the previous revision, profile, arena and topology. All byte tags
are checked against the wire vocabulary. [Storage checks](oracle/storage.rs)
compare one million slot batches, wire checkpoints, cell snapshots and event operations
each. The [audit response](AUDIT-RESPONSE.md) describes the inputs and the
named regression tests.

Both [arm64](oracle/domains_aarch64.lsrk) and
[x86-64](oracle/domains_x86_64.lsrk) tests run on every host. The
recorder regenerates the local target's eight cases through Rust and
checks all four words per case. It also recompiles the [zero-pair
probe](oracle/zprobe.rs) at `-O`. The native comparison feeds the four
ordered pairs to K and compares the public domain words with the probe.
The main suite contains 67 tests. A separate unit runs one test of
private boundaries. Standalone runs join all 68 in one unit.

The recorder taps a copy of the fixture constructors in an example linked
to the stock library. See [research.md](research.md) for its limits.

`./check.sh replay` runs the committed K suite without the Rust tree.
`./check.sh sample` executes the same tests in development Wasm for
mutation sampling. Without Wasm tools it runs native replay.
`./check.sh focus chart` and `./check.sh focus prj1` keep the respective
fixed tests and their transitive declarations. To sample chart in an
environment with the lane tools on PATH, use an isolated target in
each copy.

```sh
kmutate chart.lsrk --root . --max 40 --jobs 2 \
  --fast 'CARGO_TARGET_DIR="$PWD/target" ./check.sh focus chart' \
  --run 'CARGO_TARGET_DIR="$PWD/target" ./check.sh sample'
```

[Audit sweep data](oracle/mutation-audit3.tsv) retain the compiler for
each sampled edit. Only chart and PRJ1 were resampled in this round.
The full check verifies the [manifest](oracle/mutation-audit3-inputs.json)
of the current samples against source, vendor files, vectors, harness
and compiler. The other ten files have historical results only.
[Survivor notes](mutation-survivors.tsv) explain equivalent edits.
The benchmark uses the same twenty kinds in alternating order with one
million lookups per sample. [Raw samples](bench.json) include call overhead.

## Physical size

The local implementation has 2155 K lines. The unchanged vendors contain
8964 K lines. Generated bindings and the original Rust library are excluded.
The counts below describe scaffolding only.

| Area | Rust | Python | K | Other |
|---|---:|---:|---:|---|
| Host adapter including call audit | 1212 | 343 | 0 | Python includes inline Rust snippets |
| Host recorder, replay, checks and benchmark | 1474 | 547 | 2063 | 26 JavaScript and 13 shell lines |
| Vendored wire adapter | 1422 | 56 | 0 | Copied unchanged before scratch installation |

The K harness count includes 650 vector lines across three recordings. Mutation data, lockfiles,
evidence, reports and documentation are separate.
