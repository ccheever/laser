# Carrier audit response

The initial replay failed seven of 111 cases on optimized native,
ASan/UBSan and Pilot. A linked call to the previous manifest adapter
returned None for the empty name and rejected the 120-patch document
with “invalid Cargo manifest”. The new cases preceded the fixes.
[Coverage](coverage.csv) keeps all four production files partial and
the platform input file untouched.

| Finding | Change | Regression check |
| --- | --- | --- |
| C1, ignored JSON nesting | The newer unchanged style API parser follows parent links on the caller's tape. It skips deeply nested extension fields without a 128-level cutoff. | test_ec_asked and test_ec_answered cover 126, 127, 128 and 256 extra arrays. ignored_deep_fields_through_carrier also exercises 1,024. The generated call and answer comparisons cross the old cutoff. |
| C2, expanded patches | K reports a short output separately. The adapter doubles the checked loan and retries privately. The sorted TOML event reader supplies the key order for section and path emission. | The vector generator compares a SHA-256 over the entire expansion of 120 relative paths against the reference with a 201-byte root. test_ec_patch_retry checks short and exact destinations. The projections generator compares public patch text and errors. |
| C3, empty package | A distinct result carries a present empty string. Zero means the package name is absent. | test_ec_package_empty, cargo_refusal_and_metadata and a million Option comparisons including 125,000 empty strings. |
| A2, inline target | Treat kind 4 as a table for target dependencies. | test_ec_target_inline checks the path and terminator. cargo_refusal_and_metadata checks the projected path. The directed edit drops the equality case. |
| C4, drawing ownership | The ledger names Rust thread startup, channel, atomics and compare-exchange loop, catch_unwind, callbacks and recorder objects. | The original drawing tests and separate adapter tests run with exact_canvas_draw. This evidence covers the K decisions in those paths. |
| C5, linear scans | Build an immutable surface index with last-declaration wins. Use the base u64 map at up to half occupancy and keep dense reverse keys to repair swap-removal indices. Rehash after growth or a capacity's worth of deletions. | retained_handles_and_surface_index inserts and looks up 5,000 keys, removes 2,500, checks each moved handle, then reinserts. test_ec_rehash exercises tombstone cleanup and growth. Hash lookup is expected constant time. Collisions can still produce linear worst cases. |
| C6, skipped room and other entries | room has its own ec_room binding. Every observed native wrapper has an early-return trial in a binary that previously completed it. A failing exit and matching skip marker are both required. | room_tracks_stop_and_credit checks normal and stopped results. cargo_refusal_and_metadata covers ec_stderr on a failed completion. abi_error_through_drawing covers the ABI diagnostic. Evidence identifies completed calls and negative controls. |

## Reproduction

Run the [full check](check.sh) as documented in [README.md](README.md).
It compares base and TOML copies with the newest published snapshot. It tests directed
faults on native and Wasm, where the fault must build and fail an
actual replay test. The separate discovery command is

~~~sh
kmutate FILE.lsrk --root . --run 'python3 oracle/mutate.py --wasm'
~~~

Run it once per top-level implementation file. Each copy assembles its
own [ordered sources](order), [private tests](oracle/replay.lsrk) and
[committed vectors](oracle/vectors.lsrk). See the [sample logs](oracle/km/fixes),
[directed edits](oracle/mutations.txt), [equivalences](mutation-survivors.tsv)
and [evidence](evidence.json). The integration build uses the pinned Rust
tree. The independent K build needs only the checkout and the tools.

## Second pass, 2026-12-15

A later session reviewed the work above, kept it, and continued the
STEER items. It ran under compiler 335a4d45 (Update 6) after merging
origin/port/exact3 twice. The biggest finding of this pass was a new
class of wrong answers in `patches()` that neither audit reported.

