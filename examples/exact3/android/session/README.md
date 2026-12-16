# Android session in Laser K

Experimental port of exact-android-session. The table maps the intended
interface. See [coverage.csv](coverage.csv) for the subset implemented and
[research.md](research.md) for evidence and limits. Names in the K column
use the prefix `and_`. A host request lends its arguments only for the
duration of the call. The holder keeps the resource until K requests
release. A refusal returns a status. On trap discard unpublished work.

## Interface and ownership

| Rust surface including reexports | K counterpart | Owner |
|---|---|---|
| App, app_create, app_destroy, App::plan, files_dir, cache_dir | app, app_result, app_release | The app retains baked bytes, decoded plan and both roots independently. Plan owns decoding. The host holds paths and Arc references. |
| Session, session_create, session_create_product, session_destroy | viewport, start, gate, close | Session owns thread affinity, entropy request, key, one live loan, wake gate, recovery and worker lifetime. The host supplies entropy, thread identity and locks. |
| Loan { ticket, header }, Drain { revision, notifications }, session_drain | receive, present, ticket | Worker transfers notifications in order. Session publishes only after successful snapshot apply. |
| session_revision, session_acknowledge | revision, settle, posted | Session spends the loan only after successful posting and blocks presses after refusal through whole recovery. |
| session_post_input | input, shown | Session checks shape, recovery and applied generation. Worker reserves settlement credit. |
| Drain::control_record | control, notice | Drain writes tagged little-endian bytes. Java takes its own copy. |
| BorrowedRange { address, byte_len }, RevisionView::header, array | range | Session retains each live allocation. Host lends the native pointer. K chooses the extent. |
| Boot::from_product, Engine, Plain, Measured (internal) | boot, measure, publish | Worker owns engine construction, one failure publication and turn retirement. Platform measures styled input. |
| runtime_vector::HwuiDrawOp (Group, Shape, VerticalGradient), HwuiVectorScene { record, ops, hit_targets }, decode | draw, paint, targets | Vector decodes the record. Scene owns ordered drawing operations, geometry and sorted target labels. |
| HwuiHitTarget { x, y, series_idx, point_idx, label }, scrub_target | scrub, nearer | Scene lends finite coordinates. K selects the nearest index without waking the engine. |
| gestures::SCROLL_ALLOW_SIMULTANEOUS, SCROLL_REQUIRE_FAILURE, SCROLL_BLOCK_INTERCEPT, haptic_wire_code | scroll, haptic | K packs Java codes. |
| AndroidGestureSession::new, scaled_touch_slop, observe, observe_when_idle | slop, observe, idle | Each gesture session owns its feel, runtime, engine and pending lists. Motion owns interpolation. |
| register_dsl, register_dsl_gesture_id, primary_gesture_id, handoff_bounds, scroll_arbitration | seed, primary, bounds, scroll | K requests missing property seeds and resolves first recognizer. Motion registers and arbitrates. |
| step_pointer, advance, next_deadline, detach_node, take_haptics, take_commits, sample_transform | step, events, detach, take, sample | Session retains last events, filters detached nodes and drains each queue once. |
| ibex_carrier::IbexAppCarrier, IbexCarrierWorker, App::open_ibex_carrier, AndroidIbexWorker::start, call | ibex | App lends plan, Ibex owns bytecode, worker and calls. |
| delivery::BootstrapTrust, CrashMarkerSlot, HostConfig, HostSession, SignedUpdateBundle, SignedUpdateMetadata | delivery host types | Delivery owns trust, active generation and crash slot. |
| App::open_delivery, open_delivery_with_prior, open_delivery_bootstrap, open_active_delivery_app | launch, active | K selects launch mode, roots and prior. Host runs the thread and supplies IO. |
| AndroidDeliveryHost::worker_thread_id, status_json, active_release, boot_id | command, completion | Worker accepts one command at a time. Host owns channels and synchronized marker. |
| open_asset, open_assets, open_app, open_app_and_ibc, open_ibex_worker | assets, pair | One generation per batch, fail on first error before publishing. |
| mark_first_pixel, mark_healthy, mark_abnormal_exit, mark_clean_exit, report_unhealthy, suspend, resume, abandon, mark_crash_marker, crash_marker_slot | command, marker | Delivery worker owns lifecycle. Crash calls bypass the mailbox. |
| stage_metadata_json, stage_blob_file, activate, activate_with_clock, apply_update_json, apply_update_json_with_clock, Drop | digest, command, clock, shutdown | K checks digests and requests ordered effects. Delivery requests time after verification. Worker closes before join. |
| Shell::open, close, SharedShell::open, try_with, close | handle, borrow | Shell owns kind, affinity and tombstone. Host owns address, borrow guard, short locks and payload references. |
| jni::Application { app }, own, Presentation { session, drain }, create_app, app, session, ibex_carrier, ibex_shell, gesture_session, gesture_shell | handle, drain_retry | Application owns session addresses. Presentation keeps pending drain on buffer error. |
| jni::reported, wake, ticket, scene_buffer, control_buffer, gesture_commit_array_len, gesture_state_code | ticket, buffer, commits, lifecycle | Java owns references, exception delivery and callbacks. |
| jni::delivery, delivery_shell, delivery_mark_crash, app_shell_from_arc, parse_nonneg_u64, parse_positive_u64, prior_from_jlong, active_release_json | handle, signed, prior, marker | K checks signed inputs. Delivery owns release JSON. |
| android_catalogue_jni!, android_jni!, __android_ibex_jni_entries!, __android_gesture_jni_entries!, __android_delivery_jni_entries! | host ABI | Android supplies catalogue fingerprint, link selection and exported entry signatures. |
| jni reexports of edits, routes, Links, Array, ANDROID_CATALOGUE_FINGERPRINT, IbexReply, AndroidIbexWorker, AndroidDeliveryHost, AndroidGestureSession, haptic_wire_code, EdgeDistances, GestureEventKind, GestureId, GestureProgramEvent, PointerPhase, PointerSample, ScrollAxes | dependency types and wire tags | Respective engine, scene and motion owners. |
| jni reexports of Result, ThrowRuntimeExAndDefault, JByteArray, JClass, JDoubleArray, JIntArray, JLongArray, JObject, JString, jboolean, jbyteArray, jdouble, jint, jintArray, jlong, jobject, jobjectArray, jni_sig!, jni_str!, Env, EnvUnowned | host ABI | JNI owns all VM resources. |

## Reproduction

Set RUST_TREE to the pinned Exact3 tree. Supply LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN and the pinned Rust toolchain.
Run `./check.sh` for evidence or `./check.sh bench` for paired samples.
