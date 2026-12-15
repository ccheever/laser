# Independent recovery

Experimental interface for exact-store-reader. Coverage tracks implementation separately.
All names below have the prefix sr. A read borrows an immutable directory for one call.
K owns parsing, status precedence, scratch allocation, merging, and publication.
The caller owns the input bytes and return buffer. A capacity failure discards the
unpublished result. The Rust oracle is test scaffolding.

| Rust | K interface and owner |
|---|---|
| Outcome New, Store, NotAByteStore, Unsupported { format }, DifferentStoreKind { found }, CannotRecover(Rule) | sr result tag and payload, published by read |
| Store rows, epoch, last_commit, runs, logs, reserved, debris | srStore counters and ordered sequences, merged by recovery |
| Rule NoManifest, Manifest, Missing, Header, FirstUnit, LostFlushed, Entries, Sequence, RunFooter, RunIndex, RunBlock | sr rule codes in declaration order, chosen by decoder |
| read | sr_read, K owns slot selection and recovery |
| read_numbered_directory | sr_directory, K owns format detection and name conversion |
| native_directory | sr_native_directory, K verifies partition and formats store identity |
| NativeHead generation, root, next, logs, files, identities, frames, ends, commit, durable, synced | srHead, decoded from immutable slots |
| native_head | sr_native_head, K validates slots and chooses generation |
| native_log_end | sr_native_log_end, K owns segment walk, end and clean flag |
| read_native | sr_native, K owns tables, values and reconstructed logs |
| read_native_synced | sr_synced, K owns truncation and durable fallback |
| read_native_moving, NATIVE_READ_ATTEMPTS | sr_moving, SR_ATTEMPTS, K owns retry count and snapshot selection, caller supplies snapshots |
