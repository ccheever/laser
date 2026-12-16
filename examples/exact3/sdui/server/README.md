# Exact SDUI server in Laser K

Experimental partial port of exact-sdui-server. The table maps the Rust
API to K operations and layouts, including methods combined in one
operation. See coverage.csv for the evidence level per file. Re-exports
in lib.rs share the underlying mappings. K entry points borrow input
slices. The caller retains storage across calls, grows it on capacity
refusal and discards unpublished output on a trap. Indices and lengths
are u32. Byte counts and identities are u64. The low half of a packed
string span stores the start and the high half stores the length.

## Interface and state owners

### lib

The root declares ten modules and 42 re-exports. It defines no bodies or
storage. The join list in `order` exposes each module. For each re-export
`oracle/exports.tsv` identifies the public function or constant in one of
the two joined K units. A type maps to the entry that consumes or produces
its representation. The check reads the Rust root and verifies both sets
against those units. Behavioral coverage belongs to each defining module.

### contract_screen

Lowering context owns parent links and slot deduplication. Bundle holds screen and manifest.

| Rust | Current counterpart or remaining owner |
|---|---|
| `ContractScreenBundle` | Outputs of ss_compile_plan_to_screen, materialized in Rust |
| `ContractScreenBundle::session` | Session initialized from compiled rows |
| `ContractScreenBundle::rust_slot_constants` | ss_compiled_screen_generate_rust_slot_constants |
| `ContractScreenBundle::typescript_sdk` | ss_envelope_manifest with slots |
| `compile_plan_to_screen` | `ss_compile_plan_to_screen` |

### demo

Builder owns each generated payload. Caller retains session.

| Rust | Current counterpart or remaining owner |
|---|---|
| `ARTIFACT_CSP` | `SS_ARTIFACT_CSP` |
| `demo_manifest` | `ss_demo_manifest` |
| `demo_envelope_digest` | `ss_demo_envelope_digest` |
| `compile_demo_screen` | `ss_compile_demo_screen` |
| `build_screen_x3rs` | ss_compile_demo_screen and ss_screen_template_compile |
| `build_screen_x3rs_stream` | ss_demo_stream |
| `compile_demo_screen_session` | ss_compile_demo_screen, Rust initializes the session |
| `demo_screen_slot_updates` | `ss_demo_screen_slot_updates` |
| `build_screen_x3rs_push_frames` | ss_demo_delta with compiled frame buffers |
| `build_mortgage_x3wd` | `ss_build_mortgage_x3wd` |
| `build_quiz_x3wd` | `ss_build_quiz_x3wd` |
| `build_math_diagram_payload` | `ss_build_math_diagram_payload` |
| `build_pendulum_artifact_html` | `ss_build_pendulum_artifact_html` |

### diagnostics

Call owns matching and diagnostics. Report owns previews and errors.

| Rust | Current counterpart or remaining owner |
|---|---|
| `CANONICAL_OPS` | `SS_CANONICAL_OPS` |
| `CANONICAL_NODE_KINDS` | SW_KINDS |
| `CANONICAL_NUM_FMTS` | SW_FMTS |
| `CANONICAL_CHART_MARKS` | SW_MARKS |
| `CANONICAL_CELL_KINDS` | `SS_CANONICAL_CELL_KINDS` |
| `FORBIDDEN_NON_TEXT_SINKS` | `SS_FORBIDDEN_NON_TEXT_SINKS` |
| `allowed_fields_for_op` | `ss_allowed_fields_for_op` |
| `JsonlDiagnostic` | ss_diagnostic and ss_describe, Rust owns the public struct |
| `JsonlDiagnostic::new` | ss_diagnostic and ss_describe, Rust owns the public struct |
| `is_within_one_edit` | `ss_is_within_one_edit` |
| `suggest_closest` | `ss_suggest_closest` |
| `format_did_you_mean` | `ss_format_did_you_mean` |
| `suggest_field` | `ss_suggest_field` |
| `widget_schema_card` | `ss_widget_schema_card` |
| `DryRunReport` | Six report words plus preview spans and a Rust error list |
| `dry_run_widget` | `ss_preview_storage` and `ss_preview_scan` call the line compiler and `ss_dry_run_widget` |

