# Location experiment

The first slice compares 10,000 conversions of u32 to WindowPolicy and back,
including all variants and a seeded xorshift stream. One three-arm test passed.
Changing the upper bound from <=3 to <3 fails test_loc_policy in all arms.
Lean approved 6/6 sites. This scalar slice allocates nothing.

Initial toolchain failures were resolved locally. The default SDK caused
`ld64.lld: error: could not load TAPI file ... unknown target arm64e.x1-macos`.
The installed 26.5 SDK links. Apple ar reported `illegal option -- D` so the
harness compiles emitted C directly. Rustc outside the pin gave E0514, missing
derive search paths gave E0463 and the system linker reported
`Unknown attribute kind (105)` reading LLVM 23 bitcode. The pinned rustc with
thin LTO and all dependency paths works.

The URL module passed 22,688 byte-for-byte comparisons including option
presence and the full segment refusal. Both original URL tests and the
policy test pass on all three arms. Lean approved 260/328 sites. The initial
build refused 257 residual sites with failed cutpoints in loc_eq and 22
other functions. Hoisting call-valued range limits and moving two trim
conditions into loop bodies restored certification. UTF-8 handling and
percent coding are local K helpers. The word store trades memory for
simple offsets. One word holds each byte. A capacity failure invalidates
the whole request and a retry starts at the header.
Table validation brings the three-arm suite to five tests. Overlap currently scans earlier patterns. This cannot meet the observed index work tests.

The query codec passes 2,901 exact comparisons including 1,848 exhaustive
states, 11 representative values, 18 refusals and 1,024 seeded integers.
Fixture extraction changes private field reads to equivalent public getters
in the scratch test module. The Rust crate itself is unmodified. Eleven
three-arm tests passed, taking 31.7 seconds. Lean approved 1,240/1,364 sites.

All 1,862 values matched on serialization, restoration, reserialization,
full projections and cold Back at both widths. The trace carries exact pane
counts, addresses and every typed destination in pop order. The independent
reader comparisons include 667 edits, truncations and version changes.
The writer consumes a contiguous tail. The reader defers route checks until
the binary structure is complete and traverses restored children in sorted order.

## Revised evidence protocol

The recorder links exact-location and includes the pin's modules by path
to reach the private candidates. Its first harvest wrote 158,407 records
(66,451,767 bytes). This includes the original iteration counts of the
19,999-seed declared suite, 1,848 exhaustive values, all four codecs,
the seeded generators, binary corruptions and additional browser inputs.
Harvest alone earns no rung. The old direct comparisons remain historical
evidence until replay is verified. No numbered base snapshot was present
at merge ede7efbc. The compiler pin had not changed.
