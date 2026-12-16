# Toolchain API shared K v1

Vendor the [shared directory](shared/) together. Concatenate its `.lsrk` files in bytewise filename order, once, before the consumer. This set builds independently of the Rust tree, oracle and JSON dispatcher. [types.lsrk](shared/types.lsrk) fixes the public record names, field order and widths. The operations below use the `tc_` prefix.

## Lifetime and return values

One owner keeps the text store `s: Slice[u32]` and any associated row buffers alive until the last callback completes. Text fields hold an offset `a` into that store. The UTF-8 bytes occupy the low byte of each cell from `a+5` for `s.at(a+2)` cells. Zero denotes absence. An empty string has a handle. Use `tc_copy_text` for contiguous bytes. Use `tc_store_text` at cell 5 in a fresh store, then at `tc_text_end` of the last allocation. It returns 0 for invalid UTF-8, 1 for shortage or the allocated handle. After decode append at `s.at(6)`. Text and row IDs are local to their store. Supply only handles returned by K for that store.

Readers copy their input. A read returns 2 on success, 1 for insufficient workspace and 0 for rejected input. Writers return one plus the required byte length, or zero for an invalid value. Publish only a complete result. Discard scratch on failure and retry with larger buffers on shortage. All edited buffers must be disjoint. A fresh decode overwrites its store. Give each outstanding call its own storage or retain a separate slice of a larger allocation. Keep all signed fields immutable across verification. Release the storage only after the final borrower returns.

## ReleaseHead

[head.lsrk](shared/head.lsrk) implements `tc_read_head` and `tc_write_head` on `tc_ReleaseHead`, including both object and positional input. Decode checks the API shape. `tc_check_head` then returns 0 for an invalid head, 1 for an invalid signature encoding or 2 to request Ed25519 verification. Pass the exact bytes from `tc_signed_message` and `tc_signature_bytes` to the toolchain verifier with its trusted key. Call `tc_finish_head` on the same row with the verifier result. It additionally returns 3 for an unsupported signed target and 4 for acceptance. Only 4 publishes a verified head. The API does no key selection or cryptography. The commit, record digest, core digest and signature stay in the caller's store throughout.
