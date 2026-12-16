# Android JNI

The platform owns object handles, JNI function tables, thread
attachment, array allocation, class lookup and Java exceptions.
The session retains its handle until the platform destroys it.
JNI lends a bounded byte or word destination for one call. K
encodes UTF-16, prepares printable exception text, frames aborted
request IDs and chooses the fields and flags published to Java.
The input owner releases the loan after the shim makes the
requested JNI call. A failed conversion publishes no new string.
The group check uses a disposable host build of the JNI modules
and explicit test functions in place of selected VM operations.
The platform-only portions remain outside the coverage claim.

The JNI module is gated on Android. The scratch package admits the
same source under cfg(test), including layout, multi-window and the
Tier-2 query. The test only exposes the SDK lookup and shaper helper
from the latter, leaving the Tier-2 invalidation export gated on its
normal engine feature. The function table supplies controlled class
lookup, SDK reads, exception state, UTF-16 output, throwing and local
reference release. The capture moves the pinned conversion expressions
into callable helpers. Reference results include both signed zeros,
an exception during SDK lookup, missing class, nulls within strings,
ordered pairs of intents, absent and empty targets and IDs above 2^63.

`ah_jni_string` accepts whole UTF-8 scalars. Operation one emits
little-endian UTF-16. Operation two produces JNI refusal text with
one space per NUL and one question mark per non-ASCII scalar.
A nonnegative result publishes that many bytes. A malformed input
or unknown operation returns -1. A short loan returns -2. Discard
the uncommitted output on either error. The adapter sends at most
65,536 bytes at a time and retains incomplete scalars for the next
chunk. Destination capacity is at most twice the source length.
The separate field decoder handles the opposite direction.

`ah_jni_decimal` returns the number of ASCII digits or zero on a
short loan. `ah_jni_aborted` writes one count followed by 64-bit
IDs in order. A continuation omits the header. Each call returns
the byte count or -1. The session's empty queue produces no frame.
`ah_jni_window_intent` writes the verb, one boolean digit and two
source slot indices in eight bytes. `ah_jni_select` uses tags 1–8
for time, hinge, gesture flags, layout time, curve presence, SDK
selection, layout output eligibility and arm64 layout time. Signed values cross as
raw bits of the corresponding Java integer width.

The clipboard controller writes the active ticket even when the queue
has no new text. If creating the Java string fails after dequeuing,
it retires that ticket. The palette controller distinguishes a
pending exception, a bad length and an unchanged palette. Java owns
allocation and exception delivery. The provider owns queue contents
and the applied palette.

Each byte transfer starts with zeroed or previously completed
seven-word slot and five-word loan storage. A slot is private to
one operation until completion. The slot retains the generation.
Its ticket advances on accepting a reply. The caller echoes session,
generation, ticket and operation, reserves the requested storage
before pinning and releases even after cancellation. The K progress
record reports copied bytes and remaining capacity. Discard unpublished
output on failure. The host adapter uses one fresh slot per synchronous
call. These identities do not protect Java session pointers from reuse.

## Joined providers

The joined build uses the session, text, motion and effects owners
in the parent join order. JNI shares each live bank with the owner.
The host calls the owning methods to borrow the selected delta,
diagnostic or packet range and to drain pending operations.
An empty selected delta still publishes a Java array. Empty queue
drains return null. The alarm token retains all 64 bits. Its output
holds delay followed by due time, including the original float bits.

The gesture probe registers a height handle, advances the same session
and injects an ordered cue, commit, cue sequence. It observes the Java
fields for node 18446744073709551615 and checks both second drains.
The joined tests also exercise the motion owner's projection, registration
and retirement tests. The JNI hit buffer is a single Java long region.

The registration loop consumes the result of Plan::decode and asks for
ExactApp::new only after success. AndroidApp still holds just the Arc.
A valid app enters the shared boot operation. The hook chooses the
plain, bridge or JNI path and reports whether kept data is eligible.
A refusal returns before the engine opens the carrier or URL.
The joined check installs the engine registry in the scratch workspace
through the lead's app_provider.py. Neither the engine sources nor the
lockfile in the pinned checkout are modified.

## Checks

From this directory run `./check.sh` with the lane environment or
provide LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, RUST_TREE,
CARGO_TARGET_DIR, RUSTUP_TOOLCHAIN and EXACT3_PIN. It regenerates
[evidence.json](evidence.json), checks all committed vectors, runs the
host package twice, injects faults and checks the hashes of the
mechanical runs. It also runs the joined package and its provider bypasses.
Use `./check.sh sweep` for changed K files, `./check.sh replay`
without a Rust tree, `./check.sh bench` for timing or
`./check.sh joined` for the [combined package](oracle/joined.json).

The full package run linked 14 groups in the parent join order.
The ordinary tests have no Android VM on this host. Read
[NOTES.md](NOTES.md) for retained host responsibilities, including
feature-gated paths. [research.md](research.md) records failures
and [coverage.csv](coverage.csv) is the row ledger.

