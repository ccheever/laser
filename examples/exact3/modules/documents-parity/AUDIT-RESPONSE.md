# Independent audit response

## Round 4 on 3214567e

### X-R4-1

Every 257th iteration is eligible for a repeat after comparison with the unmodified Rust answer. The comparison example arms a thread-local watch for one named binding, consumes it only after a successful K call and requires the changed result to reach the caller. The scratch negative control must fail with `missing K call doc_saf in saf`. A build failure, different assertion or silent fallback fails the check.

The scratch fault calls the original SAF validator for URIs longer than eight bytes. The generated comparison must miss doc_saf. Boundary probes repeat construction. Record probes use successful decodes and manifest probes require the compact open status and the segmented digest decision independently. Each manifest is counted once.

The run recorded 18,202 changed answers across entry 1,125, identity 1,869, manifest 1,938, manifest_pages 1,938, multipart 3,892, policy 1,572, protection 1,976, saf 3,892. These are sampled dependencies, separate from the fixed operation probes and the ordinary one-million-input comparisons.

### Manifest length and number exhaustion

The old u32 conversion of the file size is gone. Files over 16 MiB go through doc_manifest_part in 64 KiB windows. A test reader supplies 2^32 spaces and a checksummed manifest without allocating a four-gigabyte file. K carries quote, escape and whitespace state across windows. A large retained payload or a diagnostic requiring original positions goes through the typed visitor over the original bytes. This second pass uses Rust storage and Serde tokenization. K chooses field requests, checks the checksum incrementally, sorts and deduplicates input ordinals and resolves lookups. The generated comparison checks the compact, split and paged paths on the same million manifests. The runtime suite also compares paged updates and replacement against ordinary save bytes.

The K keep operation now retries with wrapping enabled only if the host addition survives the configured overflow checks. Two dev builds turn overflow checks and debug assertions in opposite directions. They compare return or panic, the stored entries and on-disk bytes after both calls at the u64 boundary. A release build aborts on panic, so the catch-and-inspect test runs with unwinding.

Only parts.lsrk, store.lsrk and visitor.lsrk changed. The 120 current sweep edits produced 114 immediate refusals. Follow-up vectors refused four more, including a quote-state change, a skipped syntax check, an altered checksum guard and a disabled ordinal read. The redundant end check and redundant first-row sort are explained in mutation-survivors.tsv. The input record describes the final replay after adding those tests.

### Evidence and reproducibility

The full run refused 46 fixed edits. In rung2 the entries of refused_sha256 and failed_tests have the same order as refused. Each digest covers the exact mutant.lsrk submitted to laser test, including its selected tests. Compilation failures and incomplete entries do not qualify.

The generated command comment names the absolute source file. A second macOS build in a different directory changed only that comment. The raw watched hash is instrumented_raw_sha256. The instrumented_sha256 and differential.bindings_sha256 fields normalize the source path to $SOURCE. This does not establish cross-platform byte equality. The independent Linux run covered the earlier native checks and skipped Wasm and the fixed edit list. This macOS arm64 replay ran both.

## X-1 — returning Rust's answer after calling K

The old call counter accepted a discarded return. Each of the 19 operation probes now runs once normally and once with a single changed result in a test copy of the generated bindings. The watch is local to the thread and starts after setup. It changes a value, output or state only after ABI success. The public result or effect must change. Each probe also runs against plain Rust and must report a missing K call.

For the discard control, oracle/run.py inserts a real call to doc_saf in the original Rust validate_android_saf_uri body and discards its answer. The check requires calls::saf to report `ignored K result doc_saf`. A missed call, compile failure or unrelated panic fails the control. The evidence records the seeded source digest and the probe results. The ordinary crate and registry tests run without the watch. These probes establish dependence for the tested operations and inputs.

## E-1 — native link on the audit host

The auditor's linker rejected an SDK target in a macOS 27 text stub. Both native arms linked and passed here on macOS arm64 with Homebrew LLD 22.1.8. The driver still requires both native arms. We could not verify the auditor's toolchain here.

## Ownership and replay on compiler 3214567e (Update 7)

The row stays partial. The FileProtectionClass derive has been replaced with a Rust visitor using K tag and label selection. All remaining Serde derives were removed. Rust retains the typed projections, Serde transfers, wide tokenization and formatting, arbitrary Read implementations, filesystem calls and OS messages. The public policy comparison includes full diagnostics. The separate K policy parser now borrows a stack from its caller. The new test_doc_deep_policy first failed at 200 nested arrays and now checks the exact 201-byte stack and its short neighbor. The store transcript still covers both identity errors, compact manifests and the long name after 43 empty names. Other malformed document diagnostics remain unverified.

All vendored base files match snapshot 007. The per-file sweep records in mutation-sweep.tsv account for 390 seeded edits, 359 refused immediately, 19 refused by additional tests and 12 equivalent edits. See mutation-survivors.tsv for the reasons. Unchanged files retain their previous compiler pins.

## Earlier findings and results at the time

### D1 — deep ignored values

The initial replay failed at depths 127, 128 and 200. The manifest syntax pass now borrows the input-sized text workspace for its iterative stack before decoding any entry. The diagnostic pass borrows its output space. No fixed recursion limit applies to the manifest open path. The Rust oracle generates a valid 48-entry manifest and injects an extra field with 126, 127, 128 or 200 nested arrays. Each case compares the open result and entry count. The separate policy helper now accepts caller-supplied scanner storage.

### D2 — diagnostics and ownership

The four new error vectors also failed before the repair. The scanner rejects a second digit after a leading zero and locates an unpaired high surrogate at its missing escape. A complete JSON prefix followed by invalid UTF-8 reports trailing characters at the next byte. Numeric type errors render a parsed decimal through the shared K number routines. The comparisons check the complete Rust messages for version 01 and 1e0, trailing input at column 25600 and a surrogate at column 80. Additional K tests exercise malformed escapes, negative numbers and long unknown names.

The source row is partial. The former public derives have since been replaced with K-directed visitors. K parses and emits the persisted manifest, sequences writes, and controls checksums and state. Rust performs filesystem and reader operations. The diagnostic comparisons cover a sample. Precedence with several errors and wording for other malformed values may still differ.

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

The source remains partial for the borrowed reference cache, wide Serde path and unverified diagnostics outside the compared grammar. Rust performs filesystem and reader calls. K decides the operation sequence, entry layout, lookup, serialization and checksum. The generated comparison uses Rust's public file open on every input and gives the same bytes to the adapter's in-memory open path. The public probe separately covers actual I/O on both sides.