### diagram

Layout call owns ID index, rank queue, positions, ordered labels and vector bytes.

| Rust | Current counterpart or remaining owner |
|---|---|
| `MAX_DIAGRAM_NODES` | `SS_MAX_DIAGRAM_NODES` |
| `MAX_DIAGRAM_EDGES` | `SS_MAX_DIAGRAM_EDGES` |
| `DiagramKind` | Tags 0, 1, 2 |
| `DiagramKind::from_name` | `ss_diagram_kind_from_name` |
| `DiagramNode` | Counted UTF-8 node pairs followed by edge triples |
| `DiagramEdge` | Counted UTF-8 node pairs followed by edge triples |
| `DiagramSpec` | Counted UTF-8 node pairs followed by edge triples |
| `DiagramTextLabel` | Geometry bits and text spans from ss_layout_diagram |
| `DiagramLowering` | Geometry bits and text spans from ss_layout_diagram |
| `DiagramLowering::encode_labels_wire` | `ss_diagram_lowering_encode_labels_wire` |
| `layout_diagram` | ss_layout_diagram and ss_diagram_message |

### expr_parser

Parser owns tokens, depth and expression nodes. Context lends symbol tables.

| Rust | Current counterpart or remaining owner |
|---|---|
| `ParseError` | Token and detail words plus ss_formula_error |
| `ParseCtx` | Borrowed names, offsets and context words |
| `parse_formula` | `ss_parse_formula` |
| `parse_interp` | ss_parse_formula with interp enabled |

### jsonl

Compiler owns version, line, maps, frames and staged patches. Publish on validation.

| Rust | Current counterpart or remaining owner |
|---|---|
| `StreamFrame` | Frame bytes and cumulative degraded count |
| `JsonlCompiler` | ss_jsonl_new initializes 1,825 directory words, caller provides heaps |
| `JsonlCompiler::new` | ss_jsonl_new initializes 1,825 directory words, caller provides heaps |
| `JsonlCompiler::degraded_calcs` | ss_jsonl_counter field 0 |
| `JsonlCompiler::line_no` | ss_jsonl_counter field 1 |
| `JsonlCompiler::version` | ss_jsonl_counter field 2, initialized to 1 |
| `JsonlCompiler::feed_line` | ss_jsonl_feed_line_checked and ss_wire_error |
| `JsonlCompiler::feed_line_checked` | ss_jsonl_feed_line_checked and ss_wire_error |
| `JsonlCompiler::compile_document` | ss_jsonl_compile_document |

### math

Parser owns tokens, stack and tree. Encoder owns temporary path segments.

| Rust | Current counterpart or remaining owner |
|---|---|
| `MAX_TEX_INPUT_BYTES` | `SS_MAX_TEX_INPUT_BYTES` |
| `parse_tex_to_math_ast` | `ss_parse_tex_to_math_ast` |
| `compile_tex_to_wire` | `ss_compile_tex_to_wire` |
| `lower_math_rules_to_vector` | `ss_lower_math_rules_to_vector` |

### push

Hub owns channel epochs, history, session and delivery order. Host supplies entropy and executes queue operations.

