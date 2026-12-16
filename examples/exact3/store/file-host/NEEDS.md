# External K interfaces for file-host

Paths below are relative to `store/file-host/` at the Rust pin. Line counts
are whole-file counts. Requests overlap. The current provider sources in
`vendor/` are copied unchanged from the merged store tree. Keep those
declarations with their owners. A token for a foreign object in a file-host
record names a loan from that owner.

The web crate now publishes SwIo. Use its unchanged
[shared/io.lsrk](vendor/web/shared/io.lsrk) for the request row.
sw_io_ask reserves an operation, sw_io_answer delivers its completion,
and sw_io_take consumes the answer. Preserve the original offset and
charge only the actual count on a short read. This supplies the row
transport for FileLayer. The live store, stream and callback payloads
below are still needed.

The web-host provider now supplies the debt ledger. Store joins the
provider's debt.lsrk and the unchanged web types with wh_rate. K
updates the 14 ledger words and computes the batch share. A handle
supplies storage, borrowed batch lengths and the latest Pace.

| Crate | Type | K interface needed and current provider | Waiting rows and lines | Lines |
|---|---|---|---|---:|
| exact-store-web | Host, WebDirectory, Store, Pace, Options, Config | Expose the live handle, mutable open, settlement and maintenance state and their callbacks. Group K has worker and extent functions. A native adapter needs the same owner as the browser path. | `src/lib.rs` (960), `tests/partition/mod.rs` (49) | 1,009 |
| exact-store-web | Slot, Selector, Layout, Ids | Expose typed storage shared with the slot codec and generation selection. Use A/header, A/heads, A/slot and A/layout slice codecs already vendored. Preserve the complete hydrated layout on retry. | `src/native/kind.rs` (210), `tests/partition/mod.rs` (49), `src/native/heads.rs` (126), `src/native/volume.rs` (1341), `src/native/open.rs` (473), `src/native/segments.rs` (537) | 2,736 |
| exact-store-web | Group, Segment, replay chain | Expose the mutable stream and its repair and image loans across an append, reopen, seal or failed barrier. F/group and F/chain supply slice operations. | `src/native/log.rs` (364), `src/native/segments.rs` (537), `src/native/open.rs` (473), `src/native/volume.rs` (1341), `tests/native/fill.rs` (222), `tests/native/witness.rs` (673) | 3,610 |
| exact-store-web | reservation, manifest and runs | Expose the live reservation and manifest file inventory with staging, installed layout and failure ownership. A/manifest, C/manifest, J/reserve and shared/job are present. | `src/native/volume.rs` (1341), `src/native/segments.rs` (537), `tests/partition/mod.rs` (49), `src/disk.rs` (807) | 2,734 |
| exact-store-api | Batch, Range, Admission, Refusal, Value | Publish typed batch and answer loans with the full refusal payload and an admission continuation for StoreRead. Preserve unknown outcomes. SapiRefusal supplies the kind and reason index. The owner must retain the reason text and numeric detail. | `src/lib.rs` (960), `tests/partition/mod.rs` (49), `src/disk.rs` (807), `src/native/kind.rs` (210), `src/native/publication.rs` (341), `powercut/guest.rs` (555), `powercut/ledger.rs` (368), `src/fault.rs` (424) | 3,714 |
| exact-store-files | NativeNames, FileRequests, FileLayer, Refusal | SflIo and SflRefusal now supply request and reply codes. Share the live reason table and failure payload across named publication, creation, removal, reads and syncs. Store the original error until the final response. | `src/disk.rs` (807), `src/native/names.rs` (594), `tests/partition/mod.rs` (49), `src/native/log.rs` (364), `src/native/volume.rs` (1341), `src/lib.rs` (960) | 4,115 |
| exact-store-faults | NativeOp, Files | Share operation rows and image identity across record, release and replay. The disk model is vendored and linked. It has a 16 MiB bound on an individual image. | `src/fault.rs` (424), `src/native/names.rs` (594), `tests/partition/mod.rs` (49) | 1,067 |
| exact-store-reader | Outcome | Expose the independent reader result, damage category and ordered row loans for the guest comparison. | `powercut/guest.rs` (555) | 555 |
