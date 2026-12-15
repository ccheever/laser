# Independent audit response

## D1 — deep ignored values

The initial replay failed at depths 127, 128 and 200. The manifest syntax pass now borrows the input-sized text workspace for its iterative stack before decoding any entry. The diagnostic pass borrows its output space. No fixed recursion limit applies to the manifest open path. The Rust oracle generates a valid 48-entry manifest and injects an extra field with 126, 127, 128 or 200 nested arrays. Each case compares the open result and entry count. The separate policy helper still uses a fixed scanner workspace.

## D2 — diagnostics and ownership

The four new error vectors also failed before the repair. The scanner rejects a second digit after a leading zero and locates an unpaired high surrogate at its missing escape. A complete JSON prefix followed by invalid UTF-8 reports trailing characters at the next byte. Numeric type errors render a parsed decimal through the shared K number routines. The comparisons check the complete Rust messages for version 01 and 1e0, trailing input at column 25600 and a surrogate at column 80. Additional K tests exercise malformed escapes, negative numbers and long unknown names.

The source row is partial. Rust retains the public Serde derives for FileProtectionClass, FileStoragePolicy, KeptDocumentIdentity and KeptDocumentEntry. K parses and emits the persisted manifest, sequences writes, and controls checksums and state. Rust performs filesystem and reader operations. The diagnostic comparisons cover a sample. Precedence with several errors and wording for other malformed values may still differ.

## D3 — buffer and parser mutations

`test_doc_exact_capacity` tests both exact-fit writes and their one-byte-short neighbors. It calls the field reader directly on an empty value so that the end-equals-start case reaches the helper. The full check seeds all three changes. The entries EOF guard, the zero-width Boolean span and the policy length change are equivalent under the preceding validation or loan bounds. See `mutation-survivors.tsv` for each reason.

## D4 — runtime lookup

The public get method calls `doc_get` directly and uses its returned span to decode the row. It returns None on the zero sentinel. The debug integration suite also checks the span against `doc_at`. The unchanged Rust store tests exercise this path through the linked K library.
