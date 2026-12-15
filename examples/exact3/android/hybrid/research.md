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

## Strict UTF-16

The decoder accepts little-endian pairs and stages a complete size and
validity pass before calling base_encode_scalar from base 006. An invalid
stream and a short output leave the entire loan untouched. Sixteen-bit
code units use byte pairs since K has no u16 slice. The two passes
avoid allocating an extra copy. Native, forced checks, Pilot and wasm32
agree on the 85 additional cases, including all samples in jni_measure.
The combined graph retained 51 runtime checks out of 132. An entry
consisting of unused imports failed with LSR0202. The archive joins
leaf bodies and still imports records and base text. Standalone replay
exercises the original sibling graph. See the lead blocker log.

The ad hoc flags exact_native, exact_canvas_images and exact_dynamic_colours
omitted prerequisite selections. Cargo reported
`error[E0425]: cannot find type \`Entry\` in this scope` at scene/src/entry_index.rs:58
and `could not compile exact-scene (lib) due to 167 previous errors`.
Use the complete android-hybrid-images unit selection. A separate direct
rustc experiment gave E0463 for exact_android. Cargo examples resolve
the pinned dependencies and are used for all reported results.
