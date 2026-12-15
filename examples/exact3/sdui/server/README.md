# Exact SDUI server in Laser K

Experimental port of exact-sdui-server at the lane pin. The table specifies
the intended interface. See coverage.csv for what actually runs. Until a
row lands Rust retains every listed responsibility. Re-exports in lib.rs
refer to the same entry points. Public fields travel under their Rust names
in their enclosing data, with optional values represented by presence tags.
Strings are checked UTF-8 slices, indices and lengths u32, total bytes and
identities u64. Borrowed inputs expire at return. The caller releases output
storage and publishes only successful prefixes. K owns internal cursors,
allocation and refusal decisions. A trap invalidates the unpublished call.

## Interface and state owners

### contract_screen

Lowering context owns parent links and slot deduplication. Bundle holds screen and manifest.

| Rust | Proposed K |
|---|---|
| `ContractScreenBundle` | `SsContractScreenBundle` |
| `ContractScreenBundle::session` | `ss_contract_screen_bundle_session` |
| `ContractScreenBundle::rust_slot_constants` | `ss_contract_screen_bundle_rust_slot_constants` |
| `ContractScreenBundle::typescript_sdk` | `ss_contract_screen_bundle_typescript_sdk` |
| `compile_plan_to_screen` | `ss_compile_plan_to_screen` |

### demo

Builder owns each generated payload. Caller retains session.

| Rust | Proposed K |
|---|---|
| `ARTIFACT_CSP` | `SS_ARTIFACT_CSP` |
| `demo_manifest` | `ss_demo_manifest` |
| `demo_envelope_digest` | `ss_demo_envelope_digest` |
| `compile_demo_screen` | `ss_compile_demo_screen` |
| `build_screen_x3rs` | `ss_build_screen_x3rs` |
| `build_screen_x3rs_stream` | `ss_build_screen_x3rs_stream` |
| `compile_demo_screen_session` | `ss_compile_demo_screen_session` |
| `demo_screen_slot_updates` | `ss_demo_screen_slot_updates` |
| `build_screen_x3rs_push_frames` | `ss_build_screen_x3rs_push_frames` |
| `build_mortgage_x3wd` | `ss_build_mortgage_x3wd` |
| `build_quiz_x3wd` | `ss_build_quiz_x3wd` |
| `build_math_diagram_payload` | `ss_build_math_diagram_payload` |
| `build_pendulum_artifact_html` | `ss_build_pendulum_artifact_html` |

### diagnostics

Call owns matching and diagnostics. Report owns previews and errors.

| Rust | Proposed K |
|---|---|
| `CANONICAL_OPS` | `SS_CANONICAL_OPS` |
| `CANONICAL_NODE_KINDS` | `SS_CANONICAL_NODE_KINDS` |
| `CANONICAL_NUM_FMTS` | `SS_CANONICAL_NUM_FMTS` |
| `CANONICAL_CHART_MARKS` | `SS_CANONICAL_CHART_MARKS` |
| `CANONICAL_CELL_KINDS` | `SS_CANONICAL_CELL_KINDS` |
| `FORBIDDEN_NON_TEXT_SINKS` | `SS_FORBIDDEN_NON_TEXT_SINKS` |
| `allowed_fields_for_op` | `ss_allowed_fields_for_op` |
| `JsonlDiagnostic` | `SsJsonlDiagnostic` |
| `JsonlDiagnostic::new` | `ss_jsonl_diagnostic_new` |
| `is_within_one_edit` | `ss_is_within_one_edit` |
| `suggest_closest` | `ss_suggest_closest` |
| `format_did_you_mean` | `ss_format_did_you_mean` |
| `suggest_field` | `ss_suggest_field` |
| `widget_schema_card` | `ss_widget_schema_card` |
| `DryRunReport` | `SsDryRunReport` |
| `dry_run_widget` | `ss_dry_run_widget` |

### diagram

Layout call owns ID index, rank queue, positions, ordered labels and vector bytes.

| Rust | Proposed K |
|---|---|
| `MAX_DIAGRAM_NODES` | `SS_MAX_DIAGRAM_NODES` |
| `MAX_DIAGRAM_EDGES` | `SS_MAX_DIAGRAM_EDGES` |
| `DiagramKind` | `SsDiagramKind` |
| `DiagramKind::from_name` | `ss_diagram_kind_from_name` |
| `DiagramNode` | `SsDiagramNode` |
| `DiagramEdge` | `SsDiagramEdge` |
| `DiagramSpec` | `SsDiagramSpec` |
| `DiagramTextLabel` | `SsDiagramTextLabel` |
| `DiagramLowering` | `SsDiagramLowering` |
| `DiagramLowering::encode_labels_wire` | `ss_diagram_lowering_encode_labels_wire` |
| `layout_diagram` | `ss_layout_diagram` |

