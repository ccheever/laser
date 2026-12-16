# Surface and wire

The surface group owns the two [coverage rows](coverage.csv) in the
[crate plan](../PLAN.md). This is the interface for the port. The
table includes work in progress. Coverage and evidence describe the
tested subset.

| Rust public entry | K entry and state owner |
| --- | --- |
| wire::source_signature | tui_signature scans borrowed Plan tables in order. The caller owns the returned parameter and result IDs. |
| wire::decode_call_args_to_js | tui_args owns decoding, arity, sibling spans, text and exact retry sizes. tui_wire_walk drives argument conversion and root lifetime through VM requests. |
| wire::encode_js_result_to_plan_bytes | tui_wire_walk owns child order, container scope and failure propagation. tui_wire_action checks type and depth. tui_wire_emit writes each canonical extent. The caller receives the bytes only on success. |
| surface_js::install_surface_tui_api | tui_surface_field selects keys, opcodes and property order. The VM owns the rooted registry, methods and bound unsubscribe function. |
| surface_js::clear_surface_tui_api | Session removal releases listener metadata and host references. VM root storage belongs to Ibex. |
| surface_js::set_surface_reload_state | tui_surface_step updates generation and staging. A native call snapshots both before coercion. |
| surface_js::dispose_surface_listeners_for_gen | tui_surface_add tags each successful registration. tui_surface_take selects and retires matching slots in order before VM deletion. |
| surface_js::dispatch_capabilities_changed | tui_surface_dispatch selects the capabilities array, snapshots length and orders listener calls and exception logging. |
| surface_js::dispatch_surfaces_changed | tui_surface_dispatch routes each geometry through the resize map in input order. |
| surface_js::dispatch_surfaces_presented | tui_surface_dispatch routes each acknowledgement through the presented map in input order. |

The native presentation methods use tui_surface_mount and tui_frame
for saturation, parsing and validation. tui_surface_step decides
staging, submission and wake. Terminal owns committed pixels, geometry
and acknowledgements. The VM performs heap operations, GC, coercion,
JS calls and exception inspection. The host supplies synchronous
storage loans and retains VM roots across calls.
