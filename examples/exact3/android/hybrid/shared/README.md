# Shared Android storage and callbacks

[EXPORTS.md](../EXPORTS.md) gives the published layouts and calling
conventions. [LEAD-NOTES.md](../LEAD-NOTES.md) names the Rust calls
to replace in each group. [SEAMS.tsv](../SEAMS.tsv) tracks adoption.
The same Rust file can use several modules. Do not add the waiting
line counts together.

## Group index

| Rust owner or operation | Waiting groups | Import in join.txt |
|---|---|---|
| `CoreEngine` | delta, dialogs, effects, flight, media, session, window | [`../shared/published/engine.lsrk`](published/engine.lsrk) |
| `BTreeSet<u32> node membership` | delta, dialogs, flight, media, motion, session, text, views | [`../shared/nodes_api.lsrk`](nodes_api.lsrk) |
| `Plan` | colours, effects, media, session, window | [`../shared/published/plan.lsrk`](published/plan.lsrk) |
| `Session delta_buf` | delta, dialogs, flight, jni, session | [`../shared/frame_api.lsrk`](frame_api.lsrk) |
| `Session error` | effects, flight, jni, session, window | [`../shared/error_api.lsrk`](error_api.lsrk) |
| `Session prev_gesture_styles` | delta, flight, motion, session | [`../shared/rows_api.lsrk`](rows_api.lsrk) |
| `DataPath` | delta, effects, session | [`../shared/published/engine.lsrk`](published/engine.lsrk) |
| `DialogHostState open` | delta, dialogs, flight, session | [`../shared/modal_api.lsrk`](modal_api.lsrk) |
| `DynamicColourState accent_ancestors` | colours, delta, flight, session | [`../shared/accent_api.lsrk`](accent_api.lsrk) |
| `DynamicColourState accent_text_nodes` | colours, delta, flight, session | [`../shared/accent_api.lsrk`](accent_api.lsrk) |
| `Session handle dispatch` | jni, session | [`../shared/handle_api.lsrk`](handle_api.lsrk) |
| `AndroidMeasure measure_paragraph` | jni, session, text, window | [`../shared/paragraph_api.lsrk`](paragraph_api.lsrk) |
| `Session test_ids` | delta, dialogs, session | [`../shared/names_api.lsrk`](names_api.lsrk) |
| `Tier2DeltaState sent_faces` | delta, flight, session, text | [`../shared/faces_api.lsrk`](faces_api.lsrk) |
| `Native view flags` | delta, flight, session, views | [`../shared/flags_api.lsrk`](flags_api.lsrk) |
| `DialogHostState last_tail` | delta, dialogs, flight | [`../shared/frame_api.lsrk`](frame_api.lsrk) |
| `Session prev_quiet` | delta, flight, session | [`../shared/retained_api.lsrk`](retained_api.lsrk) |
| `Session roots` | delta, flight, session | [`../shared/retained_api.lsrk`](retained_api.lsrk) |
| `Session sent_children` | delta, flight, session | [`../shared/retained_api.lsrk`](retained_api.lsrk) |
| `Session sent_nodes` | delta, flight, session | [`../shared/retained_api.lsrk`](retained_api.lsrk) |
| `Session snapshot_back_popped` | delta, flight, session | [`../shared/visits_api.lsrk`](visits_api.lsrk) |
| `JNI string and array loans` | jni | [`../shared/loans_api.lsrk`](loans_api.lsrk) |
| `LocalCalls pending` | effects, jni, session | [`../shared/pending_api.lsrk`](pending_api.lsrk) |
| `DeadlineState arm` | effects, jni, session | [`../shared/arm_api.lsrk`](arm_api.lsrk) |
| `PauseableClock` | effects, jni, session | [`../shared/clock_api.lsrk`](clock_api.lsrk) |
| `PendingHttp started` | effects, jni, session | [`../shared/packets_api.lsrk`](packets_api.lsrk) |
| `QueueTransport aborted` | effects, jni, session | [`../shared/aborted_api.lsrk`](aborted_api.lsrk) |
| `LaunchSet` | effects, session, window | [`../shared/published/launch.lsrk`](published/launch.lsrk) |
| `PendingInvokerTransition queue` | dialogs, flight, session | [`../shared/invokers_api.lsrk`](invokers_api.lsrk) |
| `JniMeasure bridge` | jni | [`../shared/measurer_api.lsrk`](measurer_api.lsrk) |
| `ScopedEnv release` | jni | [`../shared/envguard_api.lsrk`](envguard_api.lsrk) |
| `ScopeInvalidations traversal stack` | colours, delta | [`../shared/traversal_api.lsrk`](traversal_api.lsrk) |
| `HybridGestureSession frame` | jni, motion | [`../shared/drive_api.lsrk`](drive_api.lsrk) |
| `HybridGestureSession handle` | jni, motion | [`../shared/binding_api.lsrk`](binding_api.lsrk) |
| `HybridGestureSession pending_commits` | jni, motion | [`../shared/commits_api.lsrk`](commits_api.lsrk) |
| `HybridGestureSession pending_haptics` | jni, motion | [`../shared/haptics_api.lsrk`](haptics_api.lsrk) |
| `AndroidApp registration` | jni, window | [`../shared/appslot_api.lsrk`](appslot_api.lsrk) |
| `JniWakeBox wake` | jni, window | [`../shared/wakebox_api.lsrk`](wakebox_api.lsrk) |
| `Window before_open` | jni, window | [`../shared/hook_api.lsrk`](hook_api.lsrk) |
| `LocalCalls active` | effects, session | [`../shared/active_api.lsrk`](active_api.lsrk) |
| `LocalCalls continuations` | effects, session | [`../shared/continuations_api.lsrk`](continuations_api.lsrk) |
| `LocalCalls scripts` | effects, session | [`../shared/scripts_api.lsrk`](scripts_api.lsrk) |
| `LocalCalls sequences` | effects, session | [`../shared/sequences_api.lsrk`](sequences_api.lsrk) |
| `QueueTransport exchanges` | effects, session | [`../shared/exchanges_api.lsrk`](exchanges_api.lsrk) |
| `Tier2SessionOps` | jni, text | [`../shared/shaper_api.lsrk`](shaper_api.lsrk) |

