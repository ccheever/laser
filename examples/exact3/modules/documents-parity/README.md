# Documents parity

| Rust item | K interface | Owner |
|---|---|---|
| FileProtectionClass, FileStoragePolicy | doc_policy, doc_parse_policy, doc_protection_tag, doc_protection_name, doc_variant, doc_fields | K class names and backup bit |
| KeptDocumentIdentity, KeptDocumentEntry | doc_entry, doc_decode, doc_key, doc_fields, doc_arity, doc_serde_expect | K encodes tagged identities and entry fields. Caller lends UTF-8 and numeric fields. |
| DocumentsError, validate_android_saf_uri | doc_saf, doc_diagnostic and operation statuses | K selects errors and tree flag. Host supplies OS messages. |
| atomic_write_synced | doc_write, doc_stage | K orders stage, sync, close, rename and parent sync. Host holds handles and issues requested filesystem calls. |
| CrossPlatformKeptStore, open | doc_open, doc_manifest_part, doc_hash_begin, doc_hash_part, doc_hash_end, doc_pages | K parses and checks the manifest and initializes the ordered entry store. Host owns path and file I/O. |
| keep, get, len, is_empty | doc_keep, doc_keep_mode, doc_get, doc_count, doc_save, doc_view_change | K controls identity validation, numbering, insertion, lookup, serialization, checksum and publication. Caller retains storage and Rust reference views. |
| MultipartPart, StreamingMultipartReader, new, content_type_header, Read::read | doc_boundary, doc_header, doc_read, doc_part, doc_frame | K owns the frame cursor, part selection and transitions. Caller holds stream handles and loans read buffers. |

The adapter projects public Rust types, holds filesystem and reader resources, caches immutable borrowed get results and supplies expandable loans. Generic Serde traits remain Rust projections. K handles compact manifest JSON. Wide inputs can also use Serde tokenization and wide saves use its formatter. K computes diagnostic positions and field errors. Exact error text outside the sampled malformed inputs remains unverified.

The store's private index starts with next number, count and append cursor. Initialize with doc_open. Only publish these bytes and the accompanying blob together on success. On short storage, grow both and retry. Save failure retains a successfully inserted row. A trap discards the unpublished job. Release both loans at drop. Stream state is three initially zero words. The caller supplies each header frame, keeps body handles until EOF, and answers a body request with the actual byte count. A failed read leaves the request pending. Dropping a reader discards its remaining handles.

Identity refusal takes priority over number exhaustion. K status 5 requests the host overflow check before insertion. Unchecked builds resume K with wrapping enabled. The streaming caller can supply one byte at a time. A zero-length read does not advance the cursor.

For compact manifest open, lend at least one byte of text scratch per input byte. The scanner first uses this loan as a stack, then releases it for entry decoding. For doc_parse_policy lend an editable stack of one byte per input byte. The FileProtectionClass visitor and policy codec share K name and tag selection. K now issues the requests for field order, variant selection, duplicate and missing fields, and error expectations. The host presents static Serde tokens, calls the supplied serializer or deserializer, and projects the values into Rust types. There are no Serde derives in the adapter. The adapter grows the open and save loans on demand. After hashing the input, K uses heapsort for unordered rows and retains the last entry for each number. Only the scratch join removes the import of the already joined fields file.

The projection cache keeps the source row partial. The Rust get signature returns a stable reference to an entry with owned Strings. After a successful keep, doc_view_change requests one slot insertion or replacement. Other projections survive. K owns the index and blob. The Rust cache never chooses a document number or looks up a key.

## Audit checks

Keep the repository's examples/exact3/base/snapshot directory available. Every mode reports matching snapshots for each vendored base file and requires the newest one. This revision uses 007.

The full run compares SAF validation, multipart construction and reads, policy JSON, protection classes, identities, entries and manifest open against the original Rust crate. The generator in oracle/differential.rs takes seed 7315309 and runs one million cases per listed operation. On a mismatch the assertion reports the case and input. Manifest errors include the message and position. The policy helper compares a tag or refusal. The same inputs check the public policy trait, including errors, and include deep ignored values.

