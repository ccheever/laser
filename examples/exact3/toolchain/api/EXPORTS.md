# Toolchain API shared K v1

Vendor the [shared directory](shared/) together. Concatenate its `.lsrk` files in bytewise filename order, once, before the consumer. This set builds independently of the Rust tree, oracle and JSON dispatcher. [types.lsrk](shared/types.lsrk) fixes the public record names, field order and widths. The operations below use the `tc_` prefix.

## Lifetime and return values

One owner keeps the text store `s: Slice[u32]` and any associated row buffers alive until the last callback completes. Text fields hold an offset `a` into that store. The UTF-8 bytes occupy the low byte of each cell from `a+5` for `s.at(a+2)` cells. Zero denotes absence. An empty string has a handle. Use `tc_copy_text` for contiguous bytes. Use `tc_store_text` at cell 5 in a fresh store, then at `tc_text_end` of the last allocation. It returns 0 for invalid UTF-8, 1 for shortage or the allocated handle. After decode append at `s.at(6)`. Text and row IDs are local to their store. Supply only handles returned by K for that store.

Readers copy their input. A read returns 2 on success, 1 for insufficient workspace and 0 for rejected input. Writers return one plus the required byte length, or zero for an invalid value. Publish only a complete result. Discard scratch on failure and retry with larger buffers on shortage. All edited buffers must be disjoint. A fresh decode overwrites its store. Give each outstanding call its own storage or retain a separate slice of a larger allocation. Keep all signed fields immutable across verification. Release the storage only after the final borrower returns.

## ReleaseHead

[head.lsrk](shared/head.lsrk) implements `tc_read_head` and `tc_write_head` on `tc_ReleaseHead`, including both object and positional input. Decode checks the API shape. `tc_check_head` then returns 0 for an invalid head, 1 for an invalid signature encoding or 2 to request Ed25519 verification. Pass the exact bytes from `tc_signed_message` and `tc_signature_bytes` to the toolchain verifier with its trusted key. Call `tc_finish_head` on the same row with the verifier result. It additionally returns 3 for an unsupported signed target and 4 for acceptance. Only 4 publishes a verified head. The API does no key selection or cryptography. The commit, record digest, core digest and signature stay in the caller's store throughout.

## Refusal

[refusal.lsrk](shared/refusal.lsrk) exposes `tc_refusal(code, reason, remedy)`, `tc_display` and `tc_debug_refusal`. Use stable text handles for all three fields. Only a zero remedy invokes the general remedy. Debug preserves the distinction between None and Some of an empty string. [unicode.lsrk](shared/unicode.lsrk) contains the transition table checked against pinned Rust.

## Target, ArtifactTarget and Component

[tags.lsrk](shared/tags.lsrk) exposes `tc_parse_target`, `tc_parse_artifact`, `tc_parse_component` on raw bytes and matching `tc_format_target`, `tc_format_artifact`, `tc_format_component`. The latter selects the Debug name with `debug: true`. The typed records are `tc_Target`, `tc_ArtifactTarget` and `tc_ComponentTag`. IDs follow declaration order from zero. Artifact IDs 0–3 are host IDs, then iOS, simulator, Android and any. The first invalid IDs are 4, 8 and 12 respectively. `tc_validate_pack` and `tc_accepts_host` return false on invalid IDs. [names.lsrk](shared/names.lsrk) and [core.lsrk](shared/core.lsrk) contain the tables and pack relation used by both interfaces.

## Manifest, File and Part

[manifest.lsrk](shared/manifest.lsrk) reads the original JSON bytes with `tc_read_manifest`. Supply the text store, two separate mutable u64 slices for files and parts, and editable `tc_Manifest` and `tc_Problem` records. On status 0, pass the original bytes, failed store and problem to `tc_manifest_error` in [diagnostic.lsrk](shared/diagnostic.lsrk) before reusing them. It returns the reason for `toolchain.manifest-mismatch`. The reader checks the API schema. Archive contents, host policy and filesystem checks belong to the toolchain caller. `tc_write_manifest` uses the row fields and ordered maps, independent of the original input.

