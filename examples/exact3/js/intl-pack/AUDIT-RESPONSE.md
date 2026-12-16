# Packer audit response

## Darwin follow-up at 03cc742837

**N1.** Both m4 and m6 survived the unmodified replay with 126 passes each. We added 18 component cases to oracle/vectors.rs. They compare the ICU projection of a parsed locale, including the selected subdivision. A successful parse alone could conceal a dropped subdivision. The positive side includes en-u-sd-ustx and en-1abc. The other cases include conflicting subdivisions in both orders, a short digit variant, a leading letter, true alone and in a list, a transformed key with and without a value and well-formed and malformed private use. The full check requires each of these changed copies to fail at its specified test.

| Edit | Required failing K test |
|---|---|
| m1, skip malformed private use | test_jp_error_48 |
| m4, take another sd after the first | test_jp_components_7 with en-u-sd-ustx-sd-ustx |
| m5, retain true | test_jp_components_10 with en-u-sd-true |
| m6, exclude zero | test_jp_components_0 with en-0abc |
| m7, accept a pending transformed key | test_jp_error_7 |

The proposed m3 edit adds only word 65536 to the early refusal. Its low byte is zero, impossible for an alphanumeric subtag. Even for a direct call the unmodified function returns false before writing because the low byte is nonalphabetic and word shifted right by 24 is zero. This equivalent edit contributes no rejection to the count.

**G0, H1 and R11.** Both public packers exercise the malformed other-extension rule and disjoint singleton bits. We added a fourth million tags drawn from a separate seed. It targets interactions of variants, sd, rg, dl, true, t, x, digit singletons, mixed case, damaged separators, non-ASCII and embedded NUL. The reviewer's private generator was unavailable. The new one runs inside the normal Rust comparison. It checks the original parse result and diagnostic, and sends accepted tags through successful batches as well as testing first failures.

**G2 and G3.** Each entry is tested separately on thirteen traces. A bypass must eliminate a K call. Changing the real K result must change the trace. Returning the stock Rust result for that method must mask the change while keeping the call visible. The tests also alter a refusal. Invalid tags of 65,536, 65,537 and 131,075 bytes check the diagnostic boundary and a split within a four-byte character. Fields for long diagnostics are validated in chunks. A contiguous input still has to fit a K slice.

**R10 and coverage.** K now reads the typed export, constructs the sorted key pools, lays out the banks and indices and produces the fallback view using the runtime encoder. The scratch export must match seven buffer digests and both committed files byte for byte. Python quotes the bytes. The offline Rust exporter still traverses ICU provider types with serde. The source row stays partial. The first layout sweep accepted five edits. Tests now pass empty output slices while collecting, reject invalid UTF-8 in each pool and require a fallback payload even when the header fits. All 40 edits were refused on repeat.

**Time and G5.** The audit stopped all three checks after 43 minutes. The runner now reads Lean totals from each target build, stages the writable Rust packages, shares Cargo dependencies between stages and caches only stock Rust outputs. A single mutation build per group keeps an independent changed call path and named witness for each edit. The driver checks every unmodified test and the exact set of failed witnesses. Full-asset changes run with distinct exports in fresh Wasm instances. All vendored base files matched 007 before testing. The full check verifies the bytes against the newest snapshot. See research.md for the rerun and timing limits.

## Round 3

**H1. Extension identities.** The bit mask for a folded ASCII singleton aliased each digit with a letter. Before editing K, 26 of 39 new vectors failed, including en-3-jM-s-h4 and the diagnostic for zh-9-2Qg-Y. The parser now maps digits to bits 0 through 9 and letters to 10 through 35. The K replay puts the old mask back as a negative control. The native harness checks both public pack functions on the reported tags byte for byte.

**n2. Other extensions.** The portable replay also changes the malformed-part branch so it clears the pending singleton. The refusal cases require a valid part.

**G2. Adapter controls.** Thirteen traces now include all ten former collisions. The driver alters a successful catalogue byte for each function and the rejection text supplied by K. It also checks that skipping each entry removes a call to K. This remains a sample of the adapter paths. The offline provider export remains partial.

**BCP 47 grammar.** The extra million seeded cases start with every ordered pair of the 36 singletons. The rest compose languages, extended languages, scripts, regions, variants, extension sequences, transformed and Unicode fields, private use and malformed parts. The grammar generates inputs only. The pinned Rust implementation decides acceptance, order and error text. Both consumers share the seed. The old validator differed on 33,780 of these inputs in a direct parse comparison. The corrected validator agreed on all one million, with 404,783 accepted.

