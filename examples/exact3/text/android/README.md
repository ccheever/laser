# Android Tier-2 text in Laser K

Experimental port of exact-text-android. Shipping Rust stays in place.
K implements the portable shaper and controls the Android JNI bridge.
The host supplies the JNI function tables. See [coverage](coverage.csv) and [evidence](evidence.json).

| Rust public surface | K counterpart | Ownership |
|---|---|---|
| SYSTEM_REGULAR_FACE, SYSTEM_BOLD_FACE | TA_REGULAR, TA_BOLD | Immutable UTF-8 literals |
| HostGlyph { id, face_key, advance, x_offset, y_offset, utf16_index } | ta_decode and ta_finish glyph rows | K interprets raw float words and UTF-8 face spans. Host supplies platform glyphs. |
| HostShapedRun { glyphs, total_advance }, Default | ta_decode result or host completion | Owned K output, Rust projects the public vector and f32 |
| HostShapeRequest { context, target_utf16_start, target_utf16_len, face_key, size, weight, rtl, lang_tag } | ta_begin request | K chooses ranges, language, face and style. Host borrows the request for one call. |
| AndroidShaperBridge::{shape_run, font_metrics, word_boundaries, provider_version} | ta_begin, ta_metrics, ta_words and completions | K selects operations and consumes replies. Rust invokes the supplied bridge. |
| Utf16Map::{default, fill, unit, byte, unit_len} | ta_fill, ta_at, ta_units | K owns both offset arrays, including the sentinel |
| AndroidFonts::{default, new, register_custom_stack, intern, resolve_font} | ta_init, ta_register, ta_intern, ta_resolve | K owns ordered keys, weights, stack replacement, style suffixes and stable IDs |
| AndroidFonts::{face_key, faces, lang, lang_tag, clear_environment_caches} | ta_face, ta_names, ta_lang, ta_tag, ta_clear | K owns catalogue, locale IDs and metrics. Rust retains projections for borrowed str and tuple slices. |
| AndroidShaper::{new, bridge, fonts, reset_session_caches} | TaSession, ta_reset | Separate K owners for runs and the replaceable font catalogue. Rust retains the bridge and public fonts handle. |
| Shaper::{shape, metrics, fallback, word_boundaries, capabilities} | ta_begin, ta_finish, ta_metrics, ta_fallback, ta_words, ta_capabilities | K owns validation, cache lookup, one-shot windows, eviction, normalization, segmentation and publication |
| monotone_clusters | ta_monotone | K edits the caller's cluster column |
| decode_packed_run | ta_decode | K validates counts, lengths, UTF-8 and indices before publishing |
| jni::JniAndroidShaperBridge::{new, drop} | TaJni.turn, method | K owns VM, object and method tokens, class lookup, exception handling and reference release. Rust calls JNI. |
| JniAndroidShaperBridge::{shape_run, font_metrics, word_boundaries} | TaJni.turn, units, finish, read | K constructs UTF-16 and Java arguments, selects array regions and projects replies, including malformed runs and fallbacks. |
| JniAndroidShaperBridge::provider_version | TaJni.version | K formats the retained signed API level on demand. |

## Session boundary

The adapter sends one operation to `TaSession.step`. The result is the
number of words to retrieve with `read`. A zero count signals a failed
invocation. The trusted driver supplies correctly sized command packets
and drops a failed operation. Raw wire data goes through the checked
`ta_wire` entry. Its zero means a malformed run. An empty successful
run still has a word for the advance.

| Input | Reply and next operation |
|---|---|
| 0 through 9 | Initialize, intern, resolve, register, language, face index, language index, face suffix, clear metrics, reset |
| 10 shape, 12 fallback | Final data starts with 0. A 1 requests shape_run with context range, UTF-16 start and length, weight, direction, face and locale. Send 11 or 13 with the original request and returned glyph rows. |
| 14 metrics | A 2 requests font_metrics. Send 15 with seven metric payloads. |
| 16 words | A 3 requests word_boundaries. Send 17 with presence and offsets. A 4 requests provider_version and carries the provider and normalized boundaries. |
| 18 | Three capability bits |

K retains one outstanding opcode and accepts only its completion.
When a host callback unwinds, the driver calls `TaSession.cancel` and
refreshes the catalogue before propagating the original panic payload.
An already resolved face survives. A subsequent request can proceed. The
Rust driver owns the synchronous call frame and lends its original text
and argument words again on completion. The protocol is private, with
one driver and no externally supplied completion handles. No cancellation
API exists in the original trait. A catalogue snapshot crosses between
K owners on shape and fallback so exchanging two public fonts fields leaves
the run caches in their original shapers. Metrics follow the catalogue.
Generated owner destruction releases the arenas. Rust materializes the
public return types and borrowed face and language views.

