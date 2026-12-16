# Web expressions

The group implements the expressions rows of [the web plan](../PLAN.md).
The table describes the interface target, including the open work below. [Coverage](coverage.csv) records the implemented subset.
Run `./check.sh` with the port environment and RUST_TREE pointing at the pinned workspace.
Use `./check.sh k` for standalone replay and `./check.sh bench` for paired measurements.

| Rust surface | K surface | Owner and lifetime |
|---|---|---|
| expr::Disposition, opcode, function | WebDisposition, web_expr_disposition | K owns constant forms and refusal reasons by wire number |
| Scope including flags, command_site, component_def, enclosing_kept, with_command_args | WebExprScope, web_expr_scope | Caller retains plan handles and the frame table for the lexical walk |
| Scope::next, with, in_region, at_arm, owner, shift | web_expr_scope, web_expr_frames and WebExprScope.shift. Arm construction remains Rust | Scope owns ordered frames and visibility |
| Scope::slot, values, uses_route_frames, frame_region, only_item_frame, in_region_scope, row_item, item | web_expr_scope, web_expr_frames and web_expr_outer_reads | K resolves names, returns outer reads to facts |
| expr, lower, collect, collect_with_sites, CollectedError | web_expr_read, web_expr_schedule, web_expr_finish, web_expr_errors, WebCollectedError | K owns operand, local, choice and callback stacks and ordered diagnostic deltas. Caller publishes results |
| finite, DeriveFacts, capture_thunk, constant, id_text, indexed, navigation_hints, any_finite_alternative | web_expr_finite, analysis and alternatives providers in lower | Lower owns finite evidence and analysis. Expression reader consumes facts |
| call_can_refuse, call_check, CallCheck, checked_concat, concat_fits, function_helper, Helper, Helpers | lower call and helper tables, WebHelpers | Lower owns helper definitions, caller merges bits |
| printer::print, conditional, primitive_arity, primitive | web_expr_print, web_expr_conditional, web_expr_arity, web_expr_primitive | Writer owns substitution cursor, output is caller scratch |
| merge_entries, unprojected_payload, resource_failure, resource_value, literal, optional_result | web_expr_merge, web_expr_payload, web_expr_literal, web_expr_optional | Reader owns entry flags, bindings and text spans |
| fold_function, event_arguments, joins_strings, check_list, ordered_instruction, can_refuse | web_expr_fold, web_expr_arguments, web_expr_join, web_expr_list, web_expr_ordered, web_expr_refuses | Eval supplies value operations. K selects guards and emission order |
| page_read, request_expr, page_budget, call | web_expr_page, web_expr_read, web_expr_budget, web_expr_call | Page scope owns budget, helpers and trap deltas |
| scripts::finite_helper, SCRIPT_START, script | web_expr_finite_helper, WEB_SCRIPT_START, web_expr_script, web_expressions_piece | K assembles bytes from head, helper and encoder provider results |
| dataset::collect_dataset, collect_native_props, definitions | web_dataset_program, web_dataset_collect, web_dataset_emit, web_dataset_definitions, web_dataset_pairs | K owns key checks, field order, omissions and object bytes |
| guarded_dataset_resources, guard_resource_turn | web_dataset_plan, web_dataset_guarded, web_dataset_turn, web_dataset_guard_runtime | K selects roots, follows dependencies and rewrites runtime |
| project_record, Scope::{Off,Live,Layout,NativeView}, live, enabled, string, group, lower_group | web_dataset_project, web_dataset_scope, web_dataset_group, web_dataset_emit | K owns stack projection and source ranges |
| Word, surface_colors, snapshot_words | web_dataset_has_colors, web_dataset_color, web_dataset_color_value, web_dataset_plan and web_expressions_group | K scans the plan string table. Rust retains general layout and snapshot publication |
| dataset::format::text | web_dataset_text | K unwraps one option and owns scalar formatting and NUL refusal |
| number_rows::wire | web_number_rows, web_expressions_piece | K selects hook, checks uniqueness and emits retained-row helper and body |

