# keyboard port study

## What moved to K

The stream specialization has been removed. kb_stream restores DoorRow from a pending token and deadline, executes the vendored door_latest transition and copies the resulting fields back. K keeps only the payload handle between calls. Both arena pushes are checked before committing. The live stream tests include headless clock saturation, graphical coalescing and an idle drain.

Four mutations initially survived after switching to the vendored stream. The new budget probe forces failure on the first or the second allocation. A later change falsified the transition result after a refused push. Session checks now verify that failed push, drain and dismissal preserve the pending frame. Destruction clears the indexed state directly without allocating. kb_slots selects the append, replace and removal indices for a typed payload. kb_wake consumes admitted IDs in order. The real dismissal declares no resources, so queued and duplicate wakes need synthetic checks. The original negative cost-law edge still accumulates observations as intended. The generator compares keyboard_metrics_json and the reducer with the original crate, including max-width numeric fields, Unicode focus and unknown operations.

## Friction

An older Wasm backend rejected a local arena with an undeclared LaserArena identifier. Update 5 made it possible to replace the temporary one-slot implementation with the actual door stream.

## Remaining boundary

K drives the door stream, retained slot indices and reducer dispatch. Rust owns serde for KeyboardCurve and KeyboardMetrics and lends typed string views. The caller's serializer and deserializer are open generic Rust types. The minimal reproducer is repro/serde.lsrk. Concrete schema bytes and operation replies are owned by K. The adapter converts typed Rust values and borrows backing from its caller. The README describes which storage each side lends. The generic derives leave lib.rs partial.

## Independent audit

The added capacity probe checks 79 versus 80 bytes with both numeric fields at u32::MAX. Invalid slot counts include equality with the backing length and a value larger than u32::MAX. Rust checks the count word and free slot before resizing and reifies typed fields through checked conversions. A synthetic size test covers the maximum valid slot count and its successor.

See [the audit response](AUDIT-RESPONSE.md) for the reproduced failures, fixes and remaining limits. Laser 3214567e49a7c269f30b969994aa3e2fde1541a2 and rustc 1.100.1 (20ddd0171 2026-11-25) ran on Linux x86-64. All 25 vendored base files matched snapshot 007. The library build approved 56 sites and retained 67 runtime checks. The standalone run cleared both Rust source variables. Native release, ASan/UBSan, Pilot and Wasm each passed 50 tests.

The stock and adapted harvests agreed on 38 vectors. With seed 1172, the generator compared one million inputs in each category (metrics, reducer). Categories share inputs. The unchanged package passed 8 tests and the registry passed 41 with 23 ignored. The separate binding executable detected 11 early errors and 11 corrupted successful results.

The targeted replay refused 19 edits. Seed 1 refused 120 of 120 sampled edits. The K implementation, replay and joined kernel are unchanged. The three samples retain their Update 6 pin. The new contention test runs in the Rust harvest and binding probes. Each record gives its compiler pin and source fingerprint. A change to the joined replay invalidates the stored sample. The Linux run left the archived package files unchanged. macOS remains unverified.

## Earlier private helper probes

These diagnostics refer to the case numbering at commit 72263197da. The current totals above exclude them.


In a separate scratch run, each private implementation body was replaced individually with `return false` or `return 0` according to its result type. The unchanged copy passed `./check.sh replay` first. Each replacement reached a failing Wasm assertion. These probes are separate from the kmutate sample.

File | Helper | First failed export
---|---|---
schema.lsrk | `kb_copy` | `laser_test_case0`
native.lsrk | `kb_number` | `laser_test_case0`
native.lsrk | `kb_queue` | `laser_test_kb_wake`
lib.lsrk | `kb_stream` | `laser_test_case21`
lib.lsrk | `kb_transition` | `laser_test_case21`

## Paired baseline

The workload runs 4,096 graphical frames with 32 observations each. The executable pairs used the host-dev profile. Seven alternating measurements after warmup gave equal checksums. Median time was 858,505 ns in Rust and 2,134,896 ns through the K adapter (2.49 times Rust). The median peak RSS was 2,304 KiB and 2,308 KiB respectively. GNU time measured memory under shared-machine load. See baseline.json for raw samples.
