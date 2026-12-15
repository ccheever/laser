# Android hybrid research

## Field traits

The first graph imports AhDecodedFieldHints from the frozen sibling
declarations. Both targets build directly. Lean approved 10 of 10 sites
on each. The 87 vectors combine the unit case, walking bits, field
boundaries and a deterministic generator. All three K execution modes
agreed on the packed word and every unpacked field. A short destination
retains a sentinel. No host work occurs during packing. The unpacker
writes nine caller-owned words. Rust still owns the other field behavior.

For the baseline use the same million argument tuples in both optimized
packers, sum the output words and alternate execution order. Report raw
elapsed nanoseconds and heap allocations after a warm-up, without claiming
whole-session speed. Keep Rust in place.

[Raw pairs](oracle/bench.tsv) use that rule, with K called through the
generated ABI. Median time per million packs was 5.096 ms for Rust and
14.409 ms for K on the shared Linux host. The Rust allocator counted
zero bytes in each loop. The K packer uses only scalars and the ABI
output word. The counter cannot see allocations made outside Rust.
The host was busy and the comparison includes the ABI. This baseline
does not qualify adoption. The first attempt to run the test-profile
binary gave `debug/examples/compare: No such file or directory`. The
measurement uses the dev example with exact-android optimized at 3.