| Item | Change | Check |
| --- | --- | --- |
| patches() text (new, wrong answers) | At session start, K wrote keys raw, every string as a basic string, and joined paths by concatenation. It refused any patch entry holding a nested table, an array of tables, an inline array, a number or a datetime as an invalid manifest. Rust accepted all of these. The first writer also rescanned its own output. manifest.lsrk now ports toml_writer 1.2.0's string and key choice. ec_patch_rows walks the sorted TOML event tree through its links, with no depth limit. It writes the whole crates.io table as toml 1.2.3's document serializer does: sections, [[...]] arrays of tables, inline arrays and tables, integers, toml_writer's f64 (one nan, signed zero, ".0" on whole numbers) and toml_datetime's Display. Path::join semantics are kept. 26 test_ec_patch_text_* and 7 test_ec_patch_root_* vectors recorded from Rust `patches()`. The first 32 were checked against older writers. The writer this session started from fails 24 of them on all three arms. The intermediate writer, with strings fixed and shapes still refused, fails 14. The current K passes all 33. The generator compares 1,000,000 patch strings and keys, and 1,000,000 written random patch documents (1,020,402 generated, the rest refused identically). |
| Reply envelopes | ec_unpack refuses a reply that is not an object. Reply has no unit variants, so serde refuses such a reply too. K now answers 0 instead of deferring with 6. | test_ec_reply_kind_0 to 7, recorded from serde. |
| Vendored copies (R13) | carrier/vendor/logic_abi, its seam and grants vendors, kernel_style/words and num/records were refreshed from their live sources. run.py checks every vendored base and TOML file against the published snapshots, as in the style crate. | All base and TOML copies equal snapshot 006, their newest publication. The live TOML reader has moved to a 16-word stride with no snapshot, so the carrier keeps the 006 reader. |
| R11 generated inputs | The call and answer stream now composes envelopes. It covers Called Ok and Err, maps, tuples, reordered and extra fields, nesting depths of 126 to 130, duplicates, unknown variants, trailing and leading bytes, NUL and invalid UTF-8. The tag K returns must match Rust's decision. | 1,000,000 each for listing, call, answer, manifest_name, paths and patches, and 1,000,000 written patch documents. No differences. |
| kmutate sweep (STEER 2) | Ran with seed 2 and up to 60 edits on each of the nine implementation files. manifest, cargo and process were swept again after each rewrite, and manifest also with seed 3 and 120 edits. That is 873 seeded edits in total. Reports are in [oracle/km/second-audit](oracle/km/second-audit). | 49 survivors in the first sweep and 25 more in the later sweeps of the rewritten writer. Each one got a vector or test, or a line in [mutation-survivors.tsv](mutation-survivors.tsv). New tests: test_ec_args_short_meta, test_ec_listing_overflow, test_ec_serve_order, test_ec_unpack_text_loan, test_ec_process_edges, test_ec_path_walk_loans, test_ec_path_full_bytes, test_ec_command_sequence, test_ec_env_bytes, test_ec_hash_loans_raw, test_ec_io_texts and test_ec_toml_float_room. New vectors recorded from Rust: decode errors, stderr tails, artifact filters, generated main sources and reply kinds. |
| Directed edits | 29 edits aimed at the removed scanner were dropped. 48 edits for the new writer and the guards above were added. | mutations.txt has 146 edits. Each must fail native replay and development Wasm. |
| R9 negative control (C6) | The first full rerun under 335a4d45 failed in the control. Only the drawing worker that the cold test builds in its temporary workspace reaches ec_surface, and that test deletes the worker before the control runs. Each executable that completes a K call now leaves a hard link to itself and its arguments. When the original is gone, the control reruns the link with those arguments. | The integrate step reruns that worker with `--drawers` and ec_surface skipped, and the worker fails with the skip message. All 44 observed entries are refused. |
| Compiler 335a4d45 | The whole check was rerun and evidence.json regenerated. | See [evidence](evidence.json). |

Remaining Rust work is named in [coverage.csv](coverage.csv). The worker
thread, channel, CAS loop and unwinding stay in the drawing adapter. The
child process and pipes stay in the process adapter. Staging, the lock
and the Cargo run stay in the build adapter. serde still decodes non-Called
Reply variants. A manifest that K refuses reports "invalid Cargo manifest",
not toml's parse error text.

## Third pass, 2026-12-15

This pass answers the third audit (opus, revision 03cc742837, verdict
VERIFIED WITH GAPS, kept in the lane directory as AUDIT.md). It moved to
compiler 3214567e (Update 7) and merged origin/port/exact3 at 9103dc16
before the final run. Every count below comes from the committed
[evidence](evidence.json) of one full `MUTATION_JOBS=2 ./check.sh` run
under 3214567e, which ended at 23:23.

