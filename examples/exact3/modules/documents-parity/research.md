# Documents port study

[observed] K checks SAF URI shapes, validates portal IDs and writes canonical UTF-8 records. The hash uses the grants K SHA-256 implementation copied unchanged. Snapshot 001 provides text. strings.lsrk adapts the unpublished base JSON string helper. The local field scanner, decimal writer, sorted index, multipart cursor and staged write protocol are local K. The joined file makes private functions available for standalone verification. Update 1's record-only import does not expose them.

[observed] The first 27 tests include byte comparisons to manifests produced by Rust, reopen and corrupted hash, a refused keep, a failed mkdir with retained entry, random inode values, escaping, class names, and stream framing. The 70 MiB trace compresses identical 16 KiB body completions into a loop. Body bytes pass directly from the host reader to the loan. The unmodified crate tests run the actual synthetic reader. See evidence.json. An initial Wasm build reported “wasm32 Lean certify gate failed (590/826 sites Lean-certified)” for test_doc_large. Extracting the body replay loop retained the same 4,480 completions and passed.

[observed] The initial median per 200,000 SAF validations was 2.22 ms Rust and 45.66 ms K. Whole-process median peak RSS was 1,998,848 bytes for each. K validates UTF-8 at entry and uses a scalar scan. No integrated throughput or allocation parity follows.

[inferred] The map favors simple checked spans over insertion throughput. It keeps superseded bytes until drop. Appending and saving use separate loans. Only the host performs file operations, stream reads and physical buffer growth. The class and record projections use Serde at the Rust interface. K owns the wire bytes, tags and parsing.

[observed] The final 65 comparisons include a positional manifest and 37 malformed inputs. K now checks unknown fields for syntax, handles both sequence and object representations, decodes file policy, and reports field paths by name with line and column numbers. Two new cases initially failed on all three arms (“passed 63, failed 2”). For an unexpected map, Rust reports the position before consuming its opening brace. Both cases passed after that correction. The complete suite rejected 18 edits. The final seven pairs in oracle/baseline.json give medians of 3.347 ms Rust and 60.516 ms K, with median peak RSS 2,015,232 bytes each.

[inferred] Multiple simultaneous faults, very long variant names, noncanonical numeric tokens and malformed Unicode escapes may differ from Serde's diagnostic wording or precedence. The K syntax pass precedes type checks. Structural failures outside the explicit messages can use a generic diagnostic. The sample does not establish exhaustive parser equivalence. Storage is bounded by u32 slice lengths, while body data streams through repeated loans.

## Clean checkout audit

[observed] The refreshed Rust oracle exposed a diagnostic error. An empty positional LinuxXdgPortal variant expected “1 element” and K produced “1 elements”. The width now controls the noun. There are 40 malformed manifest comparisons among 74 Rust vectors. Eleven supplemental tests cover short buffers, token bounds, framing, operation failures, number exhaustion, parser internals and vendor dependencies. Invalid identity wins before exhaustion. A K refusal restores the checked Rust panic for a valid identity at the limit.

[observed] On compiler 378c10b8 all 85 tests passed on both native arms, Pilot and Wasm. The first kmutate sample tried 280 edits in seven implementation files and 20 in vendor copies. Eighty-five survived. The new tests expose the behavior of short reads and failed writes, u32 and u64 edges, UTF-8 widths, nested syntax, positional fields and the SHA-256 padding threshold. See mutation-survivors.tsv for equivalent edits. The separate 18 seeded mutations remain required. Standalone tests of the scanner do not establish diagnostic parity on all malformed documents.

[observed] The new seven release pairs for 200,000 SAF validations measured medians of 3.281 ms Rust and 103.798 ms K with median whole-process peak RSS of 1,982,464 bytes for each. These replace the earlier samples. K repeats UTF-8 validation in the byte-slice API and the run was on a shared machine. The comparison provides no integrated performance guarantee.

## Independent audit response

[observed] The new oracle failed seven of 94 cases before repair. Three were valid 48-entry manifests with ignored fields nested past the fixed stack. The other four covered a leading zero, exponent notation, trailing invalid bytes and a lone high surrogate. The manifest scanner now reuses its caller's text workspace for the stack. Error formatting uses base snapshot 005 number and fields with the snapshot 001 text helpers. The scratch join removes the fields import after joining those declarations. The copies in vendor remain unchanged.

