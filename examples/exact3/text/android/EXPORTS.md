# Android text exports for K callers

| Rust surface | K operation or owner | File to vendor unchanged |
|---|---|---|
| `AndroidShaper` | `TaAndroidStyle`, `ta_android_shape`, `ta_android_fallback`, `ta_android_metrics`, `ta_android_word_boundaries` over `TaSession` | [shared/android_shaper.lsrk](shared/android_shaper.lsrk) alongside the [session owner](session.lsrk) |
| `AndroidShaperBridge` | `TaBridgeCall`, `ta_bridge_call`, `ta_bridge_args`, `ta_bridge_bytes`, `ta_bridge_size`, `ta_bridge_complete` with `TaJni` | [shared/android_shaper.lsrk](shared/android_shaper.lsrk) alongside the [JNI owner](jni/bridge.lsrk) |

The Tier-2 adapter in `android/hybrid` already uses both owners. The
new file has no imports. Copy it once beside the K caller and import
the records and the operations used by the caller. The host still
supplies the live Android VM and TextMeasurer. The four dependent
rows total 2,184 lines and remain under the hybrid lane's ownership.

## Stable records

All fields are `u32`, in the following order. These names and layouts
are frozen. Neither record retains a pointer.

- `TaAndroidStyle(font, size_bits, lang, features)` holds a font ID,
  raw f32 size bits, a language ID and feature bits.
- `TaBridgeCall(job, context_start, context_end, utf16_start, utf16_len,
  size_bits, weight, rtl, face_start, face_len, lang_start, lang_len)`
  indexes the paragraph by UTF-8 byte and the reply by word. Each
  word in the face and language spans carries one UTF-8 byte. UTF-16
  start and length describe the target relative to the context.

## Drive one request

Create one `TaSession()` for the catalogue, maps, caches and outstanding
request. `step(v, text, keys)` returns the exact word count for `read`.
Discard a failed owner on a zero count. Use the same owner to intern
a language with `[4]` and its UTF-8 bytes, register a custom stack with
`[3, id, byte lengths…]` and concatenated names, or reset caches with
`[9]`. Read faces from `[7, start]`. Its reply is the lesser of start
and the face count followed by rows of length, weight and name bytes.
Use `0xffffffff` as start to read just the count.

1. Build a request with a `ta_android_*` function. Shape takes half-open
   paragraph byte ranges for context and target. Fallback covers the
   paragraph. The four functions return 10, 6, 3 or 2 words respectively.
   Zero leaves the destination untouched on short space, a level over
   255 or a weight over 65535. Pass the returned prefix to `step` with
   the paragraph and empty keys. Pass empty text for metrics.
2. Call `ta_bridge_call` with that prefix, the exact reply and the text
   byte count. Job 0 is a final result, including cache hits and absent
   segmentation. All ones signals an invalid dispatch. For jobs 1–3
   use `ta_bridge_args` with five writable u64 words and `ta_bridge_bytes`
   for each required field. Retain the original request and paragraph
   until the callback completes. A host unwind calls `TaSession.cancel`.
3. For JNI, open a `TaJni()` with `turn` operation 0 and the VM,
   environment, local receiver, API level bits and zero. Lend eleven
   u64 words for the command. Drive each operation to completion with
   resume operation 5 as in the [JNI driver](oracle/adapter/jni.rs).
   Supply the strings below in order when JNI requests them.
4. For jobs 1–3 call `TaJni.finish` with the terminal status, size bits
   and copied arrays. Pass the exact `TaJni.read` result and original
   packed wire to `ta_bridge_complete`. The high 32 bits give the
   required completion words and the low 32 bits give the key bytes.
   Zero rejects malformed input or overflow. A short buffer leaves
   both outputs untouched. Grow and repeat only this conversion.
   `ta_bridge_size` packs the same counts for a custom bridge.
5. Submit both prefixes to the same `TaSession.step` with the original
   paragraph. Decode the new reply against the completion prefix.
   Job 4 adds the version to the returned provider and offsets. Call
   `TaJni.version` with 24 bytes of space. **JNI turn 4 releases the
   global reference.** Use it only when closing the bridge.

| Job | Bridge operation | Strings or result | Completion opcode |
|---|---|---|---|
| 1 | `shape_run` | Context, face, language | 11 shape or 13 fallback |
| 2 | `font_metrics` | Face | 15 |
| 3 | `word_boundaries` | Paragraph, language | 17 |
| 4 | `provider_version` | Version bytes from the open owner | None |

## Build and test

[The K client](oracle/shared_client.lsrk) exercises the complete call
sequence with symbolic JNI handles. [The build script](oracle/shared.py)
puts the sibling import first, then `source.native_owner()` and
`source.join('jni/bridge')` once each. Copy [oracle/source.py](oracle/source.py),
the root K files, `jni/bridge.lsrk` and `vendor/` together if rebuilding
the owners. The [import tests](shared/android_shaper_test.lsrk) also
run with just the sibling file.

For a native adapter refresh, use `source.portable()` for `android`,
`source.native_owner()` for `owned`, and `source.private(source.portable())
+ source.join('jni/bridge')` for `jni_owner`. Keep `parts.lsrk`,
[oracle/integrate.py](oracle/integrate.py) and all four files under
[oracle/adapter](oracle/adapter/) together. The current adapter uses
the extra page methods. A caller using only the new sibling can keep
its existing owners for ordinary single-buffer requests. Long text,
large names and names beginning with NUL use the existing
[page protocol](README.md#long-strings).

Run `./shared/check.sh` without a Rust checkout for native, sanitizer,
Pilot, Lean and Wasm checks. It validates the [mutation sample](shared/mutations.tsv)
against the [recorded inputs](shared/evidence.json). Use
`./shared/check.sh all` with `RUST_TREE` for both the original crate
gate and the shared checks.
