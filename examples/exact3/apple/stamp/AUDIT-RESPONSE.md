# Apple stamp audit response

## Follow-up at integration 31a620780c

The reviewer retained all three integrated rows and found one gap in the evidence. I temporarily marked manifest impact partial in ab687d2dc3. The subsequent negative control distinguishes numeric decoding from encoding.

### Finding A. Two callers shared one witness

The earlier gate counted a call to ast_impact_index from serialize as evidence for visit_u64. JSON names alone could leave the numeric visitor untested. The new [numeric serde input](oracle/indices.rs) supplies the variant index directly through EnumAccess. The reference and mixed runs compare six legal indices, 6, 7, u32::MAX, 2^32 and u64::MAX, including the complete refusal text. The generator adds one million such comparisons. The existing K index tests and committed vectors did not change.

The [observer](oracle/bypass.py) emits separate Rust bindings to the same foreign K symbol for callers with overlapping argument ranges. It distinguishes other requests by ABI fields. It records completion after the foreign call. A source inventory checks every direct binding reference in the generated adapter against the expected callers. Each route has its own required witness and a separate run withholding that route. This also separates resource and directory sorting, optional and core digests, the two catalogue selection calls, each font source, request and completion phases, and refusal sizing and writing.

The [controls](oracle/controls.py) exist only in a scratch build linked to the original Rust library. Each process selects one replacement. A control must return the original vectors, trace and numeric replies and lose its specified K route. For D, the replacement returns VALUES[i] below six and the derive's invalid-value error otherwise. I verified that encoding was still present and that only ast_impact_index/decode was missing. The gate rejected this answer. Fault E uses the same vocabulary to answer visit_bytes in Rust. The tests also retain the earlier sort, gesture and top-level lookup controls.

### Other observations

* B. I copied modules/schema/rows.lsrk including ms_narrow_ordinal and refreshed the vector math provenance file. All 11 base sources matched 007, including the six listed in the stale-copy report. Snapshot selection now depends on the published content check. A label alone cannot reject identical bytes.
* C. The invalid serialized manifest panic remains an internal assertion on wire transport. The input is a serialized serde_json::Value. The reviewer reached no such panic in 1,000,023 inputs. The depth fallback remains covered.
* D. The reviewer's 200,000-category test reported identical XML and slower K rendering. The heap sort is unchanged. The review's N4 and N9 are documented in [mutation-survivors.tsv](mutation-survivors.tsv). Neither affects emitted bytes. The existing long-key vectors remain part of the replay.

The two Rust adapter buffers that doubled past the final u32 capacity now saturate at that capacity. The generated check exercises growth at and around 2^31 without giant allocations. The K directory total still follows the fixed optimized reference. These tests make no claim for a Rust build with overflow checking enabled.

### Follow-up verification

Archive 86fe0ab273 ran on Linux with compiler 3214567e, rustc 1.100.1 and reference fa6a2bcc0b30. The standalone build with both Rust source variables unset, the full check and the benchmark passed. All 152 archived file hashes stayed unchanged. The independent recheck remains pending. I did not run the new code on macOS.

The [evidence](evidence.json) records all 19 stock-answer controls rejected, 93 distinct runtime routes withheld and refused, and four separate generation calls withheld and refused. The 86 direct call sites use 78 bindings. The mixed and reference results matched on 11 unsigned indices, 1,219 K vector expressions, 164 trace records and 5,688 generated source bytes. The 30,112,064 generated comparisons passed, including one million numeric serde indices. All 188 tests passed on native O3, ASan/UBSan, Pilot and Wasm. Lean approved 1,967 sites per target with 1,316 runtime checks remaining. All 16 seeded K faults failed. The unchanged stamp tests passed 21 of 21. Apple Tool text_styles passed 13 and ignored seven.

The implementation files, K tests and vector groups were unchanged. The [mutation input manifest](oracle/mutation-inputs.json) distinguishes earlier source snapshots and compiler pins from the current dependency set. No new sweep was counted. The repository wrapper reached its time limit. Each of its four components passed separately.

## Round 2

The review at 549c1a092f confirmed gesture and manifest impact and refuted the filesystem row on the optimized sum. The lane revision under review was 9c23d1647b. The changes below address that review. A subsequent review retained the filesystem row. Eight other implementation files remain partial in [coverage.csv](coverage.csv).

### 1. Integration snapshot

The marker named 006 after integration published 007. Commit 22891c0412 sets the marker to 007 and refreshes peer imports at 03cc742837. All 11 base files already matched 007, including the six flagged files. Refreshing the vector SVG sources initially left 27 missing-declaration diagnostics in the join. Importing the four new upstream files resolved them. I compared all 73 peer files to their sources. The check verifies the snapshot, the base files and the seven shared math files before building.

### 2. Invalid-byte filenames