| Rust | Current counterpart or remaining owner |
|---|---|
| `MAX_HISTORY` | `SS_MAX_HISTORY` |
| `MAX_SUBSCRIBER_QUEUE` | `SS_MAX_SUBSCRIBER_QUEUE` |
| `PushSubscription` | ss_listen and ss_push_replay with a host mpsc receiver |
| `PushHub` | K channel directory, ring and listener state with Rust handles |
| `PushHub::new` | ss_push_hub_with_epoch and host entropy and storage |
| `PushHub::with_epoch` | `ss_push_hub_with_epoch` |
| `PushHub::epoch` | ss_push_hub_with_epoch and host entropy and storage |
| `PushHub::attach_session` | ss_channel_enter and ss_push_epoch, Rust installs the session |
| `PushHub::update_session` | ss_screen_session_diff and ss_push_record with host locking |
| `PushHub::snapshot_stream_for_channel` | ss_push_shortcut and ss_screen_session_checkpoint_deltas |
| `PushHub::channel_epoch` | ss_channel_find and Rust epoch accessor |
| `PushHub::publish_skeleton` | ss_channel_enter and ss_push_epoch, Rust installs the session |
| `PushHub::publish_delta` | ss_push_publish_delta with ss_push_overrides and ss_push_record |
| `PushHub::send_keepalive` | ss_fanout with wire keepalive bytes |
| `PushHub::subscribe` | ss_channel_enter, ss_push_replay and ss_listen |
| `PushHub::subscriber_count` | ss_channel_find and listener state word 0 |

### sdk

Manifest owns ordered signatures. Builder owns node order and deferred slots. URL checks borrow text.

| Rust | Current counterpart or remaining owner |
|---|---|
| `ComponentSignature` | Ordered manifest words and string pool |
| `EnvelopeManifest` | Ordered manifest words and string pool |
| `EnvelopeManifest::from_plan` | `ss_envelope_manifest_from_plan` |
| `EnvelopeManifest::envelope_digest` | ss_envelope_manifest with emit_ts disabled |
| `EnvelopeManifest::generate_typescript_sdk` | ss_envelope_manifest with emit_ts enabled |
| `EnvelopeManifest::generate_typescript_sdk_with_slots` | ss_envelope_manifest with emit_ts enabled |
| `validate_first_party_url` | ss_validate_first_party_url and ss_url_message |
| `ScreenBuilder` | ss_builder_new, ss_builder_append and editable node and frame tapes |
| `ScreenBuilder::new` | ss_builder_new, ss_builder_append and editable node and frame tapes |
| `ScreenBuilder::column` | ss_builder_add kind 0 |
| `ScreenBuilder::row` | ss_builder_add kind 1 |
| `ScreenBuilder::text` | ss_builder_add kind 4 |
| `ScreenBuilder::button_server_action` | ss_builder_add kind 6 |
| `ScreenBuilder::island` | ss_builder_add kind 128 |
| `ScreenBuilder::deferred_slot` | ss_builder_add kind 129 |
| `ScreenBuilder::try_encode_init` | `ss_screen_builder_try_encode_init` |
| `ScreenBuilder::encode_init` | ss_screen_builder_try_encode_init with Rust unwrap |
| `ScreenBuilder::try_encode_skeleton` | `ss_screen_builder_try_encode_skeleton` |
| `ScreenBuilder::encode_skeleton` | ss_screen_builder_try_encode_skeleton with Rust unwrap |
| `ScreenBuilder::try_encode_slot_delta` | `ss_screen_builder_try_encode_slot_delta` |
| `ScreenBuilder::encode_slot_delta` | ss_screen_builder_try_encode_slot_delta with Rust unwrap |

### template

Template owns tree and styles. Compiled screen retains initial values. Session commits validated changes and sequence together.

