# keyboard port study

## What moved to K

The stream specialization has been removed. kb_stream restores DoorRow from a pending token and deadline, executes the vendored door_latest transition and copies the resulting fields back. K keeps only the payload handle between calls. Both arena pushes are checked before committing. The live stream tests include headless clock saturation, graphical coalescing and an idle drain.

Four mutations initially survived after switching to the vendored stream. The new budget probe forces failure on the first or the second allocation. A later change falsified the transition result after a refused push. Session checks now verify that failed push, drain and dismissal preserve the pending frame. Destruction clears the indexed state directly without allocating. kb_slots selects the append, replace and removal indices for a typed payload. kb_wake consumes admitted IDs in order. The real dismissal declares no resources, so queued and duplicate wakes need synthetic checks. The original negative cost-law edge still accumulates observations as intended. The generator compares keyboard_metrics_json and the reducer with the original crate, including max-width numeric fields, Unicode focus and unknown operations.

## Friction

An older Wasm backend rejected a local arena with an undeclared LaserArena identifier. Update 5 made it possible to replace the temporary one-slot implementation with the actual door stream.

## Remaining boundary

K drives the door stream, retained slot indices and reducer dispatch. Rust owns serde for KeyboardCurve and KeyboardMetrics and lends typed string views. The caller's serializer and deserializer are open generic Rust types. The minimal reproducer is repro/serde.lsrk. Concrete schema bytes and operation replies are owned by K. The adapter converts typed Rust values and borrows backing from its caller. The README describes which storage each side lends. The generic derives leave lib.rs partial.

## Updated checks

The build used Laser 91ed8193ec878057442a32463ff2c33e4a7b57be and rustc 1.100.1 (20ddd0171 2026-11-25). Every vendored base file matched snapshot 006 (25 copies). The silent-results audit checked the joined sources for unresolved names, duplicate declarations, byte comparisons, signed slices, floating arithmetic and oversized locals. No package was named by the published silent findings. There is no floating-point math in these operations.

Lean approved 56 sites with 67 residual. Residual bounds and arithmetic checks remain active. The reference and adapted harnesses agree on 38 committed vectors, including the descriptor. Native release, forced sanitizers, Pilot and Wasm passed 49 cases each. The optimized side-by-side generator recorded 1,000,000 metrics, 1,000,000 reducer. The comparisons share inputs from a seeded corpus. The generator starts with seed 1172.

All 19 targeted changes were refused. The sampler refused 120 of 120 changes with seed 1 and up to 40 changes per implementation file. No sampled change survived. This sample cannot establish exhaustiveness. The original Rust tests passed 8 cases. The dependent registry passed 41 with 23 ignored. Only this package was replaced for that run. In a separate binary the test driver returned early before each of 11 generated package calls in turn and required a failing test and the named skip diagnostic. Failure injection never changes the original test source.

## Paired baseline

The workload runs 4,096 graphical frames with 32 pushes each. Both executables use the optimized Cargo host-dev profile. Seven alternating pairs after warmup gave equal checksums. The Rust median was 793,813 ns. K with its adapter took 1,129,324 ns (1.42 times Rust). Median process peak RSS was 2,428 KiB for Rust and 2,432 KiB for K. The process reads VmHWM after the loop. This includes startup and libraries. The raw samples in baseline.json reflect contention on a shared machine.
