# Runtime fixture replay

This group owns the nine test rows in [coverage.csv](coverage.csv).
The [plan](../PLAN.md) keeps the Rust assertions and support modules as
the reference. The tables describe the interface, including planned
operations. The ledger distinguishes actual replay from pending work.
No production CLI symbol belongs to this group.

## Case interface

Each Rust test fn maps to `test_cli_runtime_cases_<module>_<case>` or
its numbered invocations. The harness owns case names, raw input files,
expected responses and assertions. K owns the replay's decisions and
temporary storage within one invocation. A completed observation holds
no pointers. On refusal discard unpublished storage and release all
loans. Opaque plan, source and engine revisions stay pinned by their
producer until the last query returns.

| Rust module or entry | K interface | State |
| --- | --- | --- |
| behavior::exact_runner, conditional_description_uses_the_runner_region_links | cli_runtime_scene | Revision lends ordered nodes and child IDs, K selects the second detail and reads its geometry |
| behavior::conditional_attribute_selection | cli_runtime_selection | Map owns XST, replay owns guard ranges, counts and winner checks |
| behavior::duo_lab | cli_tests_json, cli_runtime_device | Syntax owns declarations, projection owns JSON, fixture owns host and step counts |
| it::calls, it::calls::values, it::fns | cli_compile_begin, cli_compile_resume, cli_runtime_lookup | Compiler owns plan or errors, runner owns successive snapshots, replay selects properties and actions |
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
| Runner::{boot,boot_stored,boot_carrying}, engine, data | Boot request | Case owns runner lifetime, engine owns revisions |
| plan, kernel, kernel_mut, core_node, roots, data, data_ref, site_of, handlers | Snapshot queries | Runner lends current graph and data |
| bind_roles, set_full_evaluation, top_layer | Empty operation | No change |
| collections, intersect_due, intersect_delivered | Preorder queries and receipt | Snapshot owns views |
| host_root, store_changed, host_go, host_back, take_router_change, carry, set_surface_record | Navigation and refresh requests | Runner owns prior URL, top, notification and carried slots |
| slot, derive, resource, resource_args, head, inactive, handlers_of, journal | Value and metadata reads | Engine and snapshot lend values |
| now_ms, timer_due_ms, wants_frames, present_frames, frame, advance_timed, advance, land_then | Time requests | Runner owns presentation flag, engine owns deadlines |
| viewport, page, root_font_size, host_root_font_size, set_root_font_size, set_display_scale, set_viewport, set_preferences, set_bold_text, set_page, set_fold | Device requests | Runner owns viewport and page, kernel owns style environment |
| take_commands, take_requests, pending, holds, fulfill | Effect queue | Runner consumes capabilities and pending work |
| act, dispatch | Action and event requests | Engine owns evaluation, runner refreshes kernel |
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
| node, node_by_key, resolve_id, find_by_test_id, find_first_by_test_id, find_by_id | cli_runtime_lookup and ID queries | Kernel lends node and property rows |
| select_choices, select_chosen | Selection query | Style tree |
| env, set_env, set_segments, set_root_font_size, set_display_scale, set_bold_text, bold_text, compute_layout | Environment and layout requests | Kernel owns environment, bold flag and frames |
| TestNodeRef::{frame,key,id,node_type,parent,is_root,props,style}, children, child_nodes | Snapshot rows and edges | Kernel retains tree through final read |
| source_of, starts, says, computed, computed_row, computed_style, text_color, color_scheme_dark, is_inline_run | Computed-style queries | Style tree |

Run `./check.sh` with the port environment and `RUST_TREE` pointing to
the pinned workspace. Harness and adapter lines have no port credit.
