## Provider ownership

The pinned ICU4X data is immutable. A one-time export traverses the baked providers and records field types and raw values. The K owner in provider.lsrk chooses the 91 base and 12 collation marker visits, requires the expected IDs and row counts, checks repeated checksums and stores typed fields and complete rows in growing arenas. Rust binds 101 foreign marker types and calls the ICU4X iter_ids, load and Serialize methods. Its forwarding trait neither stores the records nor emits encoded bytes. The exporter no longer imports the Exact3 packer, replaces its BlobBuilder or asks Postcard to build the envelope. K constructs both streams. The saved SHA-256 values come from the old Rust export. The offline K program in layout.lsrk reads the envelope. It builds sorted locale and attribute pools in a sizing pass, then writes marker metadata and typed values in traversal order with duplicates. It uses jp_inner for the two fallback markers. Python verifies raw digests and quotes K byte literals. Both generated K files are committed. The full check repeats the export into scratch and compares the files byte for byte. The library build uses only committed data.

K selects the markers, expands the locale closure, interns each surviving record by hash and full byte comparison, assigns IDs in first surviving order, encodes the fields and writes the outer EXICU02 catalogue. K scans markers by hash bytes and heap-sorts selected rows by locale and attribute IDs. The pinned data has 34,929 base and 285 collation rows. The assumption that typed equality and serialized equality coincide is checked by the complete output comparisons for these dictionaries. User-defined provider types are outside the Rust interface.

Base snapshot 007 supplies text validation, byte formatting and case-insensitive ASCII equality. The shared catalogue supplies the cursor, writer, blob decode, ASCII lowercase, likely-subtag and parent logic. Local tags.lsrk projects an input tag into the first sorted variant and optional matching subdivision. It tracks transformed fields and distinguishes invalid language, subtag, extension and duplicate extension errors. This streaming projection is specific to the packer. Canonicalizing a full cache key with intl_parse would require additional storage and would lose the original diagnostic on invalid input. The adapter queries the required storage separately for each directory. It lends one word per slot for IDs and two words per slot for probing and sorting. Base directory and bank lengths are 561,784 and 3,395,519 bytes. Collation lengths are 4,952 and 1,404,156. The output allowance is twice their sum plus 32. Locale flags use one byte per entry in the shared pool. The reference types are strings, so arbitrary invalid UTF-8 is outside the public interface.

## Evidence and misses

The 226 native comparisons include alternate calendar spellings, exact errors, empty filters and seeded locale combinations. Six complete outputs compare byte for byte on Wasm. They cover default base and collation (1,130,126 and 1,101,791 bytes), selected records (65,331 and 219,543 bytes) and empty filters (60,598 and 219,543 bytes). The small two-marker directory allows Pilot to test serialization within its instruction and allocation limits. Postcard tests exercise payloads of 127, 128 and 129 bytes. Other small fixtures cover equal records in distinct slots, wraparound on collision, both heap children, marker checksums and the filter exemption. Three private ABI cases exercise exact and short output, scratch lengths, fallback parents, transformed identifiers, subdivision selection and error output. Exhaustion of host process memory is untested.

The first replay accepted en_US. The parser rejects an underscore in the language. In an other extension a different rule applies. A malformed part of two to eight bytes is consumed and skipped if the extension has a valid part. The 26 round 2 tag fixtures cover that rule and its limits. A duplicate-variant mutation initially passed 32 tests because it rejected every variant at the first one. Added successful variant and transform examples and a missing transformed field value. A calendar boundary mutation survived the first four full Wasm fixtures because all allowed Gregorian data. The empty filters now distinguish it. The subdivision flag mutation motivated a test separating a calendar value from a subdivision value. A final truncated integer now tests writer failure at the end of a payload. See mutation-survivors.tsv for equivalent cases.

## Generated comparisons and runtime checks

The generated oracle compares four million grammar-composed locale tags and calendar masks. Each input reaches both public pack functions. Most individual calls add a failing suffix to exercise which locale error wins. The generator serializes every accepted tag in successful batches as well as a sample of single successful filters. For each success both catalogues must match byte for byte. The independent entry example calls both pack functions on thirteen filters. Each bypass must reduce the number of K calls. Changing a catalogue byte or a refusal message after the real K call must also change the trace. The two-marker and one-record fixtures in the entry mutation replay check the exact workspace for both catalogues independently. Sharing the maximum output allowance in the full replay alone could hide a size error.

The new extension grammar contributed 117,444 accepted tags. The BCP 47 grammar added 404,783 more accepted tags. The fourth million mixes repeated keys and variant boundaries and adds 348,786 accepted tags. In all, 1,555,515 parsed successfully. Both pack functions agreed with the pinned Rust on 4,001,524 decisions apiece, including 2,447 successful outputs each. In round 2, seven K cases failed before the malformed-part correction. The seven mutation logs cover 193 edits, of which 188 were refused. The five equivalent changes are listed individually. The ordinary final-part examples could not detect advancing the cursor to one past the input length when the invalid part was last. A supplementary check requires every advance past a delimiter to consume an actual hyphen. This protects the u32 upper boundary without allocating a 4 GiB test tag.

