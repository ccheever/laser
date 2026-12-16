# Independent audit response

## X-1 — returning Rust's answer after calling K

The old call counter accepted a discarded return. Each of the 11 operation probes now runs once normally and once with a single changed result in a test copy of the generated bindings. The watch is local to the thread and starts after setup. It changes a value, output or state only after ABI success. The public result or effect must change. Each probe also runs against plain Rust and must report a missing K call.

For the discard control, oracle/run.py inserts a real call to doc_saf in the original Rust validate_android_saf_uri body and discards its answer. The check requires calls::saf to report `ignored K result doc_saf`. A missed call, compile failure or unrelated panic fails the control. The evidence records the seeded source digest and the probe results. The ordinary crate and registry tests run without the watch. These probes establish dependence for the tested operations and inputs.

## E-1 — native link on the audit host

The auditor's linker rejected an SDK target in a macOS 27 text stub. Both native arms linked and passed here on macOS arm64 with Homebrew LLD 22.1.8. The driver still requires both native arms. We could not verify the auditor's toolchain here.

## Ownership and replay on compiler 3214567e (Update 7)

The row stays partial. The FileProtectionClass derive has been replaced with a Rust visitor using K tag and label selection. The other three derives, arbitrary Read implementations, filesystem calls and OS messages remain Rust. The public policy comparison includes full diagnostics. The separate K policy parser now borrows a stack from its caller. The new test_doc_deep_policy first failed at 200 nested arrays and now checks the exact 201-byte stack and its short neighbor. The store transcript still covers both identity errors, compact manifests and the long name after 43 empty names. Other malformed document diagnostics remain unverified.

All vendored base files match snapshot 007. The per-file sweep records in mutation-sweep.tsv account for 310 seeded edits, 274 refused immediately, 23 refused by additional tests and 13 equivalent edits. See mutation-survivors.tsv for the reasons. Unchanged files retain their previous compiler pins.

## Earlier findings and results at the time

### D1 — deep ignored values

The initial replay failed at depths 127, 128 and 200. The manifest syntax pass now borrows the input-sized text workspace for its iterative stack before decoding any entry. The diagnostic pass borrows its output space. No fixed recursion limit applies to the manifest open path. The Rust oracle generates a valid 48-entry manifest and injects an extra field with 126, 127, 128 or 200 nested arrays. Each case compares the open result and entry count. The separate policy helper still uses a fixed scanner workspace.

### D2 — diagnostics and ownership

The four new error vectors also failed before the repair. The scanner rejects a second digit after a leading zero and locates an unpaired high surrogate at its missing escape. A complete JSON prefix followed by invalid UTF-8 reports trailing characters at the next byte. Numeric type errors render a parsed decimal through the shared K number routines. The comparisons check the complete Rust messages for version 01 and 1e0, trailing input at column 25600 and a surrogate at column 80. Additional K tests exercise malformed escapes, negative numbers and long unknown names.

The source row is partial. Rust retains the public Serde derives for FileProtectionClass, FileStoragePolicy, KeptDocumentIdentity and KeptDocumentEntry. K parses and emits the persisted manifest, sequences writes, and controls checksums and state. Rust performs filesystem and reader operations. The diagnostic comparisons cover a sample. Precedence with several errors and wording for other malformed values may still differ.

### D3 — buffer and parser mutations

`test_doc_exact_capacity` tests both exact-fit writes and their one-byte-short neighbors. It calls the field reader directly on an empty value so that the end-equals-start case reaches the helper. The full check seeds all three changes. The entries EOF guard, the zero-width Boolean span and the policy length change are equivalent under the preceding validation or loan bounds. See `mutation-survivors.tsv` for each reason.

### D4 — runtime lookup

The public get method calls `doc_get` directly and uses its returned span to decode the row. It returns None on the zero sentinel. The debug integration suite also checks the span against `doc_at`. The unchanged Rust store tests exercise this path through the linked K library.

### D-R2-1 through D-R2-4

The public store probe in oracle/store.rs first ran against the unmodified crate and the previous adapter. The previous adapter accepted both bad identity maps, refused compact stores and panicked while saving the 44th entry. The full check compares each transcript with the committed Rust result and with the other implementation.

- D-R2-1. K requires the selected variant to be the first and only member. Both the extra key and the earlier ill-typed WindowsNtfs variant are refused with Rust's diagnostic. The fixed K tests include a one-member identity with whitespace around the colon.
- D-R2-2. The Rust adapter grows the unpublished index and blob on the K short-storage status, then repeats open. The probe compares positional stores with 9, 10, 20 and 40 rows. K hashes incoming order before sorting unsorted entries by number and original offset. Duplicate numbers retain the last row.
- D-R2-3. Save retries with a larger loan before any slicing on DOC_BAD. After 43 empty names the 3,888-byte name succeeds. The probe compares the returned URL length, file size, SHA-256 of the bytes, and the reopened count and name.
- D-R2-4. The committed high-surrogate vector exercises the inclusive endpoint U+DBFF. The check changes the exclusive bound from 56320 to 56319. Additional vectors exercise invalid escapes, low surrogates, a control byte and an invalid second escape following a high surrogate.

The source remains partial for the four public Serde derives and unverified diagnostics outside the compared grammar. Rust performs filesystem and reader calls. K decides the operation sequence, entry layout, lookup, serialization and checksum. The generated comparison uses Rust's public file open on every input and gives the same bytes to the adapter's in-memory open path. The public probe separately covers actual I/O on both sides.