The full check compares the base files with snapshot 007. The earlier sections below describe the preceding audit rounds.

## Round 2

**G0. Other extensions.** The new Rust vectors were added before the parser change. Seven failed on all three K arms. The pinned ICU parser consumes an invalid part of two to eight bytes in an extension other than t, u or x. It still requires a valid part in that extension. The parser now skips exactly those malformed parts without clearing the pending flag. This covers invalid parts before and after a valid one, embedded NUL, multibyte text, singleton boundaries and trailing separators. The check compares both pack functions on the reported tags. The first million generated tags retain their original seed. A second million mix extension types, byte lengths and malformed text. Successful tags are also packed in batches.

**G1. Interning and marker order.** The primary replay now tests different equal-length payloads in the same initial hash bucket, including wraparound. It rejects mp1, which trusts the hash, and mp2, which makes the multiply checked. The exporter asserts unique marker keys for each pinned catalogue. An artificial tie in the private next-marker operation pins selection of the first minimum and detects mp3 even though the two providers have no ties.

**G2. Result checks.** Both entry points run three times with independent filters including co-b-true-İ. For each trace, the driver separately skips each call and changes one output byte after the real K call. It compares with the matching unmodified Rust trace. This samples result use on the three filters.

**G3. Adapter failures.** The adapter propagates K binding errors and checks the length before publication. A zero or oversized result fails without an assertion. Those are bridge failure paths. A single slice must fit u32. Host memory exhaustion and 4 GiB inputs remain untested.

**G5. Dependencies.** Refreshed all six changed shared intl modules from the integration branch, including the joined fallback lookup. Snapshot 006 was current. The provider export remains partial as described under F2.

## Round 1

### F2. Provider ownership

The previous exporter collapsed equal provider records and stored marker ranks and row permutations. The audit correctly identified that work outside K. The new directory retains duplicate records in provider order, with no precomputed output ranks or permutations.

At runtime K filters the directory, hashes each selected typed record and compares all bytes on a hash hit. It assigns an ID on the first selected occurrence. K emits marker hashes in byte order and heap-sorts selected rows by locale and attribute IDs from the lexicographic string pools. It encodes the fields, lengths, checksums and catalogue framing. The test directory includes distinct equal records. The collision test forces a probe to wrap from the last slot to the first.

The row remains **partial**. The offline Rust exporter still traverses baked ICU types using a custom serde serializer. At this earlier audit Python laid out the immutable provider records, string pools and fallback lookup view. The Darwin follow-up above moved this step into K. `./check.sh` now repeats that export under the build directory and requires byte equality with both committed K files. `./check.sh build` uses only the committed files. No provider iteration or serde implementation runs in the adapter.

### F6. Storage

The production adapter queries `jp_workspace` for locale count, record count and an output bound for each catalogue. A directory row has enough space at twice its width for the two bounded pool strings and a varint ID. Twice the bank width covers typed fields, including integers that expand to ten bytes, and payload lengths. The bound also includes the outer header. Marker counts are accumulated one marker at a time. There is no 96-marker table, 10,000-record cap or 2 MiB output refusal. The full Wasm fixture obtains its workspace sizes from K. Initially its shared maximum allocation hid six altered size reports. It now checks all six answers against the pinned directory sizes before allocation. The independent small-directory test in oracle/workspace.lsrk and the original full assets together rejected all 33 entry mutations. Private K cases cover exact and short buffers, short hash and ordering storage, and an empty write at the end of a buffer.

### F7. Missed mutations

The postcard fixtures now reach payload sizes 127, 128 and 129 (jp2). A singleton marker with a checksum tests the flag byte beside a different byte (jp4) and omission of the checksum for zero rows (jp8). The marker 44 filter exemption moved into the primary K replay (jp7). The four edits are in `oracle/mutations.tsv`. The old manual change from `ids[slot]==0` to `ids[slot]!=1` became equivalent with content interning. It looks up already assigned IDs other than 1 again, always finding the same representative. The automatic unconditional lookup has the same explanation in mutation-survivors.tsv. The revised manual change to `ids[slot]==1` skips the first insertion. Six full Wasm catalogues and the native and generated Rust comparisons check complete output bytes.

### F0 and F4. Integration and dependencies

The shared integration runner changes the first byte returned by K independently for each pack function while retaining the real call. It also checks both early returns. The runner compares all vendored base files with snapshot 006, including the refreshed codec, number and radix modules.

Run `./check.sh build` without RUST_TREE, then `./check.sh` and `./check.sh bench` with the pinned tree. The README lists the per-file mutation commands.