The six local release files contain 293 K lines. The shared
definitions and lead decoder are linked unchanged through join.txt.
Scaffolding comprises 546 K replay lines, 586 Rust adapter lines,
979 Rust fixture, capture and timing lines, 607 Python lines and
23 shell lines. The line totals exclude the parent runner, generated
bindings, fixtures in the parent and data files.

## Interface and ownership

Each Java export below omits the common `Java_exact_android_` prefix.
The table specifies the K entry for dispatch and the owner of the
operation's retained data. These are interface assignments. The ledger
records which parts have been implemented. Java still supplies the
environment, method table, opaque references and array regions. The
corresponding feature owner handles the domain call. K must decide
admission before a host dereference, and cleanup before returning.

| Rust export | K boundary | Retained owner |
|---|---|---|
| `Native_launchUrls` | ah_jni_bytes_begin and ah_transfer_start | Session |
| `Native_launchRequests` | ah_jni_bytes_begin and ah_transfer_start | Session |
| `Native_create` | ah_jni_bytes_begin and ah_jm_begin | Session |
| `Native_takeKept` | `ah_handle_dispatch` | Session |
| `Native_createWithKept` | `ah_jni_boot` | Session |
| `IbexNative_createWithKeptAndIbc` | `ah_jni_boot` | Session |
| `Native_viewportCover` | `ah_handle_dispatch` | Session |
| `Native_takeDelta` | `ah_buffer_view`, `ah_jni_publish` | Session |
| `Native_inFlightSeq` | `ah_handle_dispatch` | Session |
| `Native_hasPendingRevision` | `ah_handle_dispatch` | Session |
| `Native_acknowledgeDelta` | `ah_handle_dispatch` | Session |
| `Native_refuseDelta` | `ah_handle_dispatch` | Session |
| `Native_takeHttpRequests` | `ah_packet_read`, `ah_packet_retire`, `ah_jni_publish` | Session |
| `Native_takeAbortedHttp` | `ah_http_take_aborts`, `ah_jni_aborted`, `ah_jni_publish` | Session |
| `Native_completeHttp` | ah_jni_route and ah_jni_bytes_begin | Session |
| `Native_failHttp` | ah_jni_route and ah_jni_select | Session |
| `Native_press` | `ah_handle_dispatch` | Session |
| `HrefNative_pressOrExternalHref` | `ah_handle_dispatch` | Session |
| `Native_text` | `ah_handle_dispatch` | Session |
| `Native_submit` | `ah_handle_dispatch` | Session |
| `Native_fieldEditQueued` | `ah_handle_dispatch` | Session |
| `NativeMeasurement_report` | `ah_handle_dispatch` | Session |
| `Native_nativeEvent` | `ah_handle_dispatch` | Session |
| `Native_scroll` | `ah_handle_dispatch` | Session |
| `Native_quietInterval` | `ah_handle_dispatch` | Session |
| `Native_back` | ah_jni_route and ah_jni_select | Session |
| `Native_resizeWindow` | `ah_handle_dispatch` | Session |
| `Native_setDark` | `ah_handle_dispatch` | Session |
| `Native_lastError` | `ah_message_view`, `ah_transfer_start` | Session |
| `Native_setSurfaceRecord` | `ah_handle_dispatch` | Session |
| `Native_takeSurfaceMessage` | `ah_handle_dispatch` | Session |
| `Native_nextDeadline` | `ah_deadlines_next_deadline`, `ah_jni_schedule` | Session |
| `Native_wakeDeadline` | `ah_handle_dispatch` | Session |
| `Native_setClockPaused` | `ah_clock_sample`, `ah_clock_verdict` | Session |
| `DialogNative_activateDialogAction` | `ah_handle_dispatch` | Session |
| `DialogNative_dismissDialog` | `ah_handle_dispatch` | Session |
| `Native_destroy` | `ah_handle_dispatch` | Session |
| `LocalCalls_take` | `ah_call_output`, `ah_jni_publish` | Session |
| `LocalCalls_complete` | `ah_handle_dispatch` | Session |
| `LocalCalls_sample` | `ah_handle_dispatch` | Session |
| `ClipboardNative_next` | `ah_jni_clipboard` | Clipboard queue |
| `ClipboardNative_finish` | `ah_jni_clipboard` | Clipboard queue |
| `DynamicPaletteNative_setDynamicPalette` | `ah_jni_palette` | Palette store |
| `Native_gestureCreate` | Host box, motion ah_gestures_new | Gesture session |
| `Native_gestureDestroy` | `ah_handle_dispatch` | Gesture session |
| `Native_gestureRegisterDsl` | `ah_registration_start`, `ah_registration_reply`, `ah_registration_value` | Gesture session |
| `Native_gestureScrollArbitration` | `ah_gesture_axis`, `ah_gestures_scroll_arbitration` | Gesture session |
| `Native_gestureStepPointer` | `ah_jni_hits`, `ah_gestures_step_pointer` | Gesture session |
| `Native_gestureAdvance` | `ah_motion_begin`, `ah_motion_complete` | Gesture session |
| `Native_gestureNextDeadline` | `ah_gesture_deadline` | Gesture session |
| `Native_gestureDetachNode` | `ah_handle_dispatch` | Gesture session |
| `Native_gestureSampleTransform` | `ah_gestures_sample_transform`, `ah_jni_region` | Gesture session |
| `Native_gestureHandoffBounds` | ah_handle_dispatch and ah_jni_region | Gesture session |
| `Native_gestureTakeHaptics` | `ah_cue_take`, `ah_jni_publish` | Gesture session |
| `Native_gestureTakeCommits` | `ah_commit_view`, `ah_commit_retire`, `ah_jni_columns`, `ah_jni_publish` | Gesture session |
| `Native_gestureObserveStyle` | `ah_handle_dispatch` | Gesture session |
| `Native_gestureSyncReorder` | `ah_handle_dispatch` | Gesture session |
| `Native_gestureReorderStepPointer` | `ah_jni_hits`, `ah_gestures_step_pointer` | Gesture session |
| `Native_gestureReorderStepScroll` | `ah_handle_dispatch` | Gesture session |
| `Native_gestureReorderRejectHold` | `ah_handle_dispatch` | Gesture session |
| `Native_gestureReorderCancel` | `ah_handle_dispatch` | Gesture session |
| `Native_gestureReorderAutoscroll` | `ah_gesture_hint`, `ah_jni_region` | Gesture session |
| `Native_gestureReorderLifted` | `ah_gesture_lift`, `ah_jni_region` | Gesture session |
| `Native_gestureReorderSiblingOffsets` | `ah_gesture_offsets` | Gesture session |
| `Native_gestureReorderActions` | `ah_jni_columns`, `ah_jni_decimal` | Gesture session |
| `Native_gestureReorderStepAction` | `ah_gesture_action` | Gesture session |
| `Native_gestureSetScale` | `ah_handle_dispatch` | Gesture session |
| `LayoutNative_create` | Host box and motion_engine_new | Layout engine |
| `LayoutNative_destroy` | `ah_handle_dispatch` | Layout engine |
| `LayoutNative_remove` | ah_handle_dispatch, motion_engine_remove | Layout engine |
| `LayoutNative_advance` | `ah_jni_select` | Layout engine |
| `LayoutNative_observe` | ah_jni_observe, ah_android_transition, ah_layout_motion_observe | Layout engine |
| `LayoutNative_sample` | ah_jni_sample, ah_jni_rectangle | Layout engine |
| `Native_invalidateTier2Env` | ah_handle_dispatch, gated host invalidation | Text shaper |
| `Native_appCreate` | ah_jni_bytes_begin, ah_app_begin, ah_app_reply | AndroidApp and window session |
| `Native_appDestroy` | `ah_handle_dispatch` | AndroidApp and window session |
| `Native_appFindWindowByTarget` | `ah_handle_dispatch` | AndroidApp and window session |
| `Native_appAuthEpoch` | `ah_handle_dispatch` | AndroidApp and window session |
| `Native_createInApp` | ah_jni_launch, ah_app_register, ah_window_hook_begin, ah_window_hook_complete | AndroidApp and window session |
| `IbexNative_createInAppWithIbc` | ah_jni_launch, ah_app_register, ah_window_hook_begin, ah_window_hook_complete | AndroidApp and window session |
| `Native_open` | `ah_handle_dispatch` | AndroidApp and window session |
| `Native_exportNav` | `ah_handle_dispatch` | AndroidApp and window session |
| `Native_restoreNav` | `ah_handle_dispatch` | AndroidApp and window session |
| `Native_syncAuthFence` | `ah_handle_dispatch` | AndroidApp and window session |
| `Native_takeWindowIntents` | `ah_jni_window_intent` | AndroidApp and window session |
| `Native_setFoldGeometry` | `ah_handle_dispatch` | AndroidApp and window session |