The portable [directory case](oracle/cases.rs) creates both a backslash name and a nested path that normalize to the same relative name. The trace checks stable order, with lengths six then five, plus a case where raw traversal order differs from final relative-path order. The separate raw case still creates names FE and FF, copies them and checks the two lossy names and their sizes in both trees. Only EILSEQ creating the first name skips this additional case. The test also exercises that decision with a synthetic EILSEQ. Any other creation error fails the run. Reference and adapter must report the same outcome. Linux accepted the raw names. I could not test on macOS.

### 3. Correct Rust answer replacing final path order

The K entry ast_sort_paths gives the final sort its own observable call. The raw listing uses ast_sort. Both use the same stable K merge sort. The [negative control](oracle/bypass.py) substitutes the original Rust sort only in dir_bytes, then requires identical vectors and trace, loss of exactly ast_sort_paths and rejection by the normal route check. K also selects copy entry type versus size metadata and maps refusal codes to the static vocabulary. The host executes OS calls, lends storage and handles, and supplies path and OS display strings.

### 4. First binding

The two new gesture vectors have empty nodes and events and a single Prop binding. ID 77 requires a bridge and ID 333 does not. The default gate seeds the exact M6 loop change. The Wasm test laser_test_ast_gesture_0 refused it. A generated comparison covers all u16 IDs for matching and nonmatching kinds at positions zero and one. Rust still decodes plan instructions and supplies dependency metadata. The coverage notes also specify which visitor text and error assembly remain with serde in the manifest adapter.

### 5. Optimized sum overflow

Before changing ast_sizes I added logical lengths for 16,383, 16,384 and 16,385 files of 2^50 bytes and u64::MAX paired with zero, one and two. The filesystem replay failed one of ten tests. I isolated the 16,385 case and observed failure on all three arms. Pilot reported integer overflow at 18,446,744,073,709,551,616. K now adds modulo 2^64 using +%. The sparse totals are 18,445,618,173,802,708,992, zero and 1,125,899,906,842,624 respectively. The checked-add mutation fails laser_test_ast_fs_confined_36.

The [optimized comparison](oracle/reader_harness.py) takes both dir_bytes functions verbatim and supplies synthetic directory listings with those logical sizes. It checks the complete sorted answers including totals. This avoids depending on filesystem sparse-file limits. The generated run also compares individual sums and both sort entries. The chosen behavior follows optimized Rust. A Rust build with overflow checks enabled can panic instead.

### Verification

The first archive at 567a39b02d reached both Cargo suites and then stopped with Rust E0308 in oracle/generate.rs. The new gesture binding array shadowed the SVG rows buffer. Commit 57f4d7a3ae gave it a distinct name. I ran the standalone build, default check and benchmark from a new archive of 329a60b3bb on Linux with compiler 3214567e. All 148 crate file hashes stayed unchanged through the build and check.

The [evidence](evidence.json) records 1,219 vectors and 164 trace records equal to optimized Rust. The raw names passed. All 188 tests passed under native O3, ASan/UBSan, Pilot and Wasm. The driver checks version 2 of the JSON test report, including entry completion and every expected test name. Lean approved 1,966 sites and left 1,316 runtime checks on each target. All 21 stamp tests passed. Apple Tool text_styles passed 13 and ignored seven. The run compared 29,112,064 generated results, 24 depth cases, 16 panic messages and five privacy XML cases.

All 16 seeded faults, 82 runtime withholds and four build withholds were refused. The three Rust substitutions each lost only the required route for that decision. The [mutation log](oracle/mutations.tsv) records the compiler for each row. Both changed modules refused 40 of 40 samples on 3214567e. The other eleven retain the prior sweep on 91ed8193. The [equivalence explanations](mutation-survivors.tsv) still apply. See [research.md](research.md) for the partial files and the separate earlier failures of the full Apple Tool library.

## Round 1

The review used f871cbfb9 and compiler 2f0700f0. An archived run at 38b9b347a passed under 91ed8193. Compiler update 6 triggered a second run from a fresh archive at 9a860a4673. Both archives contain the same K, checker scripts and adapters. The current [evidence](evidence.json) records the compiler, host, Rust version, Exact3 pin and check results. This is a mixed port. The [coverage table](coverage.csv) assigns each Rust file one row and describes the work still in Rust.

### 1. Clipboard depth

At c36a8d026 I added probes before changing K. A root object with an unrelated array chain followed by the clipboard grant passed at depths 125 and 126 and failed at 127, 128 and 129. These counts refer to the nested arrays inside the outer container.

In ec51699b2 the adapter walks the existing Value with an explicit work list. Rust still transports the data and encodes scalar tokens. The K clipboard entry retains the shared core-link arity, grant and error checks. On the shared reader's depth refusal K scans the serialized Value iteratively, skipping escaped strings and checking direct strings of the root grants array. This path assumes an already decoded Value. It does not change the JSON parser for app.json.

