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

Set RUST_TREE to the pinned Exact3 tree or use EXACT3_BASE. Supply LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN and the pinned Rust toolchain.
Run `./check.sh` for evidence or `./check.sh bench` for paired samples.

## What runs today

The interface above describes the intended whole boundary. The actual port
is partial. The file ledger records the highest rung for the behavior named
in each row. See [the audit response](AUDIT-RESPONSE.md) for the regressions and platform limits.

* The native AndroidPlan owner keeps verified bytes in an arena. A failed
  retain rolls back before retry. A second retain cannot replace the first.
  Rust owns the Arc, the PathBuf roots and the typed Plan projection. The
  separately built Format-7 codec provides K decoding, validation and encoding.
* The K record AndroidState contains two key words and a recovery latch.
  A second byte loan closes the wake gate under a host lock. K admits viewports, checks tickets,
  requests acknowledgements or refusals, accepts the worker completion and
  decides whether presses may resume. Failed posts preserve the live loan.
  The worker port owns its mailbox protocol. The host keeps the engine,
  Snapshot, live Revision and thread resources. K measures and emits
  control records. It requests
  each field in order and encodes its full 64-bit length. The host lends
  text and unrun sequences in pieces of at most one MiB of output.
  Ranges use the pinned native schema and a host pointer.
* K validates runtime vector records, lowers paint and drawing instructions,
  parses finite coordinates and labels, and runs a stable merge sort in a K
  arena. AndroidTarget stores coordinate bits, series and point indices,
  and label offset and length. K counts candidate lines to size the output.
  Rust projects the result buffer into owned records and strings. The
  public Vec can change after decode, so the integrated scrubber lends
  probes from the live vector using 64-bit search bounds. The packed API
  is also usable directly. Both follow the pinned Rust partition_point
  probes, even when the rows are out of order, then choose the nearer row.
* AndroidQueue stores pending haptic and commit rows and reorder text in K.
  Stable removal compacts both arenas. The host projects the public types
  and still retains the borrowed last-event list. The Motion port supplies
  the engine and recognizers.
* AndroidPacket owns the bytes and field boundaries of delivery names,
  reasons, metadata, configuration and update bundles across the worker
  handoff. Rust lends one field at a time to the external HostSession.
  K chooses startup, asset order, shutdown and crash-slot actions. Rust
  retains channels, command variants, clock closures, file operations,
  trust and the store.
* AndroidRegistry retains shell addresses in issue order and holds the
  encoded pending record across failed Java buffer attempts. AndroidCommit
  orders Java string creation, array stores and local-reference release.
  The host still expands macros, performs the actual JNI calls and holds
  Java references. The catalogue and Hello exports require Android.
  Ibex execution is external. There was no Java or Android device run.

## Running and reading the evidence

Use the pinned environment above with K_PIN, kmutate, Python 3, Node and
the pinned rustc toolchain on PATH. Put CARGO_TARGET_DIR outside both
trees. The check uses its android-session-check subdirectory for a scratch
workspace and build artifacts. It never installs adapters in RUST_TREE.
Run one check at a time per build directory. The script prints the scratch
path and uses its `results/` directory for evidence, harvested vectors,
mutation records and traces. Compare those files with the committed copies
when refreshing evidence. A normal run leaves the checkout unchanged.
With CARGO_TARGET_DIR unset, the script allocates a temporary directory.

| Command | Work |
|---|---|
| `./check.sh` | Audit vendored sources, verify and build, harvest and compare stock vectors, run portable and owner checks, native generated comparisons, both integrated suites and mutation checks with cached results for unchanged inputs. On success write `results/evidence.json`. |
| `./check.sh k` | Build from committed K without RUST_TREE, replay the corpus, run Wasm and test the native owners with rustc. |
| `./check.sh bench` | Compare optimized chart searches and print nine pairs, input sizes and combined peak RSS. |
| `./check.sh harvest` | Harvest the pinned Rust answers to `results/vectors.tsv` for review. |

The optional environment setting `ANDROID_X86_TOOLCHAIN=stable` adds a
second edge comparison on Apple silicon. It needs an installed Rust
toolchain with the Darwin x86-64 target and Rosetta. The supplemental
compiler version is recorded separately. `ANDROID_ELF_CHECK=1` uses Zig
and ld.lld to combine all generated Android and Motion C objects into
one Linux x86-64 relocatable object. Both options apply to the full run.
The ordinary checks always compare debug and optimized host results and
require disjoint archive definitions before Cargo links the tests.

The [Android trace](oracle/exact-android-session.tsv) and
[SDUI trace](oracle/exact-sdui-server.tsv) list successful calls on named
test threads. Worker calls also appear in the aggregate entry sets in
[evidence.json](evidence.json). Test threads receive no credit for work on
unidentified background threads. The check requires a trace for every
executed Android test and the chart path in the real SDUI dependent.
[Required runtime entries](oracle/runtime.json) identify the K calls for
each rung 3 source row. Some entries execute on engine or delivery workers.
The generated scene check builds the same projection beside stock Rust
and compares individual results, including the exact first error.
The two wire histograms in evidence use the order in
[ERRORS](oracle/adapter/tape.rs), with successful decoding in slot zero.

The [build inventory](oracle/adapter/entries.json) pins the installed
function and JNI macro bodies. The Cargo build script checks them before
type checking. One negative build per changed entry either appends the
original Rust result after a discarded computation or exits a new helper
early. These are source-integrity controls. Runtime dependence is measured
separately. [Ten runtime controls](oracle/adapter/behavior.py) rerun
individual unmodified tests in the same executable with one K answer
changed after the call. Each test must pass before injection, reach the
changed result and fail with it. Traces also verify the required returns.

The [mutation cache](oracle/mutation-cache.json) records each sampled file,
the compiler build, and a SHA-256 fingerprint of its implementation, test
program, vector-derived cases, named faults and the dependencies of that
replay. The complete vendor tree has a separate digest. The twelve retained
results include the original fingerprint. Their replay programs and drivers
were compared with the archived versions. Shared record declarations are
hashed with the owners that import them. The runner samples up to 40 faults
per changed file using two jobs and a module check before the full replay.
Eight unchanged files retain six samples each and four retain twelve.
Of 216 samples, 212 were refused. The check matches the exact file, line,
change and statement for the four [equivalent mutations](mutation-survivors.tsv).

Local code comprises 1,038 K implementation lines across 18 files. The
adapter directory has 1,030 source lines and the remaining local runner
and oracle have 2,217 source lines plus 27 shell lines. These counts
exclude data, manifests, generated bindings, reproducers and vendor code.
They include probes and benchmarks. Vendored Python, Rust, JavaScript
and shell sources add 650 worker lines, 258 delivery lines, 9,226 Motion
lines and 1,170 Plan lines. No scaffolding contributes to the K count.
