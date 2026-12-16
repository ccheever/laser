# Runtime fixture replay

This group owns the nine test rows in [coverage.csv](coverage.csv).
The [plan](../PLAN.md) keeps the Rust assertions and support modules as
the reference. All nine rows are fixture replays. Rung 2 covers the
captured inputs and comparisons below. See [research](research.md)
for the parts that still need Rust and [evidence](evidence.json) for
results.
No production CLI symbol belongs to this group.

## Case interface

Each Rust test name labels an ordered set of records in
`oracle/vectors.jsonl`. K test names use `test_cli_runtime_cases_` with
the operation and trace offset or the source ordinal. The source order
comes from oracle/replay.py. Duplicate inputs keep their own positions.
The harness owns case names, raw input files,
expected responses and assertions. K owns the replay's decisions and
temporary storage within one invocation. A completed observation holds
no pointers. On refusal discard unpublished storage and release all
loans. Opaque plan, source and engine revisions stay pinned by their
producer until the last query returns.

| Rust module or entry | K interface | State |
| --- | --- | --- |
| behavior::exact_runner, conditional_description_uses_the_runner_region_links | cli_runtime_scene | Revision lends ordered nodes and child IDs, K selects the second detail and reads its geometry |
| behavior::conditional_attribute_selection | cli_runtime_selection | Map supplies the base XST and selection document, K publishes the sealed bytes |
| behavior::duo_lab | cli_tests_json, cli_runtime_device | K handles tokens, device steps and JSON, Rust checks hosts and step counts |
| it::calls, it::calls::values, it::fns | cli_compile_begin, cli_compile_resume, cli_runtime_preorder, cli_runtime_lookup | Compiler owns plan or errors, runner owns successive snapshots, replay selects properties and actions |
| it::function_graph | ct_checks_cycles | Type checker owns traversal and first cycle on a borrowed declaration graph |

## Support surface

These are test doubles with no standalone test cases. Their Rust API
remains in the oracle. Names below describe the corresponding replay
surface or pending producer requests. Unexercised helpers have no K
entry point. Re-exported foreign items retain their producer's ABI.

| Rust item in core_runner | K counterpart or requested producer | Owner |
| --- | --- | --- |
| Mono::measure, from_plan_viewport | Engine setup and measurement completion | Engine holds plan, links, viewport and platform |
| ControlValue::{Text,Checked,Number}, From for &str, String, bool and f64 | Event payload cells | Caller lends text and numbers |
| KeyboardEvent::chord, ScrollEvent, Event::{key,scroll_payload,of_host_kind} | Host event input | Runner owns parsed payload and errors |
| Event variants, Advanced, RunnerError, CommitReceipt | Dispatch and clock completions | Runner owns status, turns, layout flag and receipts |
| PendingRequest, Command, CollectionSnapshot, IntersectDue, Carried | Ordered effect, snapshot and store rows | Runner retains active tickets and router, caller owns drained rows |
| Runner::{boot,boot_stored,boot_carrying}, engine, data | ce_sample on boot | Case owns runner lifetime, engine owns revisions |
| plan, kernel, kernel_mut, core_node, roots, data, data_ref, site_of, handlers | Snapshot queries | Runner lends current graph and data |
| bind_roles, set_full_evaluation, top_layer | Empty operation | No change |
| collections, intersect_due, intersect_delivered | Preorder queries and receipt | Snapshot owns views |
| host_root, store_changed, host_go, host_back, take_router_change, carry, set_surface_record | Navigation and refresh requests | Runner owns prior URL, top, notification and carried slots |
| slot, derive, resource, resource_args, head, inactive, handlers_of, journal | ce_snapshot_named on root slots and derives, remaining metadata reads stay in Rust | Engine and snapshot lend values |
| now_ms, timer_due_ms, wants_frames, present_frames, frame, advance_timed, advance, land_then | Time requests | Runner owns presentation flag, engine owns deadlines |
| viewport, page, root_font_size, host_root_font_size, set_root_font_size, set_display_scale, set_viewport, set_preferences, set_bold_text, set_page, set_fold | ce_sample on resize, other device changes stay in Rust | Runner owns viewport and page, kernel owns style environment |
| take_commands, take_requests, pending, holds, fulfill | ce_drain_session_commands on take_commands, remaining queue operations stay in Rust | Runner consumes capabilities and pending work |
| act, dispatch | ce_snapshot_named, ce_dev_style_snapshot_map_back, ce_dispatch_node_event | Engine owns evaluation, runner refreshes kernel |
| agent::{state,tree,node,logs} | Inspection request | Caller owns JSON, runner lends snapshot |
| FailureCode, Answer, CallOrigin, DataError, DataSource, Dispatch, FailureKind, Outcome, Overlaid, Reply, Request, RequestOut, Response, Store, Work, Write | Data seam leases | Data provider |
| time, Launch, Place, WallTime, vm, Items, Value | Time and plan leases | Origin and plan providers |
| BuildAuthority, Delivery, Page, Contrast, Fold, Posture, Preferences, Viewport, AnalysisViewport, TIMER_FIRE_LIMIT | Analysis leases | Plan analysis |
| bridge, icon_of, decorations, design, Head, uses, Capability, Uses | Plan view leases | Plan kernel helpers |
| Frame, Kernel, NodeRef, Offer, SortedMap, TestKernel, TestNodeRef, ViewId | Re-exports below | Kernel |

