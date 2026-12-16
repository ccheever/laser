# Android Tier-2 text in Laser K

Experimental port of exact-text-android. Shipping Rust stays in place.
The interface below is the implementation plan. See coverage.csv for verified scope.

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
| AndroidShaper::{new, bridge, fonts, reset_session_caches} | TaSession, ta_reset | One K owner per session. Rust holds the bridge and exposes the public fonts handle. |
| Shaper::{shape, metrics, fallback, word_boundaries, capabilities} | ta_begin, ta_finish, ta_metrics, ta_fallback, ta_words, ta_capabilities | K owns validation, cache lookup, one-shot windows, eviction, normalization, segmentation and publication |
| monotone_clusters | ta_monotone | K edits the caller's cluster column |
| decode_packed_run | ta_decode | K validates counts, lengths, UTF-8 and indices before publishing |
| jni::JniAndroidShaperBridge::{new, drop, shape_run, font_metrics, word_boundaries, provider_version} | Android host, untouched | Platform-specific JNI table calls, references and Kotlin interaction stay together under the host-file rule |

Run `RUST_TREE=/path/to/pinned/exact3 ./check.sh` with the port environment
loaded. Use `./check.sh bench` for paired timings of the monotone pass over
reordered clusters. Compare raw times in alternating order, with identical
input resets, outputs and checksums. Report memory separately. Timing is
descriptive and does not authorize a shipping change.
