# Layout corpus port study

## Scope and evidence

The lead group covers box_page, geometry, ranges and scroll_hosts. Its
four files include 793 Rust lines. [scope.tsv](scope.tsv) and
[GROUPS.tsv](GROUPS.tsv) also assign 98 files to the coordinator's other
15 groups. Their bodies still run in Rust during these tests. The root
coverage table claims only the four assigned files. The stock corpus is
a binary. The real cross-crate consumer includes box_page.rs by path
in layout/parity. See [README.md](README.md) for the ownership boundary.

## Geometry

The first slice checked unpublished indices. Reversing the expected
piece-count guard failed 19 of its 51 distinct cases. The full recorder
includes the pin's source and runs the four embedded geometry tests
with recording receivers. A second run uses the original comparator
to supply differences, exact comparison counts and omitted node lists.
The recorder includes empty and absent cases, signed extrema, individual
dimensions and deterministic combinations seeded with 1186. Its 130 calls
give 101 distinct inputs and answers. K checks construction and malformed
or short tapes separately.

K uses four passes. Inline boxes compare by ordered pieces. A nonempty
expected piece list with no published pieces increments an omission
counter and leaves later boxes eligible. The whole-list query keeps
scanning after the first mismatch. The adapter replays the reported
work count to the test callback. Production calls expose no per-edge
host callback. A borrowed tape replaces boxed vectors. The caller owns
the raw memory, K owns indexing, capacity checks and publication. The
diagnostic ABI uses the comparator's 23 edge names and u32 node IDs.

## Ranges and pages

The 14 corpus IDs and both sets yield 19,000 disjoint seeds. The recorder
walks each set through the Rust iterator, checks containment and selection
against the actual declarations, and stores family order, boundaries, UTF-8
paths and nine selection errors. Invalid ordinals have a sentinel. K owns
the bounds and name tables. The Rust view retains borrowed static variants.

The recorder calls the fractional-grid generator for all 50 pages and
reconstructs the corresponding response arrays from stored measurements.
It adds three markup cases and fourteen JSON inputs. K owns byte counts,
UTF-8 checks, the template, operation sequencing and validation of six
signed integers per row. A malformed suffix never publishes a row count.
The browser query script is literal content from the pinned source. Page
digests in the actual consumer exercise K at runtime. The pinned browser
could not be probed here. A scripted child checks process behavior only.

## Scroll hosts

The recorder wraps the stock activation and policy calls. It saves the
actual publication sequence, flags before and after the call and the next
bars. It follows the engine threshold test's stratum filter and paired
biases, runs the scroll-measure controls and adds 24 seeded batches of
40 publications. The 1,681 rounds include repeated publications and frozen
measurements. All 899 input trees are checked on regeneration. Replay
coalesces identical tree/answer pairs to 249. Separate cases cover all 25
axis pairs, both initial modes, direction, zero and large gutters, and 108
signed rounding comparisons. Arithmetic follows release Rust, including
wrapping the half-pixel addition.

The owner holds dense zero-based readings behind a one-based node API.
The operation rolls back partial growth before refusing capacity. A zero
payload and a missing reading have different meanings. Private tests cover
rollback, replacement, eligibility, malformed storage and the maximum
representable slot. Generated session tests cover per-round lifetime and
separate posts and reads. The host retains the live Exact3 solver. The
portable Wasm claim covers the frame, range, page and bar functions. The
measurement owner uses the separate native owner build.

## Dependencies and authoring

Base snapshot 005 supplies cursor, decimal, UTF-8 and JSON token routines.
No Rust JSON parser runs on the forwarded path. The only local dependency
projection is the overflow part of document::computed in
frames/scroll_hosts.lsrk. It applies element defaults and the sorted
overflow declarations, then uses layout/api's vendored overflow pair
normalization. Replace that projection with the styles producer when it
lands. There is no SHA-256 call in the four files. The surrounding tests
keep their original digests.

The shared integer records compiled as native imports in geometry and
ranges. The combined ABI joins sources in fixed order. Building a Wasm
test wrapper reported Lean cutpoint failures in the long frame and
scroll refusal tests. Extracting display and single-field validation
preserved the checks and certified both. Darwin's bundled lld rejected
the SDK stubs. A scratch clang driver drops just -fuse-ld=lld for tests.
The compiler and reference remain unchanged.

## Timing and limitations

[bench.json](bench.json) contains nine alternating optimized pairs. After
1,000 warmups each side compares 64 equal boxes with ports and two text
rectangles 12,000 times. The inputs are prepacked in their own layouts.
The checksums match. On compiler 2f0700f0 median Rust time was 12.15 ms
and K was 44.32 ms, about 3.65 times slower. Median process peak was
2,211,840 bytes on each side, including both input representations.
No heap growth is needed in either comparison loop. K includes validation
and ABI work. These samples exclude packing and come from a busy shared
machine. They establish neither end-to-end cost nor a shipping threshold.
Keep shipping Rust.