## JNI boundary

[TaJni](jni/bridge.lsrk) has one synchronous driver. Start open, shape,
metrics, words or drop with 0 through 4. Resume with 5 and the previous
result plus the GetEnv status. A return of 0 or 1 ends the operation.
Other returns are the JNI table slot to call. The command buffer holds
the receiver, object and method handles and the Java argument slots.
The driver lends the original strings and words until the operation
ends. A string request identifies the input for `units`. A method
request gets two NUL-terminated strings from `method`. K consumes the
copied array in `finish` and publishes only the completed reply.

[The shim](oracle/adapter/jni.rs) performs GetEnv, GetObjectClass,
GetMethodID, NewGlobalRef, DeleteGlobalRef, DeleteLocalRef, NewString,
CallObjectMethodA, ExceptionCheck, ExceptionClear, GetArrayLength and
GetByteArrayRegion, GetIntArrayRegion or GetFloatArrayRegion. It supplies
aligned argument and copy buffers and converts public values. It assumes
the Android little-endian ABI and valid JNI pointers for the unsafe
constructor. The platform owns Java objects. K decides which references
to release and when. The driver has no reusable reference table.

The stock Android module is compiled from its unchanged source against
simulated JNI tables. The Cargo overlay makes the K-backed JNI module
visible on this host. A separate Cargo client reproduces the same traces
because the upstream macOS tests never construct that bridge. These
runs do not exercise ART, the Kotlin implementation or an Android device.

## Reproduction

Load the port environment and set `RUST_TREE` to the pinned Rust checkout.
Run from this directory. The script keeps build products under
`CARGO_TARGET_DIR`, uses `LASER_CACHE_DIR`, and compares the vendored
files to this Laser checkout. The K-only build needs no Rust tree.

| Command | Scope |
|---|---|
| `./check.sh` | Regenerate and compare the oracle, check Lean and all three test builds, run Wasm and native comparisons, test the scratch overlay and exercise mutations. Writes the new evidence.json under the build directory. |
| `./check.sh build` | Build and verify the portable library and both native owners from K alone. |
| `./check.sh replay` | Replay the portable and shaper cases with the three Laser test builds. |
| `./check.sh recover` | Check abandoned calls and distinct map, face and language indices with session vectors. |
| `./check.sh entries` | Compare all public operations with stock and require a successful runtime binding call for each. Includes caught host panics and retries. |
| `./check.sh jni-replay` | Replay the JNI vectors and refusal probes with all three Laser builds. |
| `./check.sh jni` | Build and verify the JNI owner, replay vectors, compare 10,000 generated sessions and check JNI bypasses. |
| `./check.sh bench` | Compare optimized Rust and K on 256 reordered glyphs and on complete simulated JNI sessions. Alternate order and check outputs. |

The check prints the path to the new receipt. By default it is
`$CARGO_TARGET_DIR/ta/evidence.json`. Set `TA_SUFFIX` to give concurrent
runs separate working directories. Even `./check.sh harvest` writes
candidate vectors only in the build directory. The tracked evidence and
vectors are snapshots for comparison. The default check leaves them intact.

The audit instruments a scratch copy of the generated bindings. It checks
30 public entry points, including constructors, borrowed views and drop.
A separate client uses the original Rust implementations with identical
session prefixes. Each stock substitution must produce the same output
and fail the binding check for the selected call. Fallback arithmetic
compares NaNs by class. Other values, including both signs of zero, and
copied wire, JNI and glyph payloads are checked bit for bit.

The scripts require Python 3, Node, Cargo and rustc from the pinned
environment. The all-tests command retains the upstream ignored tests.
The adapter overlay copies only the public boundary declarations from
the pin, replaces both implementation files and leaves test files byte-identical.

### Scaffolding excluded from coverage

There are 970 implementation lines of K, 2,098 unchanged vendor lines,
593 Rust adapter lines including its link script, and 1,645 other Rust
harness and benchmark lines. The scratch overlay copies 47 lines of
public constants, data types and the bridge trait. The oracle also
uses 426 K test lines, 785 Python lines and 60 JavaScript lines.
Generated bindings, vectors and mutation logs are excluded from those counts.
