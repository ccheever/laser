# Navigation projection

The first navigation build used a grouped edit argument for the two
order buffers. The compiler reported `[LSR0105] argument order of
ah_nav_covered: expected MutSlice[u32], found Slice[u32]`. Give each
buffer its own edit qualifier. The first K replay used the reserved
identifier out and failed with LSR0002. Naming it output_size fixed it.

The adapter substitutes the seven entries_delta functions and keeps
the Rust row layout. Its first hostless run passed 65 tests with one
ignored. The recorders then forwarded the tests' direct calls to the
unchanged Rust functions and added a boundary generator. That pass
had 66 successes. The 502 calls cover 143 encoded frames with the
Back predicate, 140 decoder inputs, 132 occlusion decisions, 80
incoming transitions and seven snapshot extractions. All matched in
three-arm replay. Raw float payloads survive the wire, including NaNs
and negative zero. As in Rust, the placeholder flag is recomputed from
the visit. Trailing bytes, unknown bits and padding are accepted.
