# Android window

## Interface and ownership

This is the window group of [the Android plan](../PLAN.md). The table
defines the target interface. [Coverage](coverage.csv) records which
parts have run. All API calls are synchronous on the session owner.

| Rust item in window.rs | K operation | State and release |
|---|---|---|
| AndroidApp, AndroidApp::app | AhAppRegistration, ah_app_begin, ah_app_reply | The host retains one Arc to the engine provider. Its window directory holds wake registrations until engine drop. |
| AndroidApp::from_bytes | ah_window_from_bytes | Request Plan decode before creating the app. Discard an unsuccessful decode. |
| AndroidApp::auth_epoch, find_window_by_target | ah_window_query | The app provider owns epoch and ordered target lookup. The returned number is copied. |
| url_named | ah_window_url_named | K retains only a scheme prefix in the caller's loan. |
| Session::resize_window | ah_window_resize_window, ah_window_actions | K places the sample and decides acceptance. The session pumps after a placed resize even on refusal. |
| new_in_app, new_in_app_with_kept, new_in_app_with_kept_and_ibc | ah_window_new_in_app, ah_window_resume | Borrow URL, saved and kept inputs. Transfer the measure and wake callbacks once to the engine. The session takes a successful carrier. |
| new_in_app_tier2_with_bridge, new_in_app_tier2_jni, new_in_app_with_hook | ah_window_hook_begin, ah_window_hook_complete, ah_window_resume | A single installer runs before carrier admission. JNI owns VM attachment and references. |
| boot refusal | ah_window_error | K sizes and writes the diagnostic. Return only a published string. |
| open_url, open_url_at | ah_window_open_url_at, ah_window_actions, ah_message_write | The engine opens. On success the loader pumps at the supplied time or zero. Only failure replaces the session diagnostic. |
| export_nav_snapshot | ah_window_query | Provider exports a fenced image. The caller takes the returned bytes. |
| restore_nav_snapshot | ah_window_restore_nav_snapshot, ah_message_write | The engine validates schema, route and epoch. Boot tolerates a bad saved image. Explicit restore publishes failure. |
| sync_auth_fence, sync_auth_fence_at | ah_window_sync_auth_fence_at | Engine consumes a sibling broadcast. Pump once on change at the supplied time or zero. |
| take_window_intents, column_rects | ah_window_query | Transfer the engine's drained intents or current column copy in order. |
| set_fold_geometry, set_viewport_fold | ah_window_set_fold_geometry, ah_window_set_viewport_fold | K issues legacy placement or fills a whole fold sample. The engine owns committed geometry. |

K owns the pending boot request and its completion identity, the first
failure and release order. The driver lends scratch words and performs
only the requested operations. The current adapter still uses the Rust
engine, Plan decoder, loader and Session storage. Shipping Rust stays.

## Measurement plan

Use the stock URL naming workload in `./check.sh bench`. Rotate optimized
Rust, a repeated Rust control, the borrowed K output and the owned K
adapter on identical inputs. Report raw elapsed times, median paired
changes and quartiles after warmup, plus scratch and allocation costs.
Only the owned result is comparable with the shipping API. A shared
machine baseline cannot establish integrated boot or APK parity.

`ah_window_url_named` names a rejected URL without retaining its
path. Begin at state zero with 65 writable bytes. Pass the same
loan between chunks. States 1 through 64 count the retained scheme,
65 denotes a longer scheme. A result of 256 plus the byte count
publishes the name. A short loan returns all ones. The final chunk
can be empty. Only a colon after a valid ASCII scheme publishes
that scheme. Invalid input publishes the standard refusal label.

The geometry input uses raw f32 words in viewport width, height,
font, top, right, bottom, left and keyboard order. Two more words
select the keyboard policy and safe placement. The result selects
no resize, a simple resize or a placed resize. Its nine output
words give the viewport and edges followed by padding and gap.
Folds use width, height, dual and horizontal flags and two start
and span pairs. The output follows the 25 words of ViewportFold.
Rust handles calls to the engine and the loader, snapshots, app
registration, boot errors and construction of the final error string.
The K action flags request default route, insets, kept answers and
saved navigation on open. For later calls they request acceptance,
pumping and error publication. A failed open ends the sequence
before any saved navigation is restored.

The stock tests share ten refused URLs, including the negative
naming controls. The adapter runs the same inputs through K at
the direct call, failed boot and failed navigation. Trace tag 2
stores an exact repeat count, a 4096-byte block and the remaining
bytes. K consumes every block. The input type is Rust str, so the
seeded comparison generates valid strings with invalid schemes.
It also splits inside UTF-8. Each generated input is tested in one
piece and across two calls. The history supplement calls the pinned
hostless helper only. The ignored APK case still requires a device.

The implementation is 127 K lines. The 155 K lines of replay, ten
shell lines, 137 Python lines for setup and substitution, 28 Rust
adapter lines, 50 shared Rust loan lines and 237 Rust lines for
capture, boundary cases and generation are scaffolding.

Run `./window/check.sh` for the capture, replacement, replay,
directed edits and review. Use `audit` for a fresh mechanical
sample or `bench` for the three timing arms. The mechanical
sample refused 80 of 82 edits. Both survivors use the scalar
loop in place of some or all repeated-word skips. The signed-zero
case found in the initial sample now rejects a strict comparison.

The [group check](evidence.json) passed 93 reference tests, 92
replacement tests, 64 distinct cases in eight three-arm tests and
Wasm, a million generated URLs, nine bypass faults and 16 directed
changes. Both Rust runs skipped the history APK and the predictive
Back JVM case. The latter is covered separately in the host report.
