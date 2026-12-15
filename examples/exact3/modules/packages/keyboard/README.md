# @exact/keyboard in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for paired timings.

## Interface and ownership

Native items follow the native module entry. Borrowed text uses UTF-8 and lengths use u32. Each instance owns its state. A host completion belongs only to the issuing instance.

Rust item | K counterpart | Ownership
---|---|---
PACKAGE_ID and schema() | kb_schema | immutable K data, caller owns returned ModuleSchema
KeyboardReducer (Default, Clone, L1Reducer.initial_state and step) | kb_reduce | K selects state changes and ordered effects, doubles own external state
KeyboardCurve, KeyboardMetrics (visible, height_px, duration_ms, curve, focused_field_id)|kb_session slot and payload|K selects latest, adapter lends string backing
KeyboardSession.new, push_metrics, set_accessory_items, accessory_items, drain_on_frame, destroy|kb_session|K owns pending, deadline and destruction, accessor borrows items
native.KeyboardEdge.dismiss_keyboard, push_metrics, drain_on_frame, set_accessory_items, accessory_items, destroy, is_destroyed|kb_session and kb_native requests|host supplies edge
RealKeyboardEdge.new, dismiss_count and KeyboardEdge implementation|kb_session|K owns dismiss count and hidden metrics
HostReply|kb_native|done and pending tags
KeyboardNativeHost.new_real, new, edge, is_destroyed, observe_metrics, on_display_frame, emitted_metrics, set_accessory_items|kb_native|K advances clock and emits, Rust lends edge and JSON views
KeyboardNativeHost.dismiss, resume, take_reply, destroy|kb_queue and kb_native|K consumes request IDs, door owns leases
KeyboardNativeHost.run_canonical_scenario|kb_scenario|K sequences fixture
keyboard_metrics_json|kb_metrics|K projects wire fields