The first two generators missed collisions between digits and letters. The new one includes all 1,296 ordered pairs and samples a wider grammar with arbitrary subtag lengths, case changes, damaged separators, private use and transformations. Rust determines the outcome. The original validator failed 26 new vectors and returned a different result on 33,780 of the new million tags. Assigning disjoint singleton bits fixed both comparisons. The tag mutation replay now also tests the boolean returned for invalid subdivision lengths and conflicting regions.

The Darwin audit exposed two more unguarded branches, with zero-leading variants and repeated subdivisions. Both edits passed all 126 original cases. The new tests compare the selected fields of the ICU locale so they see a bad projection even when the asset would be identical. See AUDIT-RESPONSE.md for the changed copies and witnesses. The extra three public pack failures cover long UTF-8 diagnostics up to 131,075 bytes. The ABI still requires a contiguous tag shorter than 4 GiB. Variant repetition scans earlier subtags and can require quadratic work.

Only the offline Rust export interprets the pinned ICU provider types. K requires a typed field stream because the baked providers expose the records through generated Rust macros and serde methods. Neither library target needs that exporter to build. The initial layout mutation replay accepted changes to the collection phase, text validation and fallback capacity. Passing empty buffers during collection and testing invalid pool bytes and a header-only fallback closed those gaps.

## Verification after the Darwin audit

On Linux x86-64, compiler 3214567e and rustc 1.100.1, all 144 vector tests and 3 extra ABI cases passed on native O3, native ASan/UBSan, Pilot and Wasm. Native64 and Wasm32 each had 572 approved sites and 560 residual runtime checks. The offline K layout build had 340 approved and 277 residual sites. The seven buffer digests and both regenerated K files matched. Three pack tests and 170 Ibex tests passed, with one upstream ignore. See evidence.json for the commands, digests and counts.

Across 13 public traces the check rejected 26 early returns, observed 39 changed K answers and detected 26 substitutions of stock Rust answers. The audit executable selects one method per process. These are sample paths. The original Rust tests run before any instrumentation.

The full check from a Git archive took 401 seconds with a previously populated Cargo target. The earlier cold run of this crate took 1,094 seconds before the final test and generator additions. Each check compiles isolated changed functions and their callers together and requires the designated failing witnesses. Private K inputs and logs for the separate kmutate sweeps are identified in mutation-pins.tsv. The timings apply to this shared Linux machine. We could not repeat the Darwin load.

## Provider transfer on 3214567e

The new exporter matched all 3,406,772 base and 1,404,001 collation bytes, the seven layout buffers, and both generated files. One additional test verifies the marker schedule, typed callback bytes, short allocations, checksum disagreement and invalid transitions on all three arms. Replacing the option callback tag failed that test. The first sampled sweep missed two short writes and an overwritten initializer. Bounded scratch and a one-byte owner exposed the writes. The final sweep refused 39 of 40 faults. The lone equivalent assignment is documented in mutation-survivors.tsv. The earlier seven files keep their historical compiler pins. No test feeds a newly invented ICU type into the fixed data provider.

The full Linux run took 316 seconds after the 578-second cold control. The visitor had 29 Lean approvals and 7 residual checks. The layout build had 341 and 278. The two runtime builds each had 573 and 561 after refreshing vendor/intl. All 147 cases, six Wasm assets, 226 native comparisons, 12,003,048 generated comparisons, three pack and 170 Ibex tests passed. One upstream ignore remained. All 26 bypasses, 39 altered answers and 26 stock substitutions were detected.

## Measurements after the ownership changes

The seven alternating release pairs from `./check.sh bench` on Linux x86-64 gave a median of 9,780,728 ns for Rust and 1,060,081 ns for K. The combined process peak in wait4 was 74,452 KiB. This may include launcher memory and cannot attribute peak usage to either side. Shared load varied between samples. Times below are in nanoseconds, Rust then K.

~~~text
12385839,1304768
10572917,1060081
9740439,979931
9646989,5833014
9780728,775633
8045234,6112624
10064785,635614
~~~

## Earlier measurements

Seven alternating optimized pairs from `./check.sh bench` on a shared host. Median Rust time was 9,456,406 ns and median K time was 1,838,290 ns. The process checks agreement. A direct run under GNU time peaked at 14,884 KiB for the combined binary. The wait4 value below can include the launcher before exec. Neither separates the two implementations.

~~~text
pack base en-US Gregorian, Rust ns, K ns
20285252,2384249
13150652,3776579
17745850,1838290
9147602,8454712
9182044,762185
8634382,616265
9456406,1421474

peak RSS KiB 74144
~~~
