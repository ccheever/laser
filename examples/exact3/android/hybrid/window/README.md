# Android window

This group implements the [Android plan](../PLAN.md) for the three
[window files](coverage.csv). Shipping Rust stays. The standalone check
joins text, navigation, session and window in that order and links the K
window directory, route provider and Plan image codec into a disposable
copy of the Rust package.

## Interface and ownership

| Rust item in window.rs | K implementation or request | State and release |
|---|---|---|
| AndroidApp and its app field | AhAppRegistration, ah_app_begin, ah_app_reply, ce_exact_app_new | Rust retains an Arc. The app provider owns the directory and auth epoch. |
| AndroidApp::from_bytes | ah_window_from_bytes, plan_semantics_display | Decode the Plan before allocating an app. A failed decode ends the operation. |
| auth_epoch, find_window_by_target | ce_exact_app_auth_epoch, ce_exact_app_find_window_by_target | Return copied values from the directory. |
| url_named | ah_window_url_named | K retains at most 65 bytes in the caller's buffer. |
| Session::resize_window | ah_window_resize_window, ah_window_actions(5) | K places the sample and checks the verdict. A placed resize always pumps. |
| new_in_app, new_in_app_with_kept, new_in_app_with_kept_and_ibc | ah_window_borrow, ah_window_new_in_app, ah_window_resume, ah_window_retire, ah_app_register | Borrow the inputs. The engine takes the measure and wake closures once. Transfer the carrier on success. |
| new_in_app_tier2_with_bridge, new_in_app_tier2_jni, new_in_app_with_hook | ah_window_hook_begin, ah_window_hook_complete, ah_window_resume | Install the requested shaper once before carrier admission. JNI owns VM access and references. |
| AndroidMeasure passed to boot | ah_measure_start, ah_measure_continue | K controls lookup, platform measurement and insertion. The engine keeps the platform object. |
| Wake callback passed to boot | ah_vm_query, ah_vm_complete, ah_waker_use, ah_vm_release | The host test lends a scoped VM to the registered callback. Device references remain with JNI. |
| Boot refusal | ah_window_error | Size before writing. The caller owns the final string. |
| open_url, open_url_at | ah_window_actions(2), ah_message_write | Pump on success at zero or the supplied time. Publish the redacted diagnostic on failure. |
| export_nav_snapshot | ce_export_nav_snapshot | The caller takes the fenced image. |
| restore_nav_snapshot | ah_window_actions(3), ah_message_write, ce_windows_begin and ce_windows_complete | Explicit restore reports failure. Failed restore during boot retains the fresh route. |
| sync_auth_fence, sync_auth_fence_at | ce_sync_auth_fence, ah_window_actions(4) | Pump on a changed epoch at zero or the supplied time. |
| take_window_intents | ce_windows_begin and ce_windows_complete | Drain the provider's pending intents in order. |
| set_fold_geometry, set_viewport_fold, column_rects | ce_set_fold_geometry, ah_window_set_viewport_fold, ce_column_rects | The engine commits legacy placement or a complete fold sample. Copy the current rectangles. |

The ce_ entries belong to the [engine provider](../vendor/core/windows).
The [Plan provider](vendor/plan) supplies the image codec and diagnostics. Rust still
holds the engine, Session, loader, callbacks, shared references, final
strings, carrier and host resources. Rust translates provider values
including decoded Plan data and errors. The driver executes each
requested operation on the owning thread. There is no Android device
evidence for the JNI constructor.

## Call conventions

Call ah_window_borrow with the four raw inset words, native support
and the byte lengths of URL, kept and saved data. K writes five words
and returns the index selecting the borrowed URL or the one-byte root
path. Opposite signs of zero both mean an absent edge. K masks the
sign bit and retains NaNs and subnormals as nonzero.

Start a boot with eight zeroed u64 words. They hold session, generation,
ticket, operation, flags, hook, first failing operation and failure
status. Supply the URL byte count, native inset presence, kept length
and saved length. K selects the root URL for an empty input. Only a
primary unrooted plain or JNI launch can use a nonempty kept image.

| Operation | Meaning |
|---|---|
| 4, 5, 6 | Create the engine, optionally install the bridge, admit the carrier. |
| 7, 8, 9 | Optionally apply insets, then open normally or with kept answers. |
| 10, 11, 12 | Optionally restore saved navigation, transfer the engine, pump the loader. |
| 13, 14, 15 | Release after failure, return a ready session or return the first error. |

Reply with the session, generation, ticket and operation. Zero from
resume rejects the reply without changing the job. Status 5 cancels
the current effect. A failed boot owns no engine. A later cancellation
requests cleanup. A retry needs a fresh job and generation. The Rust
adapter completes synchronously with one generation per local job.

On a failed operation K selects a prefix of up to five release slots
using the first failure and the resources acquired so far. The host
consumes those slots in order and acknowledges cleanup once. The
original error value stays in hand across that acknowledgment. K owns
the lifetime table. Rust holds the concrete engine, carrier, session,
installer and bytecode while each is loaned.

URL scanning accepts chunks of a Rust str, including splits within a
UTF-8 sequence. Start at zero with the same buffer on every call.
States 1 through 64 count the retained prefix. State 65 means longer.
A result of 256 plus the length publishes the label. A short buffer
returns all ones. The Rust binding splits a longer input at the u32
slice limit. No path, query or raw engine detail is published.

Resize takes raw f32 words for width, height, font, four edges in
clockwise order from the top, and keyboard height. Word eight selects
policy. Word nine carries safe placement in bit zero and the Arm
signed-zero tie rule in bit one. The nine outputs are the viewport,
edges, padding and gap. Fold takes width, height, dual and horizontal
flags and two hinge start and span pairs. It writes 25 ViewportFold
words. Generated comparisons use exact result bits including the sign
of zero, with NaNs compared by class. The optimized Rust probe checks
all four zero pairs using max and min through sign reversal.

## Reproduce

Source the lane environment. In a separate checkout set RUST_TREE
to the pinned Exact3 root and use the tools and output directories
in [PORTING.md](../../../PORTING.md). Run from this directory.

- `./check.sh` captures the reference, compares [vectors](oracle/vectors.txt),
  runs the three K test builds and Wasm, compares a million Plan
  images through each app constructor, tests the linked adapter,
  rejects early returns and Rust substitutions, checks directed edits
  and recorded mutation inputs, then writes [evidence.json](evidence.json).
- `./check.sh audit` refreshes the affected mechanical samples before
  the full check. [Current inputs](oracle/sweeps.json) preserve the
  [first samples](oracle/mutations.json) and the
  [lifetime sample](oracle/sweeps-pre-seams.json). The three new
  shared imports use the lead's own checks. No group kernel changed
  after its sample.
  The [five equivalent edits](mutation-survivors.tsv) remain documented.
- `python3 oracle/tier2.py` runs the separate host shaper feature
  with reference, replacement and forced bypass.
- `./check.sh bench` prints rotated paired samples. Run
  `python3 oracle/summary.py` for the [recorded samples](oracle/bench.tsv).
  [Research](research.md) gives the timing rule and limitations.

The six group implementation files contain 316 K lines. Local
scaffolding comprises 363 K replay lines, 183 Rust adapter lines,
50 Rust loan lines, 821 other Rust harness lines, 833 Python lines
including adapter generation, and 19 shell lines. The 162 unchanged
Plan files (21,912 lines) and parent providers are separate dependencies.
None of this scaffolding or vendored code counts toward coverage.
