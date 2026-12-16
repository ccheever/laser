# Packer audit response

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

The row remains **partial**. The offline Rust exporter still traverses baked ICU types using a custom serde serializer. Python lays out the immutable provider records, string pools and fallback lookup view. `./check.sh` now repeats that export under the build directory and requires byte equality with both committed K files. `./check.sh build` uses only the committed files. No provider iteration or serde implementation runs in the adapter.

### F6. Storage

The production adapter queries `jp_workspace` for locale count, record count and an output bound for each catalogue. A directory row has enough space at twice its width for the two bounded pool strings and a varint ID. Twice the bank width covers typed fields, including integers that expand to ten bytes, and payload lengths. The bound also includes the outer header. Marker counts are accumulated one marker at a time. There is no 96-marker table, 10,000-record cap or 2 MiB output refusal. The full Wasm fixture obtains its workspace sizes from K. Initially its shared maximum allocation hid six altered size reports. It now checks all six answers against the pinned directory sizes before allocation. The independent small-directory test in oracle/workspace.lsrk and the original full assets together rejected all 33 entry mutations. Private K cases cover exact and short buffers, short hash and ordering storage, and an empty write at the end of a buffer.

### F7. Missed mutations

The postcard fixtures now reach payload sizes 127, 128 and 129 (jp2). A singleton marker with a checksum tests the flag byte beside a different byte (jp4) and omission of the checksum for zero rows (jp8). The marker 44 filter exemption moved into the primary K replay (jp7). The four edits are in `oracle/mutations.tsv`. The old manual change from `ids[slot]==0` to `ids[slot]!=1` became equivalent with content interning. It looks up already assigned IDs other than 1 again, always finding the same representative. The automatic unconditional lookup has the same explanation in mutation-survivors.tsv. The revised manual change to `ids[slot]==1` skips the first insertion. Six full Wasm catalogues and the native and generated Rust comparisons check complete output bytes.

### F0 and F4. Integration and dependencies

The shared integration runner changes the first byte returned by K independently for each pack function while retaining the real call. It also checks both early returns. The runner compares all vendored base files with snapshot 006, including the refreshed codec, number and radix modules.

Run `./check.sh build` without RUST_TREE, then `./check.sh` and `./check.sh bench` with the pinned tree. The README lists the per-file mutation commands.
