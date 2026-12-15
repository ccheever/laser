Rust rejected en_US. The first replay reported {"ok":false,"passed":0,"failed":1}. Removed underscore splitting from the K language parser and kept the vector. The shared catalogue and base snapshot 002 are copied unchanged. The packer now uses the catalogue cursor, writer, blob decode, likely-subtag and parent logic. Its specialized two-pass builder avoids rebuilding a complete blob on every insertion. Local tags.lsrk parses the BCP 47 subset needed for locale closure, including transformed fields, private-use, sorted variants, and Unicode subdivision selection. intl-collator vendors this same file. Measure alternating release batches of en-US Gregorian pruning with full byte equality and shared peak RSS.

The immutable provider directory is in provider iteration order. Separate rank columns supply marker and entry sort order. K applies the filters and assigns IDs on the first surviving occurrence of each dictionary slot. This preserves first occurrence even if an earlier locale with the same bytes is removed. K copies opaque marker payloads and encodes the outer postcard structures, including optional checksums. The export interns equal provider bytes in ROM. No Rust packer or BlobBuilder runs inside the adapter. The Rust exporter requires a scratch workspace with the original baked providers, and uses the original traversal with a recording builder.

There were 96 matching Rust/K results including exact errors, alternate calendar spellings, empty filters and seeded locale combinations. The full seeded assets (1,130,126, 1,101,791, 65,331 and 219,543 bytes) and two empty-filter cases (60,598 and 219,543 bytes) also matched on Wasm. A calendar boundary mutation survived the first four full Wasm fixtures because all of them allowed Gregorian data. The portable suite already refused this mutation. The added empty-filter fixtures cover that distinction on the production data. Pilot has a five-million step limit and copies slices at calls, so the 46 three-arm cases use the real tables for locales but a small two-marker directory for serialization. Fourteen three-arm mutants were rejected. A duplicate-variant mutation initially passed 32 tests because it rejected every variant at the first one. Added successful variant and transform examples and a missing transformed field value. Production coverage comes from full native and Wasm comparisons plus unmodified tests (3 and 170 passed, 1 ignored). The source remains partial because the immutable dictionary already contains the inner postcard encodings from the pinned provider. General marker-specific serde implementations and rebuilding those encodings from typed ICU structures in K are outstanding. Generated dictionary rank and byte equivalence are trusted. No exhaustive proof for unusual ICU tags, fallback chains or parser diagnostics. No recovery test for exhausted host memory. No parity claim. The following raw comparison includes the advantage of storing serialized data, with RSS measured in a separate combined run.

~~~
pack base en-US Gregorian, Rust ns, K ns
9199269,373752
14702511,198608
12118367,2087438
15237966,1900727
19013502,501764
10668568,464839
9540943,361133

peak RSS KiB 7680
~~~
