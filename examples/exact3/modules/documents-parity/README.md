# Documents parity

| Rust item | K interface | Owner |
|---|---|---|
| FileProtectionClass, FileStoragePolicy | doc_policy, doc_parse_policy | K class names and backup bit |
| KeptDocumentIdentity, KeptDocumentEntry | doc_entry, doc_decode | K encodes tagged identities and entry fields. Caller lends UTF-8 and numeric fields. |
| DocumentsError, validate_android_saf_uri | doc_saf, doc_diagnostic and operation statuses | K selects errors and tree flag. Host supplies OS messages. |
| atomic_write_synced | doc_write, doc_stage | K orders stage, sync, close, rename and parent sync. Host holds handles and issues requested filesystem calls. |
| CrossPlatformKeptStore, open | doc_open | K parses and checks the manifest and initializes the ordered entry store. Host owns path and file I/O. |
| keep, get, len, is_empty | doc_keep, doc_get, doc_count, doc_save | K controls identity validation, numbering, insertion, lookup, serialization, checksum and publication. Caller retains storage and Rust reference views. |
| MultipartPart, StreamingMultipartReader, new, content_type_header, Read::read | doc_boundary, doc_header, doc_read | K owns the frame cursor, part selection and transitions. Caller holds stream handles and loans read buffers. |

Run ./check.sh or ./check.sh bench after sourcing lane-env.sh. The baseline is successful SAF URI validation, alternating release runs with equal results required.

The adapter is 353 lines. It projects public Rust types, holds filesystem and reader resources, caches immutable borrowed get results and supplies expandable loans. The Rust harness is 380 lines plus 11 benchmark lines. Generated bindings stay in scratch. Generic Serde traits remain Rust projections. K handles manifest JSON itself. K computes diagnostic positions and field errors. Exact error text outside the 37 malformed input vectors remains unverified.

The store's private index starts with next number, count and append cursor. Initialize with doc_open. Only publish these bytes and the accompanying blob together on success. On short storage, grow both and retry. Save failure retains a successfully inserted row. A trap discards the unpublished job. Release both loans at drop. Stream state is three initially zero words. The caller supplies each header frame, keeps body handles until EOF, and answers a body request with the actual byte count. A failed read leaves the request pending. Dropping a reader discards its remaining handles.

The driver prepares the actual registry dependency closure under lane scratch. It prunes unrelated workspace members and transitive dev dependencies with offline cargo tree, checks remaining registry pins against the reference lock, then builds and tests with --offline --locked. It overlays only the selected crate for integration and restores it on exit. The registry uses the crate as a dev dependency. The reported 10 registry tests are the same suite for each crate.

The build joins files in oracle/order and normalizes indentation only in scratch. See evidence.json for command lists, test names, counts and verification sites. The benchmark warms each release executable, checks equal results, alternates order for seven pairs and reports elapsed nanoseconds and process peak RSS in bytes.