The unmodified crate tests and registry tests run with the K adapter. A separate test build runs each operation twice, changing one successful K return on the second run. The 19 probes in oracle/adapter/calls.rs require a change in the public answer or effect and must each fail on plain Rust for a missing call. Another scratch copy of Rust calls doc_saf inside validate_android_saf_uri and throws the answer away. The full check requires calls::saf to fail specifically for ignoring that answer. See rung3.result_dependencies, rust_bypass_refused and discard_refused in evidence.json.

The comparison example repeats eligible cases every 257 iterations. It must observe both the named K call and a changed public answer. An additional scratch build returns the original Rust result on a subset of inputs and must fail at the named watch. See rung3.differential.generated_dependencies and fallback_refused. Fixed mutation digests and failing test names align by index with rung2.refused. The raw watched binding digest includes the build path. The normalized digest substitutes $SOURCE for that path.

## Reproduction

Set LASER to the compiler, LASER_LEAN_CHECK to its checker and LASER_CACHE_DIR and CARGO_TARGET_DIR to writable build directories. Set RUST_TREE to the pinned Exact3 checkout and RUSTUP_TOOLCHAIN to 1.100.1. Set K_PIN or LASER_PIN to the compiler commit. The full run records this value, the SHA-256 of the executable and the output of rustc --version. For a Rust archive without Git metadata, set EXACT3_PIN. Use a native C toolchain, Python 3.9 or newer, Node and the cached locked Cargo dependencies.

From this directory run the following commands.

```sh
./check.sh
env -u RUST_TREE ./check.sh k
./check.sh bench
```

The first command regenerates the Rust vectors and compares their bytes to oracle/vectors.txt. It joins K files in oracle/order, runs the three test builds with oracle/limits.lsrk, verifies native64 and wasm32 with Lean, builds the static library, executes Wasm and runs the Rust integrations. Each laser test invocation checks that its one joined input completed and every test ran. Only a reported test failure can reject a fixed mutation. The K-only command uses committed inputs and skips Cargo, Rust and fault seeding. The bench command warms both arms, checks their outputs and alternates seven pairs of release runs. The workload is successful SAF URI validation.

All outputs, including vectors.txt, evidence.json and baseline.json, go under `$CARGO_TARGET_DIR/module-audit/documents-parity/`. Committed evidence and oracle/baseline.json are snapshots. Rust tests run in a private workspace. Its Cargo.lock is pruned with offline cargo tree and checked against the source lock before offline locked builds. Only the selected package is overlaid. The registry uses all three as dev dependencies. Supplemental adapter tests run separately after the unmodified suites.

The per-file results in mutation-sweep.tsv retain each original compiler pin and source digest. Explanations in mutation-survivors.tsv include historical cases. Run a new sweep only for changed inputs, with at most 40 faults and two jobs. Use the smallest affected K vector replay as the fast stage. The full K vector replay is `python3 -B oracle/mutate.py`.
The three changed implementations support a focused stage. For example, from this directory run

```sh
kmutate parts.lsrk --root . --max 40 --jobs 2 --fast 'python3 -B oracle/mutate.py parts' --run 'python3 -B oracle/mutate.py'
```

Use store or visitor in both positions for the other two files. oracle/sweep-inputs.json records the final joined inputs, vectors, scripts, compiler pin and per-file results. The full mode verifies those hashes on the recorded pin.

For files over 16 MiB the reader lends 64 KiB windows. K folds repeated whitespace outside strings. If compact input exceeds 16 MiB or needs original diagnostic positions, Rust rereads the bytes and supplies Serde tokens. K directs the manifest visitor and hashes the canonical entries in windows. It sorts and deduplicates one-based input ordinals. Rust keeps the typed rows in that order until replacement or drop. The wide index still requires three words plus two per input row in one u32-length loan. Large individual keep arguments and compact saves have single-loan limits.

## Scaffolding

The Rust vector and comparison harnesses use 1022 lines, the benchmark 11, the adapter 798 and its supplemental tests 360. The three Python drivers use 530 lines, the Node runner 11 and the supplemental K tests 537. Generated ABI bindings stay in the build directory.