[observed] The clean archive passed 82 Rust vectors and 14 supplemental K tests on the three arms and Wasm, including 44 malformed input comparisons. Both native unit tests, ten registry tests and two supplemental tests passed. The check rejected 26 edits. The mutation sweep seeded 280 edits across local K files and 30 in dependencies. Fields declares records and had zero candidate edits. The added tests distinguish a 129-byte unknown key, a malformed field with no value, short and exact buffers, a second leading digit, malformed escape suffixes, decimal ties and subnormal rounding. Equivalent edits are listed in mutation-survivors.tsv.

[observed] Rust still supplies four public generic Serde implementations, so the source row is partial. The committed seven-pair baseline for 200,000 SAF validations measured medians of 3.148 ms in Rust and 71.213 ms in K, with median process RSS of 1,966,080 bytes for each. These measurements include the binding and UTF-8 checks.

## Rounds 2 and 3

[observed] The first public probe reproduced the accepted extra identity key, refusal of compact positional manifests at 10 rows and a 4294967295 slice end after 43 empty names. Counting raw input bytes is insufficient to predict canonical encoded size. K reports a short output loan and the caller retries with larger unpublished storage. The repaired 44-row case saved 8353 bytes with the same SHA-256 as Rust. Unsorted input is hashed before heapsort. For equal numbers the span offset preserves input order, so the final row wins.

[observed] Generated case 17 exposed the error cursor following U+DBFF and a backslash followed by n. The grammar comparison now exercises this case along with control bytes, invalid UTF-8, ignored nested values, all four identity variants and typed checksum failures. The full check compares one million public Rust file opens with the in-memory K-backed parser. It also compares policy codes, SAF results, stream bytes and headers. This leaves untested combinations of syntax and schema errors, especially which error Serde raises first.

[observed] Of 310 seeded edits, 37 initially survived. The added tests distinguish stale index slots, last-wins duplicates, one-byte-short loans, truncated syntax, invalid field types and boundary Unicode scalars. The remaining edits have local equivalence explanations.

[observed] On compiler 91ed8193 the clean archive passed 88 reference and 21 supplemental cases on each native arm, Pilot and Wasm. Lean approved 953 sites and retained checks at 483 per target. The full run refused 31 fixed edits, matched 4,000,000 generated comparisons and rejected all 10 Rust bypasses. The adapter passed 2 crate, 10 registry and 2 supplemental tests.

[observed] Seven release pairs for 200,000 SAF checks gave median Rust and K times of 6.905 and 100.326 ms. Median peak RSS was 1,966,080 and 1,966,080 bytes respectively. These measurements replace the earlier baseline on a shared macOS arm64 host.

## Round 4 on compiler 3214567e (Update 7)

[observed] The new test_doc_deep_policy failed on the old policy scanner at 200 nested arrays. Taking scratch as an editable slice lets the caller cover the full input. A 201-byte stack succeeds and 200 bytes return DOC_BAD. The generated comparison also checks the public policy round trip or error. K supplies the protection labels and tag selection. Generic access, three Serde derives, OS messages, files, reader callbacks and Rust reference views still need the host. Other diagnostics outside the sampled grammar remain unverified.

[observed] The clean archive of 240ff7d3c7 passed 88 reference and 24 supplemental cases on each native arm, Pilot and Wasm. Lean approved 956 sites with 481 residual checks per target. The full run rejected 32 fixed edits and matched 4,000,000 generated inputs. The adapter passed 2 original, 10 registry and 2 supplemental tests. All 11 probes detected a missing K call on Rust and observed a changed answer or effect on the instrumented adapter. The ignored-result control failed as required in calls::saf.

[observed] The per-file sweep totals were 310 seeded, 274 refused immediately, 23 after added tests and 13 equivalent. Each file retains the compiler recorded in mutation-sweep.tsv. Base snapshot 007 matched. The driver in 4a4282029b adds a completion and path check on the single joined file in every laser test call. The K-only run and the fixed fault loop were checked again with this validation.

[observed] Seven alternating release pairs for 200,000 SAF validations gave median Rust and K times of 4.474 and 117.345 ms. Median peak RSS was 1,982,464 and 1,982,464 bytes respectively. The host was shared.

## Update 7 ownership follow-up