## Segmented queue extensions

For local calls and started HTTP packets, see [the segmented
operations](../EXPORTS.md#segmented-effects-queues). The two paths
share [byte transfers](chunks_api.lsrk). Local calls use
[reservation and publication](issue_api.lsrk) and a [two-pass
cursor](dispatch_api.lsrk). HTTP uses [packet ranges](outbound_api.lsrk)
and [checked or wrapping IDs](rollover_api.lsrk). Existing callers
can keep the contiguous representations.

## Verification

Run `./shared/check.sh` from the hybrid root with the pinned environment.
The runner assembles the actual sibling imports for each module,
checks optimized native, sanitizer, Pilot and wasm32 execution, and
compares the native ABI with seeded Rust oracles. It checks every
recorded edit against its current source line and matches each survivor
to its explanation. Add `audit` for fresh mechanical edits. The report
is under `$CARGO_TARGET_DIR/android_hybrid/shared/check/evidence.json`.
The crate check also includes it under `combined.seams`.

The shared implementation uses 2,760 K lines. The test and adapter
scaffolding includes 2,447 K, 2,709 Rust, 491 Python,
153 JavaScript and 68 shell lines. These counts exclude
vectors, mutation receipts, generated bindings and vendored sources.

When the effects release is present, the same command appends the
five additional APIs to a disposable copy of its manifest and builds
both targets. The native test sends 10,240 local-call batches through
the contiguous and segmented stores, then compares the output after
a continuation release. It also checks 64 segmented HTTP batches
against the existing unpacker, including retirement after rollover.
Use `python3 shared/oracle/effects_join.py` to run this step alone.
