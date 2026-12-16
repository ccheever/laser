# Android hybrid provider requests

The owners below define these types. The Android port consumes their
published subsets and keeps opaque host handles when a full lifetime
is unavailable. Each row gives the physical size of every affected
file at the Exact3 pin. Totals overlap. The field lookup request would
retire a local K helper and carries no additional coverage credit.

| Owner | Type | K operation needed | Waiting Rust paths and lines | Lines |
|---|---|---|---|---:|
| exact-scene | Snapshot, Revision, Item and the typed side tables | Borrow the retained snapshot, enumerate all node and side keys, read parents, children, native chrome, inherited inertness and typed fields, then apply or reject an entire revision. The existing read and apply subsets and private byte writers are insufficient for this loan. | `android/hybrid/src/lib.rs` (861), `android/hybrid/src/delta.rs` (1467), `android/hybrid/src/flight.rs` (383), `android/hybrid/src/gestures.rs` (1148), `android/hybrid/src/dialogs.rs` (932), `android/hybrid/src/material.rs` (284), `android/hybrid/src/dynamic_colours.rs` (786), `android/hybrid/src/native_views.rs` (339), `android/hybrid/src/transforms.rs` (201), `android/hybrid/src/tier2_text.rs` (380), `android/hybrid/src/tests.rs` (1448) | 8229 |
| exact-core-engine | CoreEngine, HostInputs, Capability and DataPath | The shell and DataPath selector are available. Supply a live product constructor accepting opened plan tables, links and HostInputs (viewport, StyledPlatform callbacks and style column). Return a session handle for open, kept image restore, fenced input, auth and dialog delivery, revision take and settlement. Bind released HTTP and local work to opaque Capability identities and expose admission, reply, cancellation and final release. The service selector only chooses an operation. | `android/hybrid/src/core_engine.rs` (280), `android/hybrid/src/lib.rs` (861), `android/hybrid/src/deadlines.rs` (259), `android/hybrid/src/local_calls.rs` (268), `android/hybrid/src/dialogs.rs` (932), `android/hybrid/src/flight.rs` (383), `android/hybrid/src/transforms.rs` (201), `android/hybrid/src/window.rs` (914), `android/hybrid/src/tests.rs` (1448), `android/hybrid/tests/session.rs` (671) | 6217 |
| exact-plan | Plan | Expose the admitted-table mask argument of decode_admitted for Android product builds, including bit positions above 63. Lend the resulting validated stores directly to CoreEngine product construction with a release operation. plan_open uses the all-tables mask. Table readers and LaunchSet derivation are available. | `android/hybrid/src/core_engine.rs` (280), `android/hybrid/src/lib.rs` (861), `android/hybrid/src/http.rs` (230), `android/hybrid/src/local_calls.rs` (268), `android/hybrid/src/window.rs` (914), `android/hybrid/tests/material.rs` (468), `android/hybrid/tests/video.rs` (611), `android/hybrid/tests/vectors.rs` (205), `android/hybrid/tests/transforms_href.rs` (585), `android/hybrid/tests/dynamic_colours.rs` (1462) | 5884 |
| contract | Compiled application and feature admission | Supply application build and schema selections for the source and product checks, including Apple plans and admission with optional features disabled. | `android/hybrid/tests/apps.rs` (1151), `android/hybrid/tests/symbols.rs` (310), `android/hybrid/tests/dynamic_colours.rs` (1462), `android/hybrid/tests/material.rs` (468), `android/hybrid/src/dynamic_colours_tests.rs` (535), `android/hybrid/tests/regressions_1241.rs` (1187) | 5113 |
| exact-loader | Loader, Exchange and Request | Loan method, URL, headers and body. Accept ticket, abort, completion and cancellation without moving an engine capability into Android. | `android/hybrid/src/http.rs` (230), `android/hybrid/src/lib.rs` (861), `android/hybrid/src/window.rs` (914), `android/hybrid/src/dialogs.rs` (932) | 2937 |
| exact-core-engine | IbexAppCarrier and LocalCall | Open IBC, execute a carrier, resume or drop a script promise with a checked completion. | `android/hybrid/src/core_engine.rs` (280), `android/hybrid/src/lib.rs` (861), `android/hybrid/src/local_calls.rs` (268), `android/hybrid/src/window.rs` (914), `android/hybrid/tests/ibex_carrier.rs` (535) | 2858 |
| exact-route | ColumnRect | Read selected orders, popped visits and column loans for a retained scene. The entry codec already consumes numeric loans and the provider placeholder bit. | `android/hybrid/src/flight.rs` (383), `android/hybrid/src/delta.rs` (1467), `android/hybrid/src/lib.rs` (861) | 2711 |
| exact-text-android | AndroidShaper and AndroidShaperBridge | The Tier-2 adapter now uses TaSession and TaJni for fonts, glyphs, metrics and JNI. The remaining platform dependency is the live Android VM and its TextMeasurer. | `android/hybrid/src/tier2_text.rs` (380), `android/hybrid/src/measure.rs` (246), `android/hybrid/src/jni/tier2.rs` (110), `android/hybrid/src/tests.rs` (1448) | 2184 |
| exact-scene | StyledPlatform, Measurement and Metrics | Dispatch the platform measurement request, including reentrant paragraphs, and return platform metrics or failure. | `android/hybrid/src/measure.rs` (246), `android/hybrid/src/core_engine.rs` (280), `android/hybrid/src/tier2_text.rs` (380), `android/hybrid/src/window.rs` (914) | 1820 |
| exact-motion | Engine, GestureRuntime, GestureCommit and HapticCue | The linked provider, binding and drive controllers, commit store and haptic queue now handle gestures.rs. Direct JNI consumers still need the typed Android session handle and its release interface. | `android/hybrid/src/gestures.rs` (1148), `android/hybrid/src/jni/gestures.rs` (501), `android/hybrid/src/jni/layout.rs` (113) | 1762 |
| exact-core-engine | ExactApp, NavSnapshot and WindowWaker | Share app registration, restore, find, hook and wake lifetimes, auth epoch and final drop. | `android/hybrid/src/window.rs` (914), `android/hybrid/src/jni/window.rs` (501) | 1415 |
| exact-engine-api | WindowIntent | Retain typed intent payloads with completion and cancellation callbacks for the registered window. | `android/hybrid/src/window.rs` (914), `android/hybrid/src/jni/window.rs` (501) | 1415 |
| exact-core-plan | Links and StyleColumn | Lend the product image, admitted feature set and selected links to the Android boot operation. | `android/hybrid/src/core_engine.rs` (280), `android/hybrid/src/window.rs` (914) | 1194 |
| exact-engine-api | ArmedDeadline and Deadlines | Expose the original token and due time, post it to the retained engine, return the actual dispatch verdict. The verdict itself comes from exact-model. | `android/hybrid/src/deadlines.rs` (259), `android/hybrid/src/lib.rs` (861) | 1120 |
| exact-scene | FieldHints | Lend the revision's sorted FieldHints catalogue in eleven-word rows, allowing 4,096-row windows, and expose typed Snapshot lookup. The temporary K lookup over sorted projected rows can then retire. | `android/hybrid/src/fields.rs` (336) | 336 |

## Platform limits

The VM owns JNIEnv, JavaVM, local and global references and arrays.
A shim must attach, call the requested method, clear exceptions and
release handles. A K record cannot own those platform objects. JNI
measurement already tests its operation order with a mock VM.
The APK journeys, Kotlin source checks and Rust test wire mirror
have no provider type to request. The ignored predictive Back case
also has conflicting stock expectations as described in research.md.

The root check uses unchanged copies of the scene, schema, motion,
graphics, clipboard, route, core-link, Android text and base code already listed in
the group manifests. Extend the loans from those owners before
retiring the remaining host calls. Do not fork their layouts.

## Diagnostic labels in use

The session error writer now consumes the exact-model verdict
list and the exact-location reason strings through the vendored
files under `vendor/model` and `vendor/location`. The outstanding
deadline request concerns the armed token and dispatch itself.