[rows.lsrk](shared/rows.lsrk) stores a count followed by four u64 cells per entry. The fields are name handle, digest handle, size and executable flag. Part rows use the archive size and a zero flag. Use `tc_clear_rows` to initialize a new map, `tc_put_file` and `tc_put_part` to insert or replace, and `tc_row_count`, `tc_file_at` and `tc_part_at` to enumerate in UTF-8 byte order from zero. Insert returns false on shortage and leaves the map unchanged. `tc_find_file` takes the name bytes and `tc_find_part` takes a component. An absent row has name zero. Positions can change after insertion. Text handles remain valid.

## Pack, Packed, Fetch and Installed

[jobs.lsrk](shared/jobs.lsrk) exposes `tc_pack_job` and `tc_fetch_job` with text handles for the paths, target, origin and commit or hash. Replace all four fields with `tc_edit_pack` or `tc_edit_fetch`. A missing handle returns false and keeps the previous job. Construct `tc_Packed` with the hash and total sizes. Use `tc_clear_rows` and `tc_put_size` on a separate u64 map (a count and four cells per file) to store both sizes by name. `tc_write_packed` publishes that map in sorted order. `tc_write_installed` takes `tc_Installed` with a directory handle and fetched byte count. JSON paths require UTF-8.

## CatalogReleasePin, CatalogReleaseStatus and CatalogPartPin

[catalog.lsrk](shared/catalog.lsrk) provides `tc_catalog_status` on a text handle and `tc_status_name` on a `tc_CatalogReleaseStatusTag`. Active is 0, withdrawn is 1 and 2 means invalid. Build a `tc_CatalogReleasePin` with `tc_release_pin` (version zero means absent). Insert `tc_CatalogPartPin` rows with `tc_put_pin_part` into a temporary ordered map. Initialize three disjoint u64 buffers with `tc_clear_rows` or zeros.

| Buffer | Cell count |
|---|---|
| Temporary parts | 1 + 4 per part in this release |
| Page | 1 + 10 per release |
| Retained parts | 1 + 1 per release + 4 per part across releases |

`tc_catalog_add` appends the release and copies its map. On shortage it leaves both buffers intact. Clear the temporary map between releases. Keep the text store, page and retained parts together. Read `tc_row_count(page)` releases with `tc_catalog_at` in insertion order, then `pin.parts_count` parts with `tc_catalog_part_at` in name order. Both use zero-based indices. Past the end, status is 2 or the part name is 0. `tc_write_pin` encodes a release obtained from the page.

## Android SDK and staging

[android.lsrk](shared/android.lsrk) exposes the discovery protocol in [android_sdk.lsrk](shared/android_sdk.lsrk) as `tc_sdk_observe`. Send an observation object starting with `{}` for root discovery or with the SDK path and fallback policy for jar discovery. A leading question mark requests a host observation. Repeat with the answer, using null for a miss. The return is bytes plus one, zero for rejection or u64 maximum for workspace shortage. See [the adapter](oracle/adapter/android.rs) for the observation keys. Keep the chosen root and platform jar handles in `tc_android_installation` and check `tc_android_ready` before use.

`tc_android_stage` records builder, temporary path, final bundle and release mode. Check `tc_android_packaged` on the APK prefix and total length before rename. The CLI owns file I/O, hashing, temporary cleanup and rename. Pass its revision handle and rename result to `tc_android_complete`. Only a successful completion publishes bytes and revision. `tc_write_android` then encodes the public Android result from CLI release.rs.

## ReleaseReceipt

[receipt.lsrk](shared/receipt.lsrk) exposes `tc_read_receipt` and `tc_write_receipt` for `tc_ReleaseReceipt`. Decode accepts the three named fields in any order or a three-element positional sequence. Encode emits sequence, head_sha256 and signed_at in that order. Both counters use the full unsigned 64-bit range.
