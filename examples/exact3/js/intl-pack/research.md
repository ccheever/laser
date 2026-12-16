## Provider ownership

The pinned ICU4X data is immutable. A one-time export traverses the baked providers and records field types and raw values. The serializer in oracle/fields.rs records integers, option discriminants, byte spans and sequence counts in declaration order. The outer envelope of this offline dump is read only by oracle/data.py. That script writes the typed values in traversal order with duplicates, sorted locale and attribute pools, marker metadata and a lookup view for two fallback markers. Both generated K files are committed. The full check repeats the export into scratch and compares the files byte for byte. The library build uses only committed data. Traversal by the Rust serializer and layout by Python keep src/lib.rs partial.

K selects the markers, expands the locale closure, interns each surviving record by hash and full byte comparison, assigns IDs in first surviving order, encodes the fields and writes the outer EXICU02 catalogue. K scans markers by hash bytes and heap-sorts selected rows by locale and attribute IDs. The pinned data has 34,929 base and 285 collation rows. The assumption that typed equality and serialized equality coincide is checked by the complete output comparisons for these dictionaries. User-defined provider types are outside the Rust interface.

Base snapshot 007 supplies text validation, byte formatting and case-insensitive ASCII equality. The shared catalogue supplies the cursor, writer, blob decode, ASCII lowercase, likely-subtag and parent logic. Local tags.lsrk projects an input tag into the first sorted variant and optional matching subdivision. It tracks transformed fields and distinguishes invalid language, subtag, extension and duplicate extension errors. This streaming projection is specific to the packer. Canonicalizing a full cache key with intl_parse would require additional storage and would lose the original diagnostic on invalid input. The adapter queries the required storage separately for each directory. It lends one word per slot for IDs and two words per slot for probing and sorting. Base directory and bank lengths are 561,784 and 3,395,519 bytes. Collation lengths are 4,952 and 1,404,156. The output allowance is twice their sum plus 32. Locale flags use one byte per entry in the shared pool. The reference types are strings, so arbitrary invalid UTF-8 is outside the public interface.

## Evidence and misses

The 226 native comparisons include alternate calendar spellings, exact errors, empty filters and seeded locale combinations. Six complete outputs compare byte for byte on Wasm. They cover default base and collation (1,130,126 and 1,101,791 bytes), selected records (65,331 and 219,543 bytes) and empty filters (60,598 and 219,543 bytes). The small two-marker directory allows Pilot to test serialization within its instruction and allocation limits. Postcard tests exercise payloads of 127, 128 and 129 bytes. Other small fixtures cover equal records in distinct slots, wraparound on collision, both heap children, marker checksums and the filter exemption. Three private ABI cases exercise exact and short output, scratch lengths, fallback parents, transformed identifiers, subdivision selection and error output. Exhaustion of host process memory is untested.

The first replay accepted en_US. The parser rejects an underscore in the language. In an other extension a different rule applies. A malformed part of two to eight bytes is consumed and skipped if the extension has a valid part. The 26 round 2 tag fixtures cover that rule and its limits. A duplicate-variant mutation initially passed 32 tests because it rejected every variant at the first one. Added successful variant and transform examples and a missing transformed field value. A calendar boundary mutation survived the first four full Wasm fixtures because all allowed Gregorian data. The empty filters now distinguish it. The subdivision flag mutation motivated a test separating a calendar value from a subdivision value. A final truncated integer now tests writer failure at the end of a payload. See mutation-survivors.tsv for equivalent cases.

## Generated comparisons and runtime checks

The generated oracle compares three million grammar-composed locale tags and calendar masks. Each input reaches both public pack functions. Most individual calls add a failing suffix to exercise which locale error wins. The generator serializes every accepted tag in successful batches as well as a sample of single successful filters. For each success both catalogues must match byte for byte. The independent entry example calls both pack functions on thirteen filters. Each bypass must reduce the number of K calls. Changing a catalogue byte or a refusal message after the real K call must also change the trace. The two-marker and one-record fixtures in the entry mutation replay check the exact workspace for both catalogues independently. Sharing the maximum output allowance in the full replay alone could hide a size error.

The new extension grammar contributed 117,444 accepted tags. The BCP 47 grammar added 404,783 more accepted tags. A total of 1,206,729 parsed successfully. Both pack functions agreed with the pinned Rust on 3,001,180 decisions apiece, including 1,923 successful outputs each. In round 2, seven K cases failed before the malformed-part correction. The six-file mutation run sampled 153 edits and rejected 148. The five equivalent changes are listed individually. The ordinary final-part examples could not detect advancing the cursor to one past the input length when the invalid part was last. A supplementary check requires every advance past a delimiter to consume an actual hyphen. This protects the u32 upper boundary without allocating a 4 GiB test tag.

The first two generators missed collisions between digits and letters. The new one includes all 1,296 ordered pairs and samples a wider grammar with arbitrary subtag lengths, case changes, damaged separators, private use and transformations. Rust determines the outcome. The original validator failed 26 new vectors and returned a different result on 33,780 of the new million tags. Assigning disjoint singleton bits fixed both comparisons. The tag mutation replay now also tests the boolean returned for invalid subdivision lengths and conflicting regions.

## Round 3 verification

Compiler 3214567e and rustc 1.100.1 (20ddd0171 2026-11-25) on Linux x86-64. The 126 main tests and 3 additional ABI cases passed on native O3, ASan/UBSan, Pilot and Wasm. Native64 and Wasm32 each have 572 approved sites and 560 residual checks. The native residuals include 314 arithmetic overflow checks, 185 index checks and 61 slice, call or divisor checks. These remain runtime obligations. Both the crate and its dependent passed through the native adapter. See evidence.json for commands and individual counts. The per-file compiler pins for the mutation sweeps are recorded in mutation-pins.tsv.

## Measurements

Seven alternating release pairs from ./check.sh bench on a shared host. The median was 18,326,566 ns in Rust and 3,032,223 ns in K. Both implementations run in the same process and check matching results. The wait4 peak below can include the launching process before exec. A separate direct run under GNU time peaked at 14,592 KiB for the combined binary. There is no per-language memory attribution.

~~~text
pack base en-US Gregorian, Rust ns, K ns
20361731,1171650
20473489,767833
18326566,3032223
17145132,18103471
21626850,947743
18269269,9263338
15160251,4535880

peak RSS KiB 74028
~~~
