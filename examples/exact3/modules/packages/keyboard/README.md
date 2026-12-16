# @exact/keyboard in Laser K

Run `./check.sh` for integration, `./check.sh k-only` without the Rust source tree and `./check.sh bench` for paired timings. See Reproduction below for inputs and outputs.

## Interface and ownership

The native module maps to native.lsrk. Enum tags follow declaration order for keyboard curves. Error tags are listed in schema.lsrk. Borrowed text uses UTF-8 and lengths use u32. Each instance owns its state. A host completion belongs only to the issuing instance.

Rust item | K counterpart | Ownership
---|---|---
PACKAGE_ID and schema() | kb_id and kb_schema | immutable K data, caller owns returned ModuleSchema
KeyboardReducer (Default, Clone, L1Reducer.initial_state and step) | kb_reduce and kb_text | K selects state changes and ordered effects, doubles own external state
KeyboardCurve, KeyboardMetrics (visible, height_px, duration_ms, curve, focused_field_id)|kb_session slot and payload|K selects latest, adapter lends string backing
KeyboardSession.new, push_metrics, set_accessory_items, accessory_items, drain_on_frame, destroy|kb_session and kb_stream with door_latest|K owns pending, deadline and destruction, accessor borrows items
native.KeyboardEdge.dismiss_keyboard, push_metrics, drain_on_frame, set_accessory_items, accessory_items, destroy, is_destroyed|kb_session and kb_native requests|host supplies edge
RealKeyboardEdge.new, dismiss_count and KeyboardEdge implementation|kb_session|K owns dismiss count and hidden metrics
HostReply|kb_native|done and pending tags
KeyboardNativeHost.new_real, new, edge, is_destroyed, observe_metrics, on_display_frame, emitted_metrics, set_accessory_items|kb_native|K advances clock and emits, Rust lends edge and JSON views
KeyboardNativeHost.dismiss, resume, take_reply, destroy|kb_slots, kb_queue, kb_wake, kb_close and kb_native|K consumes request IDs, door owns leases
KeyboardNativeHost.run_canonical_scenario|kb_scenario and kb_fixture|K sequences fixture
keyboard_metrics_json|kb_metrics|K projects wire fields

## Execution boundary

The session has eleven u64 cells. K stores the current metrics, a focused-field handle, accessory count, dismissal count, clock mode, pending token and deadline. It restores the pending token and deadline into the vendored door_latest row for one operation. Two checked arena pushes precede publication. The host lends the typed strings. Destruction discards the slot and accessories without allocating.

The native host has two u64 cells for time and history length. Each queue carries the live count in its first cell. kb_slots selects append, replace or the exact indices for a swap and removal. kb_wake advances the supplied cursor through admitted wakes and returns a one-based index. kb_close releases the two queue lengths before edge and door teardown. Published history stays accessible. The host lends typed result and history buffers, services the edge and calls the door. Synthetic checks exercise delayed admissions because real dismiss requests no resources.

The adapter retains generic Serialize and Deserialize for KeyboardCurve and KeyboardMetrics. This leaves lib.rs partial. The compiler probe is in repro/serde.lsrk. The descriptor and concrete replies originate in K. Rust converts wire bytes to the consumer's ModuleSchema and JSON values. Inputs use disjoint, initialized buffers. Borrowed data must stay live through the last access. Discard unpublished work on a trap.

A requested accessory count outside u32 returns false without publishing. The queue allocation includes the count word and one free slot. Both must fit the ABI before resizing. The adapter checks the size and the output indices when it projects a Rust view. The audit uses synthetic lengths to exercise the limit without a multigigabyte allocation.

The generated bindings check borrowed slice lengths against u32. An unrepresentable extent at an infallible host interface fails explicitly before conversion. The checks cover the ABI limits with synthetic lengths. They make no claim about Rust parity on objects whose storage exceeds the K addressable range.

## Reproduction

Use the shared environment with `LASER`, `LASER_LEAN_CHECK`, `K_PIN` (or `LASER_PIN`), `EXACT3_PIN` and the pinned Rust toolchain. Set `RUST_TREE` to the reference checkout or use `EXACT3_BASE`. The runner uses Python 3.9 or newer, Node, Clang, the system or bundled Wasm linker, Cargo offline and locked and kmutate. The benchmark uses the host time executable. Set `CARGO_TARGET_DIR` and `LASER_CACHE_DIR` to reuse scratch directories. The runner creates temporary storage if needed.

The checkout can be read-only. The full check writes `evidence.json` and the benchmark writes `baseline.json` under `$CARGO_TARGET_DIR/oracle-keyboard`. The driver prints the result path. The committed records are snapshots of successful runs. To rebuild the K library and run all fixed and private checks independently, use `./check.sh k-only`. This clears both Rust source variables and reads the committed K files, including vendored dependencies. All modes except isolated mutation replay compare every vendored base file with the latest published snapshot.

The optimized generator links the original crate and the adapter side by side. It reports the seed-dependent input on a difference. Lean checks the release library and Wasm build. The version 2 test report must name the complete replay file and every expected test. It must report success on native release, ASan/UBSan and Pilot. Node runs the same cases on Wasm. The integration pass replaces the two package implementation files only in the mirror and checks the original test bytes, package tests and exact-module-registry. A second test binary first runs unchanged. For each exported package binding it then injects an early error and separately corrupts a successful return after K writes the buffers. Both trials must fail a test that reached that binding. A timeout or missing diagnostic fails the check. The original integration counts exclude this extra binary.

The mutation runner copies the K implementation, linked vendor inputs, vectors and private checks to a standalone test directory. Each fault runs `./check.sh replay` against that copy on Wasm. The driver retains each recorded sample with its original compiler pin while its source and replay fingerprints match. A changed replay triggers a fresh sweep. Set `RESWEEP=1` to force it. The benchmark runs one warmup pair followed by seven alternating measured pairs.

## Scaffolding

File | Lines
---|---:
check.sh | 9
oracle/main.rs | 107
oracle/adapter/lib.rs | 161
oracle/adapter/native.rs | 289
oracle/generate.rs | 121
oracle/queue.rs | 62
oracle/audit.rs | 20
oracle/run.py | 410
oracle/wasm.cjs | 11
oracle/bench.rs | 23
oracle/private.lsrk | 202
oracle/vectors.txt | 38
oracle/mutations.txt | 19
repro/serde.lsrk | 4

These counts are excluded from the port. Generated bindings, binaries and the scratch workspace stay outside source control.
