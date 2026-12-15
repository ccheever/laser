## Provider ownership

The pinned ICU4X data is immutable. A one-time export traverses the baked providers and records field types and raw values. The serializer in oracle/fields.rs records integers, option discriminants, byte spans and sequence counts in declaration order. The outer envelope of this offline dump is read only by oracle/data.py. That script assigns dictionary slots for identical typed records and indexes for the two sort orders. The resulting K constants ship in this directory. The normal check and the library build never run the exporter. Reproduce the export after a reference build by running python3 oracle/freeze.py and then python3 oracle/data.py "$CARGO_TARGET_DIR/k-intl-pack/ref/js/intl-pack".

K selects the markers, expands the locale closure, assigns output IDs at the first surviving occurrence of each dictionary slot, serializes the payloads and writes the outer EXICU02 catalogue. The order of provider iteration can differ from both sort orders. Removing the first locale that uses a slot therefore changes where its output ID is assigned. The two fallback markers have a read-only lookup index for computing the locale closure. They are encoded anew when writing the output. The immutable data contains 34,929 base and 285 collation rows backed by 9,046 and 143 distinct typed values respectively. The export assumes that raw-field equality and serialized equality coincide on these pinned dictionaries. The complete assets check that assumption. General loading of user-defined provider types is outside the Rust interface.

Base snapshot 005 supplies text validation, byte formatting and case-insensitive ASCII equality. The shared catalogue supplies the cursor, writer, blob decode, ASCII lowercase, likely-subtag and parent logic. Local tags.lsrk projects an input tag into the first sorted variant and optional matching subdivision. It tracks transformed fields and distinguishes invalid language, subtag, extension and duplicate extension errors. This streaming projection is specific to the packer. Canonicalizing a full cache key with intl_parse would require additional storage and would lose the original diagnostic on invalid input. The output and two temporary ID arrays are lent by the caller. The K writer checks capacity before initializing either ID table. Moving the two 10,000-word arrays off the Wasm stack removed the largest locals. The reference types are strings, so arbitrary invalid UTF-8 is outside the public interface.

## Evidence and misses

The 96 native comparisons include alternate calendar spellings, exact errors, empty filters and seeded locale combinations. Six complete outputs compare byte for byte on Wasm. They cover default base and collation (1,130,126 and 1,101,791 bytes), selected records (65,331 and 219,543 bytes) and empty filters (60,598 and 219,543 bytes). The small two-marker directory allows Pilot to test serialization within its instruction and allocation limits. Eight additional postcard tests include values near length-prefix boundaries. Four private ABI cases exercise exact and short output, scratch lengths, fallback parents, transformed identifiers, subdivision selection and error output. Exhaustion of host process memory is untested.

The first replay accepted en_US. The parser now rejects underscores. A duplicate-variant mutation initially passed 32 tests because it rejected every variant at the first one. Added successful variant and transform examples and a missing transformed field value. A calendar boundary mutation survived the first four full Wasm fixtures because all allowed Gregorian data. The empty filters now distinguish it. The subdivision flag mutation motivated a test separating a calendar value from a subdivision value. A final truncated integer now tests writer failure at the end of a payload. See mutation-survivors.tsv for equivalent cases.

## Verification on 2f0700f0

Both Lean targets report 496 approved and 463 residual sites. All 54 generated tests and four private ABI cases passed on native O3, native ASan/UBSan, Pilot and Wasm. All 18 seeded three-arm mutations and four more full-asset changes were refused. The six kmutate runs produced 122 changes. The tests refused 118. The other four have individual equivalence arguments in mutation-survivors.tsv. The two constant data files offered no mutation sites. The adapter passed all three pack tests and 170 Ibex tests with one upstream ignore on Rust 1.100.1.

## Generated comparisons and runtime checks

The generated oracle compares a million grammar-composed locale tags and calendar masks. Each input reaches both public pack functions. Most individual calls add a failing suffix to exercise which locale error wins. The generator serializes every accepted tag in successful batches as well as a sample of single successful filters. For each success both catalogues must match byte for byte. The independent entry example calls both pack functions and requires a distinct missing K build for each bypass. The fixed temporary tables and output buffer are sized for this pinned provider. A filter can remove entries but cannot add provider values. Both full dictionaries and their largest unfiltered outputs fit the allocated space.

## Measurements

Seven alternating release pairs measure an en-US Gregorian pack including the ABI. Both versions use immutable provider data. Each pair checks the full bytes. Peak RSS covers both implementations in a separate run.

~~~
pack base en-US Gregorian, Rust ns, K ns
8748954,443967
8666651,254022
9012711,914943
8933752,2227404
8509735,2120975
7964197,313942
8941223,373891

peak RSS KiB 47900
~~~

The line above reports wait4 for the child launched from Python. It can include the launcher's pre-exec memory high-water mark. A separate direct Linux time run of the same benchmark binary measured 9,984 KiB peak RSS for both implementations together.
