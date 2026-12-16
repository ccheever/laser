# Android Tier-2 text in Laser K

Experimental port of exact-text-android. Shipping Rust stays in place.
K implements the portable shaper in src/lib.rs. The Android JNI module stays
with the platform. See [coverage](coverage.csv) and [evidence](evidence.json).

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
| jni::JniAndroidShaperBridge::{new, drop, shape_run, font_metrics, word_boundaries, provider_version} | Android host, untouched | Platform-specific JNI table calls, references and Kotlin interaction stay together under the host-file rule |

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

K retains one outstanding opcode and accepts only its completion. The
Rust driver owns the synchronous call frame and lends its original text
and argument words again on completion. The protocol is private, with
one driver and no externally supplied completion handles. No cancellation
API exists in the original trait. A catalogue snapshot crosses between
K owners on shape and fallback so exchanging two public fonts fields leaves
the run caches in their original shapers. Metrics follow the catalogue.
Generated owner destruction releases the arenas. Rust materializes the
public return types and borrowed face and language views.

## Reproduction

Load the port environment and set `RUST_TREE` to the pinned Rust checkout.
Run from this directory. The script keeps build products under
`CARGO_TARGET_DIR`, uses `LASER_CACHE_DIR`, and compares the vendored
files to this Laser checkout. The K-only build needs no Rust tree.

| Command | Scope |
|---|---|
| `./check.sh` | Regenerate and compare the oracle, check Lean and all three test builds, run Wasm and native comparisons, test the scratch overlay and exercise mutations. Writes evidence.json. |
| `./check.sh build` | Build and verify the portable library and native owner from K alone. |
| `./check.sh replay` | Run all committed cases with the three Laser test builds. |
| `./check.sh bench` | Compare optimized Rust and K on the monotone pass for 256 reordered glyphs. Alternate order, reset the input each iteration and check all cluster values via a rolling checksum. |

The scripts require Python 3, Node, Cargo and rustc from the pinned
environment. The all-tests command retains the upstream ignored tests.
The adapter overlay copies only the public boundary declarations from
the pin and leaves the platform module and test files byte-identical.

### Scaffolding excluded from coverage

There are 690 implementation lines of K, 2,098 unchanged vendor lines,
345 Rust adapter lines including its link script, and 825 other Rust
harness and benchmark lines. The scratch overlay copies 47 lines of
public constants, data types and the bridge trait. The oracle also
uses 267 K test lines, 467 Python lines and 60 JavaScript lines.
Generated bindings, vectors and mutation logs are excluded from those counts.