### expr_parser

Parser owns tokens, depth and expression nodes. Context lends symbol tables.

| Rust | Proposed K |
|---|---|
| `ParseError` | `SsParseError` |
| `ParseCtx` | `SsParseCtx` |
| `parse_formula` | `ss_parse_formula` |
| `parse_interp` | `ss_parse_interp` |

### jsonl

Compiler owns version, line, maps, frames and staged patches. Publish on validation.

| Rust | Proposed K |
|---|---|
| `StreamFrame` | `SsStreamFrame` |
| `JsonlCompiler` | `SsJsonlCompiler` |
| `JsonlCompiler::new` | `ss_jsonl_compiler_new` |
| `JsonlCompiler::degraded_calcs` | `ss_jsonl_compiler_degraded_calcs` |
| `JsonlCompiler::line_no` | `ss_jsonl_compiler_line_no` |
| `JsonlCompiler::version` | `ss_jsonl_compiler_version` |
| `JsonlCompiler::feed_line` | `ss_jsonl_compiler_feed_line` |
| `JsonlCompiler::feed_line_checked` | `ss_jsonl_compiler_feed_line_checked` |
| `JsonlCompiler::compile_document` | `ss_jsonl_compiler_compile_document` |

### math

Parser owns tokens, stack and tree. Encoder owns temporary path segments.

| Rust | Proposed K |
|---|---|
| `MAX_TEX_INPUT_BYTES` | `SS_MAX_TEX_INPUT_BYTES` |
| `parse_tex_to_math_ast` | `ss_parse_tex_to_math_ast` |
| `compile_tex_to_wire` | `ss_compile_tex_to_wire` |
| `lower_math_rules_to_vector` | `ss_lower_math_rules_to_vector` |

### push

Hub owns channel epochs, history, session and delivery order. Host supplies entropy and executes queue operations.

| Rust | Proposed K |
|---|---|
| `MAX_HISTORY` | `SS_MAX_HISTORY` |
| `MAX_SUBSCRIBER_QUEUE` | `SS_MAX_SUBSCRIBER_QUEUE` |
| `PushSubscription` | `SsPushSubscription` |
| `PushHub` | `SsPushHub` |
| `PushHub::new` | `ss_push_hub_new` |
| `PushHub::with_epoch` | `ss_push_hub_with_epoch` |
| `PushHub::epoch` | `ss_push_hub_epoch` |
| `PushHub::attach_session` | `ss_push_hub_attach_session` |
| `PushHub::update_session` | `ss_push_hub_update_session` |
| `PushHub::snapshot_stream_for_channel` | `ss_push_hub_snapshot_stream_for_channel` |
| `PushHub::channel_epoch` | `ss_push_hub_channel_epoch` |
| `PushHub::publish_skeleton` | `ss_push_hub_publish_skeleton` |
| `PushHub::publish_delta` | `ss_push_hub_publish_delta` |
| `PushHub::send_keepalive` | `ss_push_hub_send_keepalive` |
| `PushHub::subscribe` | `ss_push_hub_subscribe` |
| `PushHub::subscriber_count` | `ss_push_hub_subscriber_count` |

### sdk

Manifest owns ordered signatures. Builder owns node order and deferred slots. URL checks borrow text.

| Rust | Proposed K |
|---|---|
| `ComponentSignature` | `SsComponentSignature` |
| `EnvelopeManifest` | `SsEnvelopeManifest` |
| `EnvelopeManifest::from_plan` | `ss_envelope_manifest_from_plan` |
| `EnvelopeManifest::envelope_digest` | `ss_envelope_manifest_envelope_digest` |
| `EnvelopeManifest::generate_typescript_sdk` | `ss_envelope_manifest_generate_typescript_sdk` |
| `EnvelopeManifest::generate_typescript_sdk_with_slots` | `ss_envelope_manifest_generate_typescript_sdk_with_slots` |
| `validate_first_party_url` | `ss_validate_first_party_url` |
| `ScreenBuilder` | `SsScreenBuilder` |
| `ScreenBuilder::new` | `ss_screen_builder_new` |
| `ScreenBuilder::column` | `ss_screen_builder_column` |
| `ScreenBuilder::row` | `ss_screen_builder_row` |
| `ScreenBuilder::text` | `ss_screen_builder_text` |
| `ScreenBuilder::button_server_action` | `ss_screen_builder_button_server_action` |
| `ScreenBuilder::island` | `ss_screen_builder_island` |
| `ScreenBuilder::deferred_slot` | `ss_screen_builder_deferred_slot` |
| `ScreenBuilder::try_encode_init` | `ss_screen_builder_try_encode_init` |
| `ScreenBuilder::encode_init` | `ss_screen_builder_encode_init` |
| `ScreenBuilder::try_encode_skeleton` | `ss_screen_builder_try_encode_skeleton` |
| `ScreenBuilder::encode_skeleton` | `ss_screen_builder_encode_skeleton` |
| `ScreenBuilder::try_encode_slot_delta` | `ss_screen_builder_try_encode_slot_delta` |
| `ScreenBuilder::encode_slot_delta` | `ss_screen_builder_encode_slot_delta` |