The five original probes now pass. Additional K cases reject nested grants, the wrong field and a deep missing grant. In [audit.rs](oracle/audit.rs) the actual copyText plan is compared with the original crate on both granted and denied inputs through depth 512.

### 2. Link classification

The same first run passed depths 125 and 126 and returned the wrong reason for the three deeper arrays. The classifier now checks only direct string elements using the iterative K scan and accepts sqlite after a deep unrelated prefix. The regression probes include escaped quotes and a nested sqlite that must be ignored. All five depth probes now pass. The differential compares the original Rust classifier's full reasons, the adapted reasons and the K tag. Together with clipboard it runs 24 positive and negative cases.

### 3. Rust-answer bypasses

The old gate could shrink its required set by removing a call. It could also mistake an app lookup for proof of a top-level lookup. Commit 66b8fdb65 uses [an independent inventory](oracle/runtime.txt) checked against generated bindings. It observes completed foreign calls and separates top-level, app, platform and iOS lookups by the scope passed to the ABI. It also splits read and write, size and copy, stage and publish, start and done, and candidate counting and selection. Each route must fail a separate run when withheld on a witnessed input. Constant generation has three independent requirements.

The check compiles each Rust-answer fault from the review separately in a scratch copy. It requires unchanged vectors and trace, checks that every other route still ran, and applies the same inventory check to reject the missing route. The gesture replacement removes ast_bridge. The shared-symbol replacement removes ast_impact/root while app_key and both host lookups still run. See generated.rust_fallbacks in the evidence. The original wrong-answer control already failed in the audit. Ordinary differential checks remain in force.

### 4. webBrowser

Commit 6ea6439e2 already covered both booleans after the audited revision. The default check now additionally seeds M9 verbatim in the implementation. The test test_ast_classify_refusals requires tag 0 for false and tag 3 for true. The [mutation log](oracle/mutations.tsv) and [equivalence notes](mutation-survivors.tsv) cover all 13 implementation files. Of 520 changes, 497 were refused immediately and 16 more were refused after new probes. The seven equivalent changes are documented individually. None timed out.

### 5. Privacy scaling and long schema keys

The repeated minimum scans are gone. K heap-sorts a single index of category and reason offsets, then emits each distinct string once. Grant generation uses the same index. Index storage grows linearly in fields and sorting takes O(n log n) comparisons. The check compares all XML bytes on reverse-ordered categories from 200 through 3,200 and records both timings for each size in generated.privacy. The times include transport and are observations on a shared host.

Before the fix the schema probes passed at 120, 127 and 128 bytes and failed at 129 and 130. The frozen vocabulary fits in the decoding scratch. After syntax validation a name too long to match any entry follows the unknown-name path. It gives code 3 in a properties map and is ignored in unrelated metadata. The generator still uses input-sized loans. The five long-key probes now pass. The build row remains partial because syntax errors still lack serde's full location diagnostics.

### 6. Vendor hygiene

Commit 29e54a678 already moved the six listed stale copies to snapshot 006. Refreshing again copied zero files. Commit e9888fbed had added the base check since the reviewed revision. Every checkout run compares all 11 files with the latest snapshot and checks its identifier. The isolated mutation copy uses the already checked dependencies. The driver also checks all seven vendored libm files byte for byte. Commit ec51699b2 refreshed core-link/native.lsrk unchanged from the integration tree, including strict hex parsing and the cursor-progress guard.

### Reproduction

Run `./check.sh` with the environment described in [README.md](README.md). Evidence goes under the Cargo target directory. Run `./check.sh build` with RUST_TREE and EXACT3_BASE unset to check the standalone source join. The committed generated K tables are sufficient. The audited checkout and the reference workspace require no edits.

### Round 1 timings and recorded results

The single check showed a timing spike at 1,600 categories. I also ran the same compiled `ast_work/generated 1` seven times. Each run uses the same five fixed privacy cases regardless of the generated grammar count. All XML comparisons passed. The [seven repeat samples](oracle/privacy-times.json) exclude the original check. Timings include the adapter.

| Categories | Check Rust ms | Check K ms | Median Rust ms | Median K ms | Matching XML bytes |
|---:|---:|---:|---:|---:|---:|
| 200 | 0.107 | 0.245 | 0.138 | 0.284 | 42,991 |
| 400 | 0.214 | 0.512 | 0.292 | 0.663 | 85,591 |
| 800 | 0.434 | 1.147 | 0.563 | 1.359 | 170,791 |
| 1,600 | 0.855 | 9.280 | 1.341 | 3.513 | 341,191 |
| 3,200 | 5.210 | 13.574 | 2.479 | 6.430 | 681,991 |

The archived check passed 186 tests on each of the four execution paths. All 14 isolated K changes, both Rust substitutions, 80 runtime withholds and 3 build withholds were refused. The original and mixed harnesses agreed on 1,211 vectors and 164 trace records. The generated run compared 26,112,064 results, plus the targeted cases above and 16 panic messages.
