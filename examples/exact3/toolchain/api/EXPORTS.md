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
