# exact-plan measurement notes

## Entry identifier

Use 200,000 synchronous calls per sample cycling through Snapshot_2,
x-y9, 9, A.invalid and longerName-100_12. Check 120,000 acceptances.
Warm both, alternate the order for 15 pairs, repeat Rust as a noise
control and report median elapsed times and paired changes. Measure the
optimized shipping Rust function and release K including generated ABI.
Both receive valid strings without copying. Count heap allocations by
source and the K no_alloc certificate. This is a leaf baseline only.

[Raw samples](oracle/entry_baseline.csv) on Linux x86-64, release K,
rustc 1.100.1 -O3 with panic abort, one codegen unit. Median Rust
1,729,263 ns, K 996,375 ns. Paired change −42.0% (sample quartiles
−46.1% to −39.1%), control +0.2%. No heap allocation in either predicate,
borrowed input and scalar locals only. No stack high-water measurement.
The harness link excludes cross-language LTO. Branch mix, ABI overhead,
machine load and caller inlining limit generalization. This gives no
evidence of integrated loading performance.

Three-arm entry test passed. Native and Wasm each agreed on 10,521 cases
including non-ASCII and invalid byte strings. Lean approved 12/12 sites
per build. Accepting any first byte made all three arms return false.
The initial harness used the shell rustc outside the pinned workspace
(`E0514: found crate exact_plan compiled by an incompatible version of rustc`).
Then the release crate required panic strategy abort. Resolve rustc from
the oracle workspace and match panic settings. All later links passed.

## Shared representation

The join keeps opaque descriptors and typed spans in one source.
Two three-arm probes exercise CodeError::at and range guards. Lean
approved 11/12 sites including their callers on native64 and Wasm32.
It retained the checked addition of start and length after the explicit
subtraction guard. The tests include an exact maximum and an overflowing
range. Record declarations without operations receive no coverage credit.
The schema writer must still generate typed row accessors. Within a
joined compilation unit field privacy relies on the accessor convention.

## Reader

The cursor holds its own last error. Sticky mode freezes that error
and progress. Reader mode can retry even after a short field. K validates
UTF-8 including surrogate, overlong and last-scalar boundaries. This
covers the portable check used in place of simdutf8. No exact-num subset
is needed here. f64 stays raw, including signaling NaN payloads.

The first version used `0..<span.len`. Verify returned
`reader.function 19 failed Lean cutpoint check` and the same message
for functions 20 through 27. Binding the field to a local before the
loop restored certification (LLP 0037, authoring evidence). Six tests
including shared types passed in all arms. Native and Wasm each matched
14,077 traces of 15 observations against Rust Reader and Sticky,
including format.rs's three full 64 MiB count cases and the text
alignment matrix. This exercises the string reader in isolation.
The Value decoder and whole plan are still Rust. Lean approved 124/134
sites on both targets. Ten residual checks remain. Thirteen independent
mutations in oracle/mutate.py returned false in their intended tests.

## Differential gate

The joined entry, types and reader check now runs 121 tests on three
arms and rejects 14 mutations. Lean approved 136 of 146 sites on each
target. The three large count inputs use the exact count and remaining
length in the embedded tests and actual buffers for both ABI runs.
Stock Rust passed 164 with three ignored. There is no integrated claim
from running the stock tests. The writer and pool streams are generated
first so the K implementation can replay them as it grows.

## Owned bytes

The writer, clone and owned string reader replay 269 cases on native,
including signed values, raw NaN payloads, empty text and text larger
than the initial allocation. Three tests pass on all arms and ten
mutations fail. Lean approved 97/134 sites with the writer harness.
A 1024-byte cap forces refusal inside both a word and a string. The
test inspects the preceding field, retries, then checks a short export
and a successful export with a sentinel. Arena has no slice loan on
this pin. Extraction copies to a measured destination. Wasm compilation
of an allocating entry fails on the missing LaserArena runtime.
