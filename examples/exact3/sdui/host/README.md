# Exact SDUI host

Experimental interface for Exact3 at the pin recorded by check.sh. The table
defines the target API. See [coverage.csv](coverage.csv) for what actually
runs. A name on the right is a design commitment until its row has evidence.
Function names have prefix `sh_`, types `Sh`, constants `SH_`. Public fields
and enum variants map by name and declaration order unless detailed below.
A byte range is an offset and length into a sibling UTF-8 or binary slice.
Lengths, indices and tags use u32, portable byte totals and identities use u64.
A failed job publishes no scratch. A trap discards the invocation and its
charge is unknown. Ordinary stream errors preserve completed frame counts.

| Rust module and public items | K counterpart | State and publication |
|---|---|---|
| lib.rs modules chart, leaf_scene, scene_project, runtime, remote_runtime, ffi, jni and reexports | joined host entry points below | Defining module owns each item. JNI is platform glue. |
| chart FLAG_NON_SCALING_STROKE, FLAG_LINEAR_GRADIENT, FLAG_SCRUBBABLE, ChartMark and from_u8 | flags, mark | K constants and checked tag, Line through Sparkline |
| ChartHitTarget, ChartVectorLowering, lower_chart | Target, Chart, lower_chart | Chart owns record bytes, domains, paints, sorted targets, tick and legend strings until output transfer |
| ChartVectorLowering::scrub_lookup, scrub_nearest | scrub | Borrow target abscissas for one query, return index or absent |
| encode_base64, encode_hit_targets_wire | base64, hits | K writes counted prefixes and controls escaping |
| leaf_scene SDV1_MAGIC, SDV1_FLAG_BOLD, SDV1_FLAG_CENTERED, MAX_SDV1_BYTES, MAX_SDV1_RUNS | SDV1 constants | Immutable format and admission limits |
| LeafTextRun, LeafVectorScene, encode_sdv1, decode_sdv1 | Run, Leaf, sdv_encode, sdv_decode | K owns run order, text spans and vector bytes, publishes after validation |
| lower_math_leaf, lower_diagram_leaf, lower_node_leaf_scene | math, diagram, leaf | Leaf job owns temporary layout, paths and labels |
| scene_project ROLE_REGION, ROLE_TEXT, ROLE_BUTTON, ROLE_SLIDER, ROLE_SWITCH, ROLE_TEXTBOX, ROLE_COMBOBOX, ROLE_TABLIST, ROLE_TABLE, ROLE_IMG, role_for_kind, semantic_tag | role, tag | K read-only role and tag tables |
| ProjectedAction, ProjectedChartSpec, ProjectedNode, ProjectedScene | Action, ChartSpec, Node, Scene | Scene owns ordered nodes and text spans. Slot handles belong to the core arena |
| ProjectedScene::visible_texts, to_json_bytes, to_prj1_bytes, from_prj1_bytes | visible, json, prj_encode, prj_decode | K selects fields and delta membership, owns counts and refusals |
| PRJ1_MAGIC, PRJ1_VERSION, PRJ1_KIND_FULL, PRJ1_KIND_DELTA, PRJ1_PROFILE_FIRST_PARTY, PRJ1_PROFILE_SANDBOXED, PRJ1_MAX_NODES, PRJ1_MAX_NODES_SANDBOXED, PRJ1_MAX_NODES_FIRST_PARTY, prj1_max_nodes_for_profile | PRJ1 constants, limit | K selects ceiling before allocation |
| build_widget_nodes, build_remote_nodes, commit_projected_scene | widget_nodes, remote_nodes, commit | K stages visibility, attributes, removals and slot updates. Core owns the transaction and slot generations |
| runtime WidgetRenderState, WidgetStepOutcome, WidgetRegion::new | Render, Outcome, widget | Region owns skeleton, graph, quota, slots and last projection |
| WidgetRegion::mount_skeleton_frame, remount_preserving, set_cell, set_bool_cell, set_string_cell, press_node, lower_charts, evict_saving_snapshot | mount, remount, set, press, charts, evict | Region publishes after commit. Failed edits restore graph state, unchanged values retain revision |
| FilePoisonLedger::new, path, PoisonLedger::load, save | Ledger, ledger_read, ledger_write, ledger_step | Ledger owns path and write sequence. Platform performs requested open, read, write, sync, rename and cleanup |
| WidgetHost::new, with_poison_ledger, with_quarantine_path, next_revision, acknowledge_committed_revision, acknowledge_and_bless | Host, revision, ack | Host owns session, poison ledger, arena table and revision clock. Only acknowledged turns release settled outcomes |
| remote_runtime ClientIslandInstance, KeepSnapshot, DispatchedServerAction, RemoteRegion::new, with_canonical_url | Island, Keep, Dispatch, Remote | Region owns registrations, actions, canonical URL, slot map, live and staged skeletons, islands and decoder |
| RemoteRegion::resume_cursor, begin_push_connection, reset_push_stream, cancel_stream | cursor, begin, reset, cancel | K owns generation floor, pending epoch, cancellation and resume sequence |
| deliver_frame, deliver_frame_with_rev, feed_stream_bytes, feed_stream_bytes_with_rev, feed_push_chunk, feed_push_chunk_detailed | frame, stream, push | One commit per finite stream, per live delta or cold Done. Revision provider runs only on demand |
| set_island_local_state, invoke_server_action, save_keep_snapshot, restore_keep_snapshot, visible_texts | island_set, dispatch, keep, restore, visible | Preserve local state by component and slot, verify envelope before action and restore |
| ffi SDUI_OK, SDUI_ERR_INVALID_ARG, SDUI_ERR_PROFILE_MISMATCH, SDUI_ERR_BUDGET_EXCEEDED, SDUI_ERR_INVALID_DATA, SDUI_ERR_BUFFER_TOO_SMALL, SDUI_ERR_QUARANTINED | status constants, wire_error | K chooses status, platform checks foreign pointers |
| ExactSduiHost, set_quarantine_path, exact_sdui_host_create, exact_sdui_host_destroy, exact_sdui_set_quarantine_path | Host, create, destroy, ledger | One serial handle per session owns all regions, pending events and last two scenes per arena |
| exact_sdui_register_component, register_action, mount_x3wd_widget, unmount_arena (same exact_sdui_ prefix throughout) | register, mount, unmount | Host propagates registrations and releases arena data |
| widget_set_number_cell, widget_set_bool_cell, widget_set_string_cell, widget_press_node, widget_take_event, widget_lower_chart | set, press, take, charts | One pending event per arena survives size probes |
| deliver_x3rs_frame, deliver_x3rs_stream, remote_push_begin, remote_push_feed, remote_resume_cursor, remote_invoke_server_action, remote_set_island_number, remote_get_island_number | frame, stream, begin, push, cursor, dispatch, island_set, island_get | Host routes to the region and publishes changed revisions |
| open_artifact_sheet, dismiss_artifact_sheet | sheet | Session-owned webview controller |
| copy_last_texts_json, copy_projected_scene_json, copy_arena_projected_scene_json, copy_arena_projected_scene_bin, copy_arena_leaf_scene | copy | Host retains history. Caller owns copy destination |
| jni Result, ThrowRuntimeExAndDefault, JByteArray, JClass, JIntArray, JLongArray, JString, jboolean, jbyteArray, jdouble, jfloat, jint, jlong, Env, EnvUnowned, android_sdui_jni!, optional_byte_array, handle_from_jlong, examples/sdui_android.rs | platform ABI | JVM owns local references, Rust owns raw conversions and exports |
| jni create_host, destroy_host, set_quarantine_path, register_component, register_action, mount_x3wd_widget, unmount_arena, set_number_cell, set_bool_cell, set_string_cell, press_node, take_widget_event_framed, invoke_server_action_framed | platform calls corresponding FFI above | JVM owns arrays and framing |
| jni deliver_x3rs_frame, deliver_x3rs_stream, remote_push_begin, remote_push_feed, remote_resume_cursor, set_remote_island_number, get_remote_island_number, lower_chart_bytes, open_artifact_sheet, dismiss_artifact_sheet, copy_last_texts_bytes, copy_projected_scene_bytes, copy_arena_projected_scene_bytes, copy_arena_projected_scene_bin_bytes, copy_arena_leaf_scene_bytes | platform calls corresponding FFI above | JVM owns arrays and handles |

## Verification

Set RUST_TREE to the Exact3 export and supply LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR and both pins from the port environment.
Run `./check.sh` for evidence. The named benchmark for `./check.sh bench`
is role lookup over the twenty valid kinds in cyclic order, same count and
checksum, alternating optimized implementations. Record raw elapsed ns,
including the binding, and allocation costs. No shipping decision follows.