| Rust internal interface | K boundary | Owner |
|---|---|---|
| gestures and window re-exports | Same entries as above | No duplicate storage |
| delete_local_ref, raw::find_class, raw::exception_pending | VM calls | Scoped JVM frame |
| raw::throw_refusal | ah_jni_throw, ah_jni_notice, ah_jni_string | Per-call message loan |
| raw::read_byte_array, new_byte_array, read_int_array | ah_jni_bytes_begin, reserve, reply and ah_transfer_start, complete | K loan cursor, VM buffer |
| ScopedEnv::attach, raw, Drop | ah_vm_query, ah_vm_complete, ah_vm_release | Guard owns only a new attachment |
| JniMeasure::new, measure, measure_paragraph, Drop | ah_jm_begin, ah_jm_complete, ah_jm_admit | Session owns both global references |
| JniWakeBox::new, wake, Drop | ah_waker_begin, ah_waker_next, ah_waker_use | Application registration |
| tier2::read_measurer_shaper, query_sdk_int | ah_jni_lookup | Call owns class, caller receives successful shaper |
| tier2 module | See lookup and invalidateTier2Env | Text session |

Benchmark UTF-16 publication on the same four strings, rotating Rust,
K ABI and allocating K adapter over nine measured samples after warmup.
Compare elapsed nanoseconds and output lengths. Record process peak RSS
separately from buffer capacity. No performance threshold.
