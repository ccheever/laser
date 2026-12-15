# Store web study

## CRC baseline

[observed] Commit the raw samples in [oracle/bench.txt](oracle/bench.txt).
One input allocation of 1,048,576 bytes feeds both implementations. Both
have scalar state and static tables, no heap work inside the checksum.
Nine alternating pairs of eight calls gave median K 17.91 ms (range
17.87–18.47), Rust 4.02 ms (4.01–4.04). Rust repeats ranged from 4.01
to 4.04 ms. The combined Linux process high-water mark was 10,752 KiB
including the harness and launcher. This cannot separate per-arm RSS.
Rust slices by eight here. K uses one byte per step via the generated
ABI. This baseline does not justify replacement.

[observed] The oracle takes SplitMix64 directly from native/crc_tests.rs.
The first 84 tests sample alignments and tails, the 13 and 512 split
points, and all ten splits of the CRC-32C check string in checks/run.rs.
The latter uses the test's literal expected CRC. Three out-of-band edits
swap the polynomials or lose the preceding prefix. K owns the ROM tables,
stream state and update. This slice does not establish hardware selection,
full alignment coverage, observation or persistence. Failed setups before
the first run were a Cargo path one level short and counting lines without
the brief's final empty field. Both were corrected.

[observed] The api and files K implementations were available locally.
No extra dependency port or base helper was needed. The joined module
uses fixed-width lengths and byte counts following LLP 0041.004. Lean
counts include both vendors. They cover checked sites, not CRC results.

## Headers, entries and projections

[observed] On compiler dc92ac9b the joined module verified on both
targets. Vectors now include the eight LATER pairs from checks/headers.rs,
cuts through the checksum, wrong identity and kind, six admission inputs,
empty and deleted values, overlong and reserved keys, dirty padding and
both manifest log orders. Private helpers use the original format.rs
and format/native.rs via scratch links. Public operations use the locked
crate. The 16-table Castagnoli update consumes one 16 KiB work area per
active builder, with scalar tails. No separate performance claim.
The compiler's integer field imports cannot transport SwSlot with its
nested references, boolean fields or the signatures of the providers.