| Rust | Current counterpart or remaining owner |
|---|---|
| `NamedSlotMap` | Slot name spans and ordinal pairs |
| `TemplateError` | ss_error_code, ss_template_error and ss_template_display |
| `StyleSpec` | Six optional name spans |
| `StyleSpec::to_preset` | `ss_style_spec_to_preset` |
| `ScreenNode` | Preorder forest of 12-word rows, initially empty |
| `NodeScope` | Preorder forest of 12-word rows, initially empty |
| `NodeScope::push` | ss_scope_append operation 10 |
| `NodeScope::column` | ss_scope_append operation 0 |
| `NodeScope::row` | ss_scope_append operation 1 |
| `NodeScope::card` | ss_scope_append operation 2 |
| `NodeScope::text` | ss_scope_append operation 3 |
| `NodeScope::slot_text` | ss_scope_append operation 4 |
| `NodeScope::slot_kpi` | ss_scope_append operation 5 |
| `NodeScope::button` | ss_scope_append operation 6 |
| `NodeScope::slot_button` | ss_scope_append operation 7 |
| `NodeScope::island` | ss_scope_append operation 8 |
| `NodeScope::deferred_slot` | ss_scope_append operation 9 |
| `ScreenTemplate` | Preorder forest of 12-word rows, initially empty |
| `ScreenTemplate::new` | Preorder forest of 12-word rows, initially empty |
| `ScreenTemplate::from_root` | ss_scope_append operation 10 |
| `ScreenTemplate::column` | ss_scope_append operation 0 |
| `ScreenTemplate::row` | ss_scope_append operation 1 |
| `ScreenTemplate::card` | ss_scope_append operation 2 |
| `ScreenTemplate::compile` | `ss_screen_template_compile` |
| `CompiledScreen` | ss_screen_template_compile output with Rust frame storage |
| `CompiledScreen::generate_rust_slot_constants` | `ss_compiled_screen_generate_rust_slot_constants` |
| `CompiledScreen::encode_stream_with_deltas` | `ss_compiled_screen_encode_stream_with_deltas` |
| `CompiledScreen::encode_stream_with_delta` | ss_compiled_screen_encode_stream_with_deltas, selected frame flags |
| `CompiledScreen::encode_delta_stream` | ss_compiled_screen_encode_stream_with_deltas, selected frame flags |
| `ScreenSession` | ss_session_seed binds initial value spans by public ordinal |
| `ScreenSession::new` | ss_session_seed binds initial value spans by public ordinal |
| `ScreenSession::compiled` | Rust accessor of retained session data |
| `ScreenSession::skeleton_id` | Rust accessor of retained session data |
| `ScreenSession::seq` | Rust accessor of retained session data |
| `ScreenSession::diff` | `ss_screen_session_diff` |
| `ScreenSession::checkpoint_deltas` | `ss_screen_session_checkpoint_deltas` |

## Ownership boundaries

The implementation builds as two K units. The main library joins the
modules listed in `order`. The second unit joins the request parser,
transport, diagnostic and parser messages, scoped template storage and channel
directory. Its copy of base text uses a local symbol prefix to avoid
duplicate exports. Both build without reading the Rust tree. The Rust
oracle reads pinned inputs and builds the test programs separately.

* K decides which rows, nodes, frames and byte spans become visible.
  Heap growth and release of backing vectors are the ABI caller's job.
  The compiler stages edits past committed offsets and the scoped
  builder checks child counts before appending any subtree.
* ss_jsonl_storage measures the line count and width in K and sizes the
  lent heaps. ss_preview_scan compiles each line and copies rejected names,
  causes and suggestions before the next line reuses the rejected spans.
  The error list uses five words per row. The status selects the renderer
  in ss_describe. The last committed directory remains authoritative for
  patch suggestions. Invalid series and calc patch formulas preserve the
  parser tape in unused arena words. The renderer uses an 8 KiB scratch
  buffer for the inner cause. Longer causes remain outside the guarantee.
* ss_session_seed reads K lowering output and the current public name map.
  Anonymous nodes stay out of the session. Both the initial and current
  tapes use the same ordinal order. Rust materializes the public map.
* ss_site_store and ss_site_lookup maintain two sorted span directories
  over binary file contents and UTF-8 policies. ss_site_apply validates
  candidate HTML, injects assets and replaces rows. Rust traverses the OS
  directory and invokes exact_static_web::build. Errors, URL messages and
  field lists with a static lifetime use an immutable projection of K
  literals after every call. The generated adapter keeps no result cache.