All production items are internal to the Rust crate. Reexports stay with their defining
groups. Tests, including their public fixture helpers, stay Rust. Synchronous writers
borrow validated UTF-8 and an exclusive destination. Only a nonnegative length publishes
a prefix. See the web plan for capacity, encoding and tag errors. Private jobs release
their temporary storage on exit. No handle survives the call.

## Implemented boundary

The complete writers cover number_rows.rs, expr_script.rs and
dataset-format.rs. Rust retains the publication, census, compiled
plan and external helper providers. The partial reader owns expression
and callback stacks, lexical name resolution, primitive and selected
call emission, constant conversions and refusal codes. It decodes the
plan's original bytecode. Read [NOTES.md](NOTES.md) for the shared
frame and fact tables and numbering agreed with lower. The shared WebScope, WebExpr and WebCollectedError
are the lead's declarations. They are not redeclared here.

* The adapters send scripts, hook sources and dataset strings larger
  than 1 MiB in bounded UTF-8 windows. web_expressions_piece returns the
  consumed byte count and the next field or hook count. K keeps partial
  anchors for the next window and checks uniqueness across all windows.
  Scripts visit the prefix, head, helpers, encoder and suffix in K order.
  On a late error the host discards all unpublished bytes. Growth of the
  common destination stops at the ABI maximum.
* `web_expr_read` borrows code, facts and names, then flags, frame shift,
  output scratch, three u32 metadata cells and the destination. Facts are
  one byte string per instruction with an optional empty suffix. Encode
  each byte length as little-endian u32. A string fact carries its bytes,
  a slot or record carries its decimal index or width, a guarded derive
  carries its name then NUL and a provider body. Frame names alternate
  item and index in lexical order. A blank name is unbound.
* Low flag bits select routed names, mutation state, page eligibility and
  timer clock. Values 16, 32 or 48 select live, native or layout emission
  on a terminal NativeProps. Ordinary successes report helper bits,
  value flags and scratch length. Group results replace value flags with
  field count. On a refusal only the error status is stable. A negative
  result never publishes scratch.
* `web_dataset_emit` accepts triples of key, kind digit and payload.
  The modes are scalar, omitted, live JS, refused scalar and nonliteral
  key. `web_dataset_constant` decodes a string map in scratch and returns
  -9 to request the live path. web_dataset_pairs returns the same decoded
  keys and values as a sorted sequence of span pairs. Ordinary fields
  still use the Rust lowerer to register paint effects. The joined
  web_dataset_collect validates each triple with the edits provider.
  Pass one parsed-shadow bit per field. It returns sorted, distinct CSS
  spans and the JS object. On a domain error the set contains earlier
  accepted rules, with the field index in meta[1] and part in meta[3].
  web_dataset_program accepts the bytecode, facts, frames and low four
  scope bits, then the registry bits, expression and field buffers,
  rule bytes and spans, metadata and output. It runs the expression
  reader before admission and publishes only after both succeed.
  Discard all scratch on -1. The lower-level writer assumes admission.
  `web_dataset_status` checks both option jumps and `web_dataset_reads`
  scans one reachable body. The flat worklist web_dataset_walk remains a
  differential target. The linked adapter uses web_dataset_plan.
* `web_dataset_plan` consumes the lead's [view and code tables](../shared/adapter/plan_view.rs).
  Mode 0 takes a packed code span. Mode 1 selects visible Dataset
  bindings, respecting router and resource guards. Mode 2 computes
  the gate and status bits for turn recovery. K follows baked paths,
  skips recognized Text status bindings, includes region and derive
  spans and expands each visible handler's action and arguments.
  Mode 3 takes the active owner's seeds and returns reached slot ids.
  K expands the argument, gate, each and pagination spans by calling
  the [active walk provider](../active/walk.lsrk). Scratch holds the
  roots, resource spans, running ends, stack and result words. Retry
  -1 with more space. A malformed table or bytecode returns -3.
  The host supplies baked ordinals, the resource slot count and raw
  rows. K also scans the string table for literal color properties.
  The native constant map is decoded in K. Ordinary dataset maps still
  use Rust serde_json for the path with paint side effects. Rust
  retains constant evaluation, layout lowering and snapshot collection.