| Rust item in test_kernel | K counterpart or requested producer | Owner |
| --- | --- | --- |
| ViewId, Frame, SortedMap, Kernel, NodeRef | u32 ID, frame row, ordered pairs, tree lease, node loan | Snapshot |
| Offer::{MAX_CONTENT,definite}, width, height | Layout offer | Caller lends two f32 values |
| TestKernel::{with_monospace,new,from_tree}, tree, roots, export | Tree setup and inspection | Kernel owns tree and frame cache |
| node, node_by_key, resolve_id, find_by_test_id, find_first_by_test_id, find_by_id | cli_runtime_preorder, cli_runtime_lookup and ID queries | Kernel lends node and property rows |
| select_choices, select_chosen | Selection query | Style tree |
| env, set_env, set_segments, set_root_font_size, set_display_scale, set_bold_text, bold_text, compute_layout | Environment and layout requests | Kernel owns environment, bold flag and frames |
| TestNodeRef::{frame,key,id,node_type,parent,is_root,props,style}, children, child_nodes | Snapshot rows and edges | Kernel retains tree through final read |
| source_of, starts, says, computed, computed_row, computed_style, text_color, color_scheme_dark, is_inline_run | Computed-style queries | Style tree |

## How to run

Source the lane environment and run `./check.sh`. Outside a lane, set
LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, K_PIN, EXACT3_PIN, RUST_TREE,
CARGO_TARGET_DIR and the pinned Rust toolchain. Use absolute paths.
The runner needs offline Cargo dependencies, Python 3, Node, Clang,
kmutate and the K toolchain. Cargo uses --offline --locked. The check
puts all staging under CARGO_TARGET_DIR/runtime-cases and keeps the
reference checkout intact.

| Command | Result |
| --- | --- |
| `./check.sh build` | Build the eleven native libraries with Lean from K sources alone |
| `./check.sh replay` | Replay committed vectors on all three arms and run the exported Wasm cases |
| `./check.sh differential` | Also regenerate and compare the Rust trace, tokens and seeds, run both million-input generators and verify mutation receipts |
| `./check.sh` | Also run the original suites, compare traces and exercise missing-binding and stock-answer controls |
| `./check.sh bench` | Repeat seven paired million-query batches over the same eight-node scene |
| `./check.sh capture` | Stage a new Rust trace and compressed token vectors under the work directory |

The default check writes `$CARGO_TARGET_DIR/runtime-cases/evidence.json`.
The tracked copy records the audited run. The check keeps all new
output in scratch, including bench.csv, capture data and refreshed
receipts under sweep/oracle. The build and replay modes work with
RUST_TREE unset. The default check refuses a new failing test,
target or changed abort and records the stock suite errors even when
the two failure sets agree. A green comparison alone gives no rung 3
credit. Stock and adapted logs and recovery output stay under the work
directory.

## Scope and ownership

The local K files total 92 lines. The harness has 1,410 lines including
check.sh, the Rust capture and generators, orchestration, replay K and
Wasm runner. The scratch adapter has 416 more lines under oracle/adapter.
These counts exclude data files, generated bindings, vendor and the
other groups’ existing adapters. Scaffolding and dependencies receive
no source credit.

Rust pins the plan and revision and lends typed rows for each query.
The host translates wire IDs into storage ordinals. K owns an arena
stack for the tree walk, follows ordered links, skips missing entries
and fills the visit order. A capacity failure returns -1, malformed
links return -2 and a failed arena push returns -3. Popping the local
stack and leaving the call releases all traversal state.
K selects the next text pass and checks terminal or refused requests.
K resolves the scene's first two-child node and looks up the second
child by ID. The test-ID query returns an ordered list and the first
text span. Only successful outputs are published. Short storage returns
-1 and invalid key or row input returns -2. Pools for row values come
from typed Rust strings. A failed call discards its entire output.
K keeps no cross-case handles. The caller releases storage when the
assertions complete. Full compilation and runner evaluation still
require Rust. See [the integration notes](NOTES.md).


## Audit controls

The main adapter contains only replacements. Once the suites finish,
a separate control build wraps each local call site. A changed K answer
must alter a Rust assertion or a pre-retry observation. Returning the
original Rust body after that K call must mask the difference, which
fails the altered-answer check. Controls for shared producer bindings
exercise individual early returns. The integrated tests retain their
original assertions.

Scene words are opaque bits, including signed zeros. They undergo no
floating-point arithmetic. Valid viewport samples compare exact binary32
values. Invalid input dimensions and fonts are the engine provider's
responsibility. The local queries produce no computed NaN values.
