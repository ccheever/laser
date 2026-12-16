# Surface and wire

The lead owns these two files. See the [interface](../README.md) and
the [group inventory](../GROUPS.tsv). The [coverage](coverage.csv)
records the incremental port. The frozen declarations are imported
unchanged from a scratch sibling of each consumer.

| Rust | K target and owner |
| --- | --- |
| wire::source_signature | tui_signature selects the first matching TuiSignature in a borrowed Plan. The caller owns the returned parameter IDs. |
| decode_call_args_to_js, encode_js_result_to_plan_bytes | tui_args decodes raw Plan bytes and publishes sibling ranges. tui_wire_action admits each argument or reply and checks type, depth and finite numbers. tui_wire_emit writes canonical reply extents. Rust traverses VM values and owns roots, error formatting and the output loan. |
| surface_js::install_surface_tui_api, clear_surface_tui_api | tui_surface_field chooses names and opcodes. Rust installs and releases the VM session, shared methods, arrays and the bound unsubscribe function. tui_frame and tui_surface_mount validate input and tui_surface_step chooses when to submit and wake. |
| set_surface_reload_state, dispose_surface_listeners_for_gen | tui_surface_step and tui_surface_take own the active generation, staging and stable listener retirement order. |
| dispatch_capabilities_changed, dispatch_surfaces_changed, dispatch_surfaces_presented | TuiSurface selects the event and listener set. Terminal owns committed geometry, frames and acknowledgments. The VM supplies the listener array and performs JS calls. |


Run `./check.sh` here for the six focused K replays. The [root
check](../check.sh) also rebuilds the Rust observations, joins both lead
groups, links the adapter, runs Wasm and challenges each module. See
[research.md](research.md) for what the probes observe.

The additional controller suite runs with the focused check. To seed
mutations of the new files use `./check.sh mutate` in this directory,
optionally followed by a module name. Creation and route commands own
registration, typed bytes and the staging decision. The event frame
uses the shared surface listener request and the captured length.
The host owns the VM and terminal effects. The lifecycle probe also
checks callback exceptions, reentry and deletion during a reload.