* `web_expr_scope` writes names, routed item/index accesses, visible
  values or a slot. `web_expr_outer_reads` returns ordered ancestor edges.
  `web_expr_policy` consults lower for call refusals and takes a derive
  refusal fact. `web_expr_page_call` and `web_expr_budget` write stepped
  calls and a shared counter. `web_expr_arguments` takes parameter names,
  ordered argument JS and numeric/guarded bits. It owns finite checks and
  nesting. The caller merges the finite-helper delta.

The K branch merger preserves a binding when the two sources compare
equal. It emits two assignment suffixes for staged branches. K selects
ordering, page counters, deferred writes and final stack shape. Rust
still constructs arm and component frames, folds general calls, creates
alternative and style evidence, issues diagnostic handles and executes
the action loop. The caller still provides those paths in Rust.
Neither this API nor the adapter replaces the whole web crate.

## Reproduction

Provide LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
K_PIN, EXACT3_PIN and the pinned Rust toolchain in the environment.
Set RUST_TREE to the disposable reference for checks that use Rust.
The default check compares a fresh Cargo harvest with committed vectors,
verifies the lead join, builds both targets, replays the vectors, samples
mutations and runs the focused suite, library, dependent, integration
targets in batches, the publication matrix and doc tests. It retains
the raw exits and matches failed test names to stock Rust controls.
It rejects new failures, incomplete suites and any focused failure.
A stock failure still prevents promotion to rung 3.

`./check.sh k` needs no Rust source. `./check.sh combined` checks the
lead's sanitize, facts, edits, lower, active walk and expressions join. Only this
join includes paint.lsrk, which calls web_part_rule from edits. `./check.sh mutate` uses
kmutate with one worker, up to 40 seeded changes per file and the
development Wasm build first. A surviving variant must also pass release
Wasm with Lean. Reuse requires matching compiler, assembly, scripts,
vectors, vendor and result digests. Passing stems explicitly forces
those files to run. The mutation counts describe samples. `./check.sh focused` additionally traces
the test bindings on this Linux Cargo build layout after the target and
library have been built. The full Cargo trace is in oracle/calls.json. A focused relink writes
oracle/calls-focused.json. On a busy
shared target the optional oracle/quick.py links the private harvest
against the pinned Cargo test dependencies without waiting for an active
Cargo invocation. The full clean command uses Cargo directly.
The generated comparison links the joined library, including edits.
After building this library, ./check.sh controls-linked repeats the
comparison with the cached Cargo test dependencies on Linux.
The reference test binary is located through Cargo's JSON artifacts.
The resource patch differential also runs via `./check.sh compare-turns`
after the native library is built. The full check verifies that both original build assemblies match
the current mutation manifest. It replays the final Wasm probes on both
artifacts and records their hashes and counts in oracle/wasm-replay.json.
Use `./check.sh wasm` to repeat this last measurement.
The generated comparison uses the original plan APIs, template printer,
serde_json, quote, text, status and hook implementations as references.
The adapter has no serde derives. Number results here are text, including
the canonical string for the NaN class. Numeric inputs retain raw bits
including both signed zeros. The controls first require the unchanged
bindings to pass, then return success without writing output at each
tested binding and require a failing result from that same comparison.

The scaffold contains 486 Rust adapter lines and 3,628 harness lines
including check.sh, Python, Rust, Node and K replay source. Counts exclude
test data, generated bindings, evidence and diagnostics.
