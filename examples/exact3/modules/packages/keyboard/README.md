# @exact/keyboard in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN, K_PIN and RUST_TREE set. Use `./check.sh bench` for paired timings.

## Interface and ownership

The native module maps to native.lsrk. Enum tags follow declaration order for keyboard curves. Error tags are listed in schema.lsrk. Borrowed text uses UTF-8 and lengths use u32. Each instance owns its state. A host completion belongs only to the issuing instance.

Rust item | K counterpart | Ownership
---|---|---
PACKAGE_ID and schema() | kb_id and kb_schema | immutable K data, caller owns returned ModuleSchema
KeyboardReducer (Default, Clone, L1Reducer.initial_state and step) | kb_reduce and kb_text | K selects state changes and ordered effects, doubles own external state
KeyboardCurve, KeyboardMetrics (visible, height_px, duration_ms, curve, focused_field_id)|kb_session slot and payload|K selects latest, adapter lends string backing
KeyboardSession.new, push_metrics, set_accessory_items, accessory_items, drain_on_frame, destroy|kb_session|K owns pending, deadline and destruction, accessor borrows items
native.KeyboardEdge.dismiss_keyboard, push_metrics, drain_on_frame, set_accessory_items, accessory_items, destroy, is_destroyed|kb_session and kb_native requests|host supplies edge
RealKeyboardEdge.new, dismiss_count and KeyboardEdge implementation|kb_session|K owns dismiss count and hidden metrics
HostReply|kb_native|done and pending tags
KeyboardNativeHost.new_real, new, edge, is_destroyed, observe_metrics, on_display_frame, emitted_metrics, set_accessory_items|kb_native|K advances clock and emits, Rust lends edge and JSON views
KeyboardNativeHost.dismiss, resume, take_reply, destroy|kb_queue, kb_wake and kb_native|K consumes request IDs, door owns leases
KeyboardNativeHost.run_canonical_scenario|kb_scenario|K sequences fixture
keyboard_metrics_json|kb_metrics|K projects wire fields

## Execution boundary

K owns the single pending observation, deadline arithmetic, frame drain, history length, destruction, dismissal count, wake order, and one-shot reply slots. The session takes eleven u64 cells and the native host takes two. Queue cell zero is the live count and the remaining cells carry request IDs. An insertion into a full queue returns zero without publication. kb_wake advances a u32 cursor through the supplied wake list and returns one-based positions for admitted completions.

Rust holds the focused string, accessory vector, typed JSON history and error payloads. These backing stores must stay live while Rust accessors borrow them. The adapter grows buffers, converts the public Rust enum and value types, calls the supplied KeyboardEdge and ModuleDoor, and supplies the canonical scenario inputs. Real dismissal has no resources, so the queue tests use synthetic admission and duplicate wakes.

The adapters preserve the public Rust signatures and serde derives. They decode the immutable K descriptor into ModuleSchema. The caller supplies disjoint, initialized backing for the specified widths, discards unpublished scratch after a trap and releases storage after the last borrow. Each package is checked independently with the other registry packages left intact. Coverage is partial wherever these typed projections and host-owned allocations remain.

## Reproduction

Use the pinned Rust toolchain, Python 3, Node, Clang, the Wasm linker and kmutate. The driver can use rustc's bundled Wasm linker. It joins the K files in filename order and builds an optimized static library with Lean. It compiles the oracle in a scratch mirror with Cargo offline and locked, checks committed vectors, runs three-arm parity and Wasm, then tests mutations. The final step swaps only the mirror's two library source files, links generated bindings and reruns the oracle, unchanged tests and exact-module-registry. The driver restores the mirror on exit.

`./check.sh replay` runs the committed K vectors and private checks on Wasm for mutation sampling. Only the full command writes evidence. `./check.sh bench` prints alternating pairs and writes baseline.json. Use the raw samples for comparisons.

## Scaffolding

File | Lines
---|---:
check.sh | 7
oracle/main.rs | 106
oracle/adapter/lib.rs | 157
oracle/adapter/native.rs | 261
oracle/run.py | 223
oracle/wasm.cjs | 11
oracle/bench.rs | 30
oracle/private.lsrk | 144
oracle/vectors.txt | 38
oracle/mutations.txt | 15

These counts are excluded from the port. Compiler bindings, binaries and scratch workspaces stay outside source control.
