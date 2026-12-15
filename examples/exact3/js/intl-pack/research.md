## Provider ownership

The pinned ICU4X data is immutable. A one-time export traverses the baked providers and records field types and raw values. The serializer in oracle/fields.rs records integers, option discriminants, byte spans and sequence counts in declaration order. The outer envelope of this offline dump is read only by oracle/data.py. That script writes the typed values in traversal order with duplicates, sorted locale and attribute pools, marker metadata and a lookup view for two fallback markers. Both generated K files are committed. The full check repeats the export into scratch and compares the files byte for byte. The library build uses only committed data. Traversal by the Rust serializer and layout by Python keep src/lib.rs partial.

K selects the markers, expands the locale closure, interns each surviving record by hash and full byte comparison, assigns IDs in first surviving order, encodes the fields and writes the outer EXICU02 catalogue. K scans markers by hash bytes and heap-sorts selected rows by locale and attribute IDs. The pinned data has 34,929 base and 285 collation rows. The assumption that typed equality and serialized equality coincide is checked by the complete output comparisons for these dictionaries. User-defined provider types are outside the Rust interface.

Base snapshot 006 supplies text validation, byte formatting and case-insensitive ASCII equality. The shared catalogue supplies the cursor, writer, blob decode, ASCII lowercase, likely-subtag and parent logic. Local tags.lsrk projects an input tag into the first sorted variant and optional matching subdivision. It tracks transformed fields and distinguishes invalid language, subtag, extension and duplicate extension errors. This streaming projection is specific to the packer. Canonicalizing a full cache key with intl_parse would require additional storage and would lose the original diagnostic on invalid input. The adapter queries the required storage separately for each directory. It lends one word per slot for IDs and two words per slot for probing and sorting. Base directory and bank lengths are 561,784 and 3,395,519 bytes. Collation lengths are 4,952 and 1,404,156. The output allowance is twice their sum plus 32. Locale flags use one byte per entry in the shared pool. The reference types are strings, so arbitrary invalid UTF-8 is outside the public interface.

## Evidence and misses

The 96 native comparisons include alternate calendar spellings, exact errors, empty filters and seeded locale combinations. Six complete outputs compare byte for byte on Wasm. They cover default base and collation (1,130,126 and 1,101,791 bytes), selected records (65,331 and 219,543 bytes) and empty filters (60,598 and 219,543 bytes). The small two-marker directory allows Pilot to test serialization within its instruction and allocation limits. Postcard tests exercise payloads of 127, 128 and 129 bytes. Other small fixtures cover equal records in distinct slots, wraparound on collision, both heap children, marker checksums and the filter exemption. Four private ABI cases exercise exact and short output, scratch lengths, fallback parents, transformed identifiers, subdivision selection and error output. Exhaustion of host process memory is untested.

The first replay accepted en_US. The parser now rejects underscores. A duplicate-variant mutation initially passed 32 tests because it rejected every variant at the first one. Added successful variant and transform examples and a missing transformed field value. A calendar boundary mutation survived the first four full Wasm fixtures because all allowed Gregorian data. The empty filters now distinguish it. The subdivision flag mutation motivated a test separating a calendar value from a subdivision value. A final truncated integer now tests writer failure at the end of a payload. See mutation-survivors.tsv for equivalent cases.

## Generated comparisons and runtime checks

The generated oracle compares a million grammar-composed locale tags and calendar masks. Each input reaches both public pack functions. Most individual calls add a failing suffix to exercise which locale error wins. The generator serializes every accepted tag in successful batches as well as a sample of single successful filters. For each success both catalogues must match byte for byte. The independent entry example calls both pack functions and requires a distinct missing K build for each bypass. The trace must also change after altering one output byte for each function while retaining the real K call. The two-marker and one-record fixtures in the entry mutation replay check the exact workspace for both catalogues independently. Sharing the maximum output allowance in the full replay alone could hide a size error.

## Update 4 results

Compiler 9d7587d8 and rustc 1.100.1 (20ddd0171 2026-11-25) on Linux x86-64. The 59 main tests and 4 additional ABI cases passed on native O3, ASan/UBSan, Pilot and Wasm. Native64 and Wasm32 each have 554 approved sites and 547 residual checks. The native residuals include 308 arithmetic overflow checks, 182 index checks and 57 slice, call or divisor checks. These remain runtime obligations. Both the crate and its dependent passed through the native adapter. See evidence.json for commands and individual counts.

The runner refused 22 portable mutations and four more on full assets. Across six implementation files, kmutate refused 147 of 153 changes. The two constant files offered no mutation sites. The six equivalent changes have individual explanations in mutation-survivors.tsv. The tests now cover the first insertion and the distinction between redundant lookup and reassignment.

## Measurements

Seven alternating release pairs from `./check.sh bench` on a shared host. The median was 9,239,012 ns in Rust and 1,129,466 ns in K. Both implementations run in the same process and check matching results. The wait4 peak below can include the launching process before exec. A separate direct run under GNU time peaked at 13,376 KiB for the combined binary. There is no per-language memory attribution.

```text
pack base en-US Gregorian, Rust ns, K ns
10333305,1129466
9245331,752620
9239012,902104
10482629,6119248
8873193,1300493
8915446,8450527
8889517,586360

peak RSS KiB 74144
```