* A formula uses the front of its word tape for operands and the back
  for pending operators. The adapter provides four words per input
  byte plus eight. A precedence frame moves its operand block once.
  The capability manifest uses in-place heap sort with source-order
  tie breaking, then collapses duplicate action signatures.
* The push directory assigns stable one-based handles. Its compressed
  binary trie needs three header words and five u32 words per name.
  The ninth bit at each byte distinguishes a prefix from an embedded NUL.
  The ring retains replay handles and returns evictions. Fanout requests one send at a
  time, consumes its result and selects the retained handle positions.
  Rust owns the locks, entropy, queue endpoints, live channel objects and
  backing buffers. K requests the lock with ss_push_start, selects
  the transaction with ss_push_locked and consumes its completion with
  ss_push_complete. Host shutdown closes the handles.
* K parses request lines, normalizes headers and computes route and
  response decisions. ss_boot and ss_listener_step select listener
  operations. ss_stage issues build and file requests. ss_site_policies
  selects assets for injection and response headers. ss_site_integrity
  computes the client script SHA-256 and base64 in K. Rust implements the
  static web build, directory traversal and I/O, and still assembles the
  application context and several response bodies.
* The adapter retains Rust public types, executes Rust closures,
  materializes public editable vectors, packs Plan fields and translates
  errors. Some diagnostics lack the original detail. The adapter
  rehydrates the demo payload into a serde_json Value. User-defined
  template deserialization still uses Rust. The Rust surface retains
  serde derives for ScreenNode, StyleSpec, JsonlDiagnostic and DryRunReport.
* An API accepting a Rust str borrows validated UTF-8. Raw request line
  input and the URL boundary validate bytes. URL status 0 is success,
  1 an invalid character, 2 a production scheme error and 3 a malformed
  authority. Internal tapes require the producer's layout invariants.

## Numerical comparisons

Finite outputs are compared bit for bit, including signed zeros. No
case requires a particular NaN payload or sign. The rule-limit case
passes a NaN as input and compares the refusal text. Any NaN result
requires comparison by class. The 2,080 legal state angles compare
against libm 0.2.16. The platform library comparison is recorded
separately. See evidence.json for the host and measurement.

## Running

Run `./check.sh` here with LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, RUST_TREE,
CARGO_TARGET_DIR, LASER_CACHE_DIR and RUSTUP_TOOLCHAIN. Rust is pinned
to 1.100.1. The runner needs the offline Cargo cache, Python 3, Node,
Clang, the Wasm linker and the pinned Lean checker. It writes build
outputs under CARGO_TARGET_DIR, with isolated release artifacts and
release LTO disabled for the standalone rustc links. The oracle records
no live HTTP traffic. Each vendored base file must match the newest
published snapshot. The check reports each match and rejects edits or
older versions before building.

* `./check.sh` reharvests reference answers, checks for vector drift,
  verifies both targets, runs optimized native, ASan/UBSan, Pilot and
  Wasm, checks seeded mutations and runs the original Cargo tests.
  `evidence.json` is written only after success. `record` explicitly
  regenerates the main vector file when adding Rust inputs. The support
  harness separately uses the record argument to oracle/http_checks.py.
* `./check.sh seeds` runs the separate kmutate sample. It tries the
  sampled fault with seed 1 in each implementation file, with the
  positive differential suite for that file as its control. See
  `oracle/kmutate.tsv` and `mutation-survivors.tsv`. `./check.sh all`
  runs that sample and the full differential and integration check.
  Pass selected module names to `./check.sh seeds hints patch` to replace
  only those results. `oracle/kmutate-pins.tsv` stores the compiler and
  source, joined test program, vendor tree and combined SHA-256 digests
  for every row. A change to a file’s vectors or tests
  also requires resampling that file.
