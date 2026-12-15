# keyboard port study

## What moved to K

The stream specialization has been removed. kb_stream restores DoorRow from a pending token and deadline, executes the vendored door_latest transition and copies the resulting fields back. K keeps only the payload handle between calls. Both arena pushes are checked before committing. The live stream tests include headless clock saturation, graphical coalescing and an idle drain.

Four mutations initially survived after switching to the vendored stream. The new budget probe forces failure on the first or the second allocation. A later change falsified the transition result after a refused push. Session checks now verify that failed push, drain and dismissal preserve the pending frame. Destruction clears the indexed state directly without allocating. kb_slots selects the append, replace and removal indices for a typed payload. kb_wake consumes admitted IDs in order. The real dismissal declares no resources, so queued and duplicate wakes need synthetic checks. The original negative cost-law edge still accumulates observations as intended. The generator compares keyboard_metrics_json and the reducer with the original crate, including max-width numeric fields, Unicode focus and unknown operations.

## Friction

An older Wasm backend rejected a local arena with an undeclared LaserArena identifier. Update 5 made it possible to replace the temporary one-slot implementation with the actual door stream.

## Remaining boundary

K drives the door stream, retained slot indices and reducer dispatch. Rust owns serde for KeyboardCurve and KeyboardMetrics and lends typed string views. The caller's serializer and deserializer are open generic Rust types. The minimal reproducer is repro/serde.lsrk. Concrete schema bytes and operation replies are owned by K. The adapter converts typed Rust values and borrows backing from its caller. The README describes which storage each side lends. The generic derives leave lib.rs partial.

## Clean archive audit

The added capacity probe checks 79 versus 80 bytes with both numeric fields at u32::MAX. Invalid slot counts include equality with the backing length and a value larger than u32::MAX. Rust checks the count word and free slot before resizing and reifies typed fields through checked conversions. A synthetic size test covers the maximum valid slot count and its successor.

The package ran under Laser 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039 with rustc 1.100.1 (20ddd0171 2026-11-25). All 25 vendored base files matched snapshot 006. With both Rust source variables unset, the native, sanitizer, Pilot and Wasm backends each passed 50 checks. Lean approved 56 sites and retained 67 runtime checks. In the full run, Rust and the adapter reproduced the same 38 committed vectors. With seed 1172 the generator compared a million inputs per category (metrics, reducer). The categories share inputs.

The driver rejected all 19 targeted changes and 120 of 120 sampled changes with seed 1. Each implementation file was tested on a separate copy. No sampled edit survived. The original package passed 8 tests. In its own integration run exact-module-registry passed 41 with 23 ignored. All 11 attempts to skip an exported K call failed a test with the expected diagnostic. Each adapter was exercised separately.

The check and benchmark wrote their output outside the archive. The package files kept the same bytes, sizes and modification times. The run was on Linux x86-64. macOS remains unverified. Synthetic capacity tests cover arithmetic at the ABI boundary. Payloads requiring more than u32 addressable storage are outside the measured parity range.

## Private helper probes

In a separate scratch run, each private implementation body was replaced individually with `return false` or `return 0` according to its result type. The unchanged copy passed `./check.sh replay` first. Each replacement reached a failing Wasm assertion. These probes are separate from the kmutate sample.

File | Helper | First failed export
---|---|---
schema.lsrk | `kb_copy` | `laser_test_case0`
native.lsrk | `kb_number` | `laser_test_case0`
native.lsrk | `kb_queue` | `laser_test_kb_wake`
lib.lsrk | `kb_stream` | `laser_test_case21`
lib.lsrk | `kb_transition` | `laser_test_case21`

## Paired baseline

The workload runs 4,096 graphical frames with 32 observations each. Both executables use the optimized host-dev profile. Seven alternating pairs after warmup gave equal checksums. The Rust median was 917,105 ns. K with its adapter took 1,987,429 ns (2.17 times Rust). Median process peak RSS was 2,304 KiB for Rust and 2,308 KiB for K, measured with GNU time. Shared-machine load affects these observations. See baseline.json for the raw samples.