[observed] All three remaining Serde derives were removed. The public policy, identity and entry traits now use K requests for ordered fields, duplicate checks and required keys. The typed calls into Serde stay in Rust. The new identity generator found an extra s in the one-field LinuxXdgPortal error. The committed oracle extracts the expectation from Rust and the new replay failed before the singular was fixed. The generator compares seven operations, one million inputs each, including errors. No public operation has a floating-point parameter.

[observed] K now chooses the multipart frame and the reference slot to change after insertion. The adapter still stores immutable projections for get. A public K record cannot carry even a borrowed name slice. A numeric offset suffices for K lookup but cannot be returned as a Rust reference to an entry with owned String fields. A supplemental test warms two slots, inserts out of order and replaces an occupied number.

[observed] Archive 4e9c7cceda passed 89 reference and 29 supplemental cases per arm on 3214567e. Lean approved 989 sites and retained 486 checks per target. All 37 fixed edits and all 40 sampled edits in visitor.lsrk were refused. The adapter passed two original, ten registry and three supplemental tests. All 19 watched operations detected missing calls and changed K answers. The separate discarded SAF result was refused. The seven-pair medians for 200,000 SAF checks were Rust 3.366 ms and K 86.168 ms, with peak RSS 1,982,464 and 1,982,464 bytes.

## Round 4 replay

[observed] Export d27d322823 on 3214567e passed 89 Rust-derived and 36 supplemental K tests on each native arm and Wasm. Lean approved 1,007 sites and retained 493 checks per target. All 46 fixed edits produced named test failures. The release differential compared 7,000,000 generated cases and observed 18,202 changed public answers on sampled repeats. Its partial Rust fallback failed with `missing K call doc_saf in saf`. The ordinary overlay passed 2 crate, 10 registry and 5 supplemental tests. All 19 fixed probes detected bypasses and changed answers. The separate discard control failed as required.

[observed] The generated bindings differed only in the command comment across two scratch directories on this Mac. Replacing the source path made the watched digests equal. The Linux reviewer ran the preceding revision’s native stages. This comparison did not test the revised probes on Linux.

[observed] Changing the document schema to include manifest kind 5 first failed test_doc_serde_expected, which still treated kind 5 as invalid. The first invalid kind below the valid range is now 4. A deliberately reversed boundary decision in the generated probe sent an invalid boundary to header construction and tripped its precondition. The probe now observes the constructor directly. In the segmented comparison case 4, the reader counted a peeked byte and reported column 125 instead of Rust’s 124. The diagnostic pass now uses the original slice. The ordinary, split and paged comparisons agree on the million generated manifests.

[observed] manifest_beyond_u32 reads a logical four GiB prefix through the production K window loop. It tests the width of the input cursor, not a four GiB retained entry or resident set. The wide path can reread and retain the original input for serde_json. Its ordered index is a single u32-length loan with two words per source entry and a three-word header. Very large individual keep arguments and the packed store’s save loan still have u32 limits. The typed projections, Serde tokenization on the wide path, wide save formatting and host operations keep this row partial.

[observed] The release profile aborts on overflow, preventing unwind inspection in the first trial. With the dev profile the same original Rust and K adapter trace agreed at u64::MAX in both configurations recorded in evidence.json. The test compares the public state after the panic and after a successful wrap.

[observed] For 200,000 SAF checks, the seven-pair release medians were Rust 3.065 ms and K 61.031 ms. Median peak RSS was 1,982,464 and 1,982,464 bytes respectively on the shared host.

[observed] In an additional scratch trial the selective fallback called K first with the generated arguments, discarded that result and returned the original Rust answer. The comparison failed with `ignored K result doc_saf in saf at 257`. This trial is separate from the automatic selective bypass and fixed discard controls.

[observed] The first full check failed at generated entry 10,794. The comparison watch mapped an ignored extension key to its existing sentinel. It now changes that case to a required numeric field and changes known fields to the unknown sentinel. The input and ordinary comparison are unchanged.

[observed] A separate release trial against the Rust crate opened a 23,400,217-byte file with one escaped UTF-8 display name, compared get, inserted a second entry, compared the complete saved bytes and reopened with two entries. A file with 17 MiB of leading spaces matched Rust on success and after trailing characters were appended at column 17,825,911. These disk examples supplement the committed window and typed-row tests.