### template

Template owns tree and styles. Compiled screen retains initial values. Session commits validated changes and sequence together.

| Rust | Proposed K |
|---|---|
| `NamedSlotMap` | `SsNamedSlotMap` |
| `TemplateError` | `SsTemplateError` |
| `StyleSpec` | `SsStyleSpec` |
| `StyleSpec::to_preset` | `ss_style_spec_to_preset` |
| `ScreenNode` | `SsScreenNode` |
| `NodeScope` | `SsNodeScope` |
| `NodeScope::push` | `ss_node_scope_push` |
| `NodeScope::column` | `ss_node_scope_column` |
| `NodeScope::row` | `ss_node_scope_row` |
| `NodeScope::card` | `ss_node_scope_card` |
| `NodeScope::text` | `ss_node_scope_text` |
| `NodeScope::slot_text` | `ss_node_scope_slot_text` |
| `NodeScope::slot_kpi` | `ss_node_scope_slot_kpi` |
| `NodeScope::button` | `ss_node_scope_button` |
| `NodeScope::slot_button` | `ss_node_scope_slot_button` |
| `NodeScope::island` | `ss_node_scope_island` |
| `NodeScope::deferred_slot` | `ss_node_scope_deferred_slot` |
| `ScreenTemplate` | `SsScreenTemplate` |
| `ScreenTemplate::new` | `ss_screen_template_new` |
| `ScreenTemplate::from_root` | `ss_screen_template_from_root` |
| `ScreenTemplate::column` | `ss_screen_template_column` |
| `ScreenTemplate::row` | `ss_screen_template_row` |
| `ScreenTemplate::card` | `ss_screen_template_card` |
| `ScreenTemplate::compile` | `ss_screen_template_compile` |
| `CompiledScreen` | `SsCompiledScreen` |
| `CompiledScreen::generate_rust_slot_constants` | `ss_compiled_screen_generate_rust_slot_constants` |
| `CompiledScreen::encode_stream_with_deltas` | `ss_compiled_screen_encode_stream_with_deltas` |
| `CompiledScreen::encode_stream_with_delta` | `ss_compiled_screen_encode_stream_with_delta` |
| `CompiledScreen::encode_delta_stream` | `ss_compiled_screen_encode_delta_stream` |
| `ScreenSession` | `SsScreenSession` |
| `ScreenSession::new` | `ss_screen_session_new` |
| `ScreenSession::compiled` | `ss_screen_session_compiled` |
| `ScreenSession::skeleton_id` | `ss_screen_session_skeleton_id` |
| `ScreenSession::seq` | `ss_screen_session_seq` |
| `ScreenSession::diff` | `ss_screen_session_diff` |
| `ScreenSession::checkpoint_deltas` | `ss_screen_session_checkpoint_deltas` |

## Modules and host

Each public module maps to its section. DiagramKind carries Flowchart, Sequence or State. ScreenNode carries Column, Row, Card, Text, Kpi, Button, Island or DeferredSlot. Display and serialization belong to K. The example host owns sockets, files and worker lifetimes. K should decide routing and response contents.

## Running

Source the lane environment and run `./check.sh` here. Use `./check.sh bench` for paired release timings of the first_party.rs URL set. Alternate order and compare results before reporting any times.

The URL entry returns 0 for success, 1 for invalid characters, 2 for
the production scheme error and 3 for a bad authority. It borrows the
input and allocates no heap. The first checkpoint has 140 Rust oracle
lines including timing, 106 runner lines and zero adapter lines.

Diagram inputs pack SsDiagramSpec node pairs followed by edge triples.
SsDiagramKind uses tags 0 through 2. The SsDiagramLowering label tape
holds dimension bits and count followed by x, y, width, height bits and
a text span for each SsDiagramTextLabel. See research.md for limits.
The scratch adapter compiles generated bindings separately and replaces
selected functions only. The original source tree remains the oracle.