| Finding | Change | Check |
| --- | --- | --- |
| F1, check fails from a clean clone (R13, reader older than 007) | vendor/toml/reader.lsrk is now a byte copy of snapshot 007. The 16-word event layout (AVL index in words 13 to 15, child count and index root in words 8 and 9 of a container) needed ec_cargo and ec_patch_rows rewritten against it. The reader's separate short-storage status (-4294967297) is now STYLE_BAD-6, and the adapter grows events on it, up to u32::MAX. | R13 prints `toml/reader.lsrk: 007`. All 10 base copies and toml/position.lsrk equal 007. A `git archive` of the branch with LANE_ROOT, LANE and RUST_TREE unset passed `./check.sh build` for both crates, and the 245-file SHA-256 inventory was unchanged (at 4d9e115df8). test_ec_patch_retry covers events at 79 words (STYLE_BAD-6) and at 80. |
| Declared difference: refusal text | ec_cargo_error renders toml's own parse error with base/toml/diagnostic.lsrk, vendored byte-equal to base/toml because no snapshot publishes it yet. For a joined path that is not UTF-8 it writes Cargo's lossy text through ec_lossy, a port of String::from_utf8_lossy. The adapter no longer says "invalid Cargo manifest" where Rust gives toml's text. | 13 Rust-recorded refusal vectors, 14 test_ec_lossy vectors, and test_ec_cargo_error_room for every short-buffer status. The generator adds 1,000,000 edited manifests (1 to 3 random edits each), comparing `patches()` and `manifest_path_deps` texts. 165,260 of them were written by both, and there were no differences. |
| F2, R9 per adapter path | As in the style crate. Every `ffi::` call outside `#[test]` in the installed adapter (52 sites) is zeroed, then flipped, alone. A run that reached the site must then fail. Every adapter function must reach K or be listed in [oracle/rust-paths.tsv](oracle/rust-paths.tsv) (3 listed). | The first full run under this rule **failed**. Six sites changed no run: ec_config@build.rs:505, ec_post@drawing.rs:174, ec_queue@drawing.rs:78 and :145, ec_stream@process.rs:73 and ec_surface@lib.rs:230. [oracle/edges.rs](oracle/edges.rs) adds five public-API tests: an unreadable config path, a carrier that closes its input, a full queue with one `freed`, a send to a dead worker that returns its credit, and the worker roster against serde_json. All five pass against the original Rust crate (two runs in a scratch copy). Final result: 52 sites, 52 refused. 9 were refused by output alone and 1 (base_extent@lib.rs:7, in the vector example) by a 600 s timeout. 45 of 45 entries were refused when skipped. Per-site outcomes are in `adapter_site_probes.by_site`. |
| F3 (style only) | Not applicable to the carrier. | |
| F4, lone f32 literal | vendor/num/text.lsrk writes the two thresholds as `f32_from_bits(0x38d1b717)` and `f32_from_bits(0x5a0e1bca)`, which are bit-identical to 0.0001f32 and 1e16f32. | It is the one vendored copy that differs from its source. [oracle/vendor-sources.tsv](oracle/vendor-sources.tsv) records the hashes of both files and the reason. The check fails if either changes (watched with an edited copy and an edited source). |
| M9, equivalent survivor | Recorded in [mutation-survivors.tsv](mutation-survivors.tsv) with the auditor's reason: bt_calendar writes nanoseconds only with seconds. | |
| Vendored copies by content | Every vendored copy outside base and TOML (30 files) must equal the live source named in vendor-sources.tsv. After the merge, style_api/json.lsrk and num/records.lsrk were refreshed. The new JSON reader refuses `\u+041`, as serde_json does, where the old copy read it as `A`. | Four reply-kind vectors were added first. On the old copy 3 fail, and on the refreshed copy all 218 tests pass. The call and answer generator now draws a `\u+041` text. |
| kmutate (STEER 2, Update 7) | cargo.lsrk and manifest.lsrk, the implementation files edited in this pass, were swept under 3214567e with seed 2 and 60 edits each. The inputs are hashed in [oracle/km/second-audit/sweep5/inputs.sha256](oracle/km/second-audit/sweep5/inputs.sha256). The other seven files did not change, and their 335a4d45 sweeps stand with that pin. | 120 seeded, 113 refused, 7 survived. Five survivors got a test or vector (test_ec_cargo_error_room, test_ec_hex_upper_room, the U+001F patch vector and the lossy vectors), each confirmed by a directed edit. Two are equivalent rows (cargo 75, manifest 405). Directed edits went from 146 to 166. |
| Compiler 3214567e | The whole check was rerun, the Rust comparison included. | Lean 3,417 approved and 1,640 residual on native64 and on wasm32. Replay 218/218 on native-o3, native-asan-ubsan and pilot. Wasm 218. 166/166 directed edits refused on native and Wasm. Suite 31 passed and 2 ignored; cold 2, draw_adapter 3, drawing 3 and edges 5 passed; 152 linked vectors matched. Generated, with no differences: answer, call, listing, manifest_name, patches, paths and edited documents 1,000,000 each; 1,000,000 written patch documents out of 1,063,922 generated. |

Remaining Rust work is named in [coverage.csv](coverage.csv). It is
unchanged except for build.rs, where the refusal texts are now K. A
manifest of 4 GiB or more cannot be passed to K as one u32-indexed
slice.