* `./check.sh bench` records alternating release samples on the 14
  first-party URL cases, plus a Rust control and process peak RSS.

The runner copies the pinned workspace to scratch and leaves the tests
unchanged. The control runs the original Rust bodies first. Its answers
must lack every required K observation. With the adapter installed, each
entry from `oracle/adapter/observed.txt` must appear after its native call.
Additional comparisons in `oracle/adapter/probe.rs` run separately against
the original and adapted public API. Each named probe must call its
own entries from `probes.tsv`. The generator checks the count of native
parser calls and error renderings around every formula and interpolation.
The generated comparison also exercises each shared Rust projection
with two distinguishable inputs. The original argument reaches the
adapter, then the test binding gives K the other argument. The answer
must match the reference on the second input. A separately compiled
generic variant for each entry calls K and substitutes the first Rust
answer. The runner requires exit 41 and that entry's rejection message.
See `oracle/controls.rs` and `oracle/adapter/challenge.py`.
The example probe uses temporary files with a nested path, binary bytes,
a non-string policy and an absent file. Its control uses the original
policy loop. The overlay must call K for collection, policy parsing,
publication and lookup. Repeated field, URL and error requests must
re-enter the native bindings.
These extra cases do not increase the original Cargo test count.
The replayed rows also require a call on every named test thread in that
file. The calls map records these invocations. The test count comes from
the host run and the original test declarations.
A passing conditional web or device test does not establish that its
optional external portion executed. There is no dependent in the pinned
workspace. Rung 3 remains open. See AUDIT-RESPONSE.md for the review history.

## Generated comparisons

The optimized Rust harness in `oracle/grammar.rs` calls the unmodified
crate and the generated bindings. It exercises one million seeded cases
per entry, with individual comparisons for URLs, diagram kinds and cyclic flowchart layouts, query
decoding, host selection, request parsing, negotiation, formulas,
interpolation, TeX ASTs and wire output, JSONL lines, whole documents,
previews, policy maps and binary site directories. Generated session
updates compare entire delta frames, including both signed zeros,
infinities and subnormals. A NaN payload is compared by class. The rejection checks compare all the
public fields for generated patch, style, node expression and series
diagnostics. It compares the public wire error on line
refusal and checks the message and byte location for JSON syntax errors.
The documents used for full preview comparison are valid and
sealed. Exact malformed-input diagnostics remain partial. Text inputs
follow the Rust str contract. Raw request inputs also cover lone bytes,
truncation and invalid UTF-8. Repetitions at short boundary cases are
intentional. A difference reports the failing input. The seed, entry
list and completed iteration count are recorded in evidence.json.

## Mutation review

The committed `oracle/kmutate.tsv` has one sampled fault for each
implementation file. types.lsrk contains declarations only. The command
uses a fresh copy, joins the selected suites from that copy and runs
Laser tests. `oracle/kmutate-review.tsv` preserves the larger development
sample, including its original source lines, elapsed times and follow-up
tests. Those locations predate some edits. A sample cannot certify that
every possible mutation will be rejected.

## Size

| Source | Lines |
|---|---:|
| K implementation | 6,785 |
| Vendored K, including unused modules | 38,338 |
| Rust oracle and timing | 4,012 |
| K replay helpers | 919 |
| K private regression tests | 467 |
| Python runner | 587 |
| JavaScript runner | 11 |
| Shell entry | 21 |
| Rust adapter | 3,399 |
| Python adapter | 382 |

Only the first row counts toward the port. These counts exclude generated
bindings, captured vectors, tables and the scratch copy of the reference.

## Scaling checks

The generated stage also checks five sizes from 100 to 5,000. It
validates every word of a left-associated addition chain, inserts and
retrieves shared-prefix channel names, checks duplicate handles and
verifies the manifest order for descending theme keys. The medians of
five runs in nanoseconds appear in `oracle/scaling.csv`. Wall-clock time
is informational on a shared machine.
