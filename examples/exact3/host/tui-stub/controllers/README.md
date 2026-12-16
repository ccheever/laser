# Surface and wire

Both files use synchronous K commands over the real Ibex VM. See the
[public interface](../README.md), [group inventory](../GROUPS.tsv)
and [coverage](coverage.csv). The build imports the frozen descriptors
and shared rows unchanged from scratch siblings.

| Rust entry | K implementation and ownership |
| --- | --- |
| wire::source_signature | tui_signature selects the first matching TuiSignature in a borrowed Plan. The caller takes the parameter IDs. |
| decode_call_args_to_js | tui_args decodes one value and supplies adjacent sibling ranges. tui_wire_batch chooses conversion, retention, output and release of each argument. |
| encode_js_result_to_plan_bytes | tui_wire_action checks kind, depth and finite numbers. tui_wire_walk requests fields and children in schema order and releases temporary roots on success and failure. tui_wire_emit writes each reply extent. |
| Errors during either conversion | tui_wire_debug formats the rejected Plan value. tui_wire_note builds errors, including the path of a failed child. The VM renders its own JS values. |
| surface_js::install_surface_tui_api, clear_surface_tui_api | tui_surface_boot and tui_surface_context direct installation, publication and teardown. tui_surface_field selects keys, opcodes and property order. |
| Surface native methods | tui_surface_route chooses the next effect. tui_surface_option and tui_surface_buffer accept property and buffer loans. tui_frame and tui_surface_mount validate input. tui_surface_step chooses when to submit and wake. |
| set_surface_reload_state, dispose_surface_listeners_for_gen | tui_surface_step owns the active generation and staging flag. tui_surface_entry publishes a bucket, presence bit and UTF-8 loan. tui_surface_add publishes a listener after successful insertion. tui_surface_take selects retirements and survivor order before the first deletion. |
| dispatch_capabilities_changed, dispatch_surfaces_changed, dispatch_surfaces_presented | tui_surface_event selects the next item and listener, captures the initial length and processes callback failures. tui_surface_list chooses lookup, allocation and publication of listener arrays. |

Each active wire call retains a six-word traversal frame. The adapter
lends storage and performs requested heap, atom and root operations.
It reads the original schema tables. The surface session owns a
generation table and the corresponding listener loans. Terminal owns
committed frame bytes, geometry and acknowledgments. Clearing a session
drops its loans. The adapter holds the VM handles for their lifetime.
The installation script takes imports and two VM opcodes from the
original source and replaces every method body in a private checkout.

Run `./check.sh` here for the six original replays and the controller
suite. The [root check](../check.sh) also rebuilds stock observations,
links the adapter, runs Wasm and compares the live VM traces. It tests
both skipping and replacing each surface and wire export. To seed
mutations of the controller files, run `./check.sh mutate` here with
an optional module name. For timing and peak memory run
`./check.sh surface-bench` at the crate root.
See [research.md](research.md) for the workloads and limitations.
