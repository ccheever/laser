# Documents parity

| Rust item | K interface | Owner |
|---|---|---|
| FileProtectionClass, FileStoragePolicy | doc_policy | K class names and backup bit |
| KeptDocumentIdentity, KeptDocumentEntry | doc_entry | K encodes tagged identities and entry fields. Caller lends UTF-8 and numeric fields. |
| DocumentsError, validate_android_saf_uri | doc_saf and operation statuses | K selects errors and tree flag. Host supplies OS messages. |
| atomic_write_synced | doc_write | K orders stage, sync, close, rename and parent sync. Host holds handles and issues requested filesystem calls. |
| CrossPlatformKeptStore, open | doc_open | K parses and checks the manifest and initializes the ordered entry store. Host owns path and file I/O. |
| keep, get, len, is_empty | doc_keep, doc_get, doc_count | K controls identity validation, numbering, insertion, lookup, serialization, checksum and publication. Caller retains storage and Rust reference views. |
| MultipartPart, StreamingMultipartReader, new, content_type_header, Read::read | doc_boundary, doc_header, doc_read | K owns the frame cursor, part selection and transitions. Caller holds stream handles and loans read buffers. |

Run ./check.sh or ./check.sh bench after sourcing lane-env.sh. The baseline is successful SAF URI validation, alternating release runs with equal results required.

The adapter is 348 lines. It projects public Rust types, holds filesystem and reader resources, caches immutable borrowed get results and supplies expandable loans. The Rust harness is 300 lines plus 5 benchmark lines. Generated bindings stay in scratch. Generic Serde traits remain Rust projections. K handles manifest JSON itself. Syntax errors have a generic Io message. Exact serde_json diagnostics for arbitrary malformed input remain open.

The store's private index starts with next number, count and append cursor. Initialize with doc_open. Only publish these bytes and the accompanying blob together on success. On short storage, grow both and retry. Save failure retains a successfully inserted row. A trap discards the unpublished job. Release both loans at drop. Stream state is three initially zero words. The caller supplies each header frame, keeps body handles until EOF, and answers a body request with the actual byte count. A failed read leaves the request pending. Dropping a reader discards its remaining handles.
