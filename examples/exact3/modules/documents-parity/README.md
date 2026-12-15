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
