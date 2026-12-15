# JS value trial

The first slice checks RFC 6901 index syntax and target width. On native64
30,011 seeded and boundary tokens matched Rust. Rejecting leading zeroes
only on tokens longer than two made test_jv_array_index fail (0/1).
Lean approved 12 of 15 sites on each width. The host lends a slice. K
requires no heap for this operation. The oracle must use the pinned
Rust toolchain 1.100.1 (the default compiler rejected the rlib with E0514).
Clang 21 searches for wasm-ld-21. The recipe gives the existing rustup
linker this name in scratch.

Measure compact parse and rewrite on the same repeated mixed document,
alternating optimized native K and Rust with identical byte checks.
Report paired wall time and process peak RSS in isolated processes,
including a repeat of the reference for noise. No shipping decision.

## Number output
All 60,009 Rust formatter fixtures matched, including signed zero, integers,
nonfinite payloads and subnormals. The fixed-array Dragon implementation
uses the limb primitives copied and prefixed from examples/decimal for
exact-num. It trades stack storage for heap traffic in arithmetic. K still
allocates the output. A loop over obj.count initially failed verification
with "function 23 failed Lean cutpoint check". Naming the limit fixed it.

## Parser
The original 20,000 seeded documents and their rewrites, 50,000 damaged
inputs, edge vectors, duplicates and both 50,000-member orders passed
byte comparison against the unmodified crate. The Rust suite reported
1,714 differing float reads in serde_json. K uses the local decimal port.
The cursor tracks the error byte and a UTF-8 correction. A parent link
replaces recursion. Object completion sorts integer handles by key and
arrival, then keeps the last duplicate. Temporary nodes and erased
members live to the end of the call. The current tree path materializes
discarded subtrees, a memory cost relative to Rust's direct visitor.

## Vector conversion
The revised rules supersede the initial testing plan. The captured
vectors cover all 32 named cases plus a seeded group. The first 950
generated batches and two retained K probes passed all three arms in
99.15 s. Very wide objects were compared separately in native code.
A postorder type table with numeric references admits the 1,024-deep
hand-built option shape without permitting that depth in a plan.
The native run matched 790 decode, 306 envelope and 2 plan vectors.
Local plan.lsrk and codec.lsrk implement the needed exact-plan subset.
The shared base tree in the merge has no numbered snapshot yet.

## IBSL
All 69 native layout, encode, decode and view traces matched. Initial
failure on encode vector 8 returned no answer instead of “TypedSlab row 0
must be a record with 3 fields”. A lower bound of five bytes assumed
the row was a record before validation. A unit value occupies one byte.
The corrected check widened both operands to u64 after the u32 spelling
caused a Lean cutpoint failure in jv_encode_rows. Reusable output uses
a private staging arena, so a refusal preserves all caller bytes but a
successful encode needs a copy. View validation builds its UTF-16 index
once, including a sentinel for each split surrogate.

## Rows
All 818 native replies matched, including malformed input, edits, changed
shape and negative zero. Among them 469 immediately repeated inputs checked
134,988 cache hits. The private collision test supplies its asserted
eight-row cap. The cache holds raw bytes and canonical decoded plan bytes,
moves surviving ranges on settlement and expires old ranges on refusal.
Parsing still happens before cache lookup. Unlike the Rust direct parser,
earlier occurrences of duplicate envelope keys have been collapsed before
candidate selection. That distinction can affect cache counts. No claim
about pointer identity of native Rust Items follows from checking K hits.
