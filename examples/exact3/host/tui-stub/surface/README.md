# Surface and wire

The lead owns these two files. See the [interface](../README.md) and
the [group inventory](../GROUPS.tsv). The [coverage](coverage.csv)
records the incremental port. The frozen declarations are imported
unchanged from a scratch sibling of each consumer.

| Rust | K target and owner |
| --- | --- |
| wire::source_signature | tui_signature selects the first matching TuiSignature in a borrowed Plan. The caller owns the returned parameter IDs. |
| decode_call_args_to_js, encode_js_result_to_plan_bytes | tui_args and tui_reply order conversion and enforce Plan kind and depth constraints. The VM owns transient roots. The caller receives the completed result. |
| surface_js::install_surface_tui_api, clear_surface_tui_api | tui_surface_step creates and retires a session. The VM retains shared methods, arrays and the bound unsubscribe function. |
| set_surface_reload_state, dispose_surface_listeners_for_gen | tui_surface_step and tui_surface_take own the active generation, staging and stable listener retirement order. |
| dispatch_capabilities_changed, dispatch_surfaces_changed, dispatch_surfaces_presented | TuiSurface selects the event and listener set. Terminal owns committed geometry, frames and acknowledgments. The VM supplies the listener array and performs JS calls. |
