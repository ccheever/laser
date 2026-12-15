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

## Next baseline

Use the integrated Writer → Reader → Strings path on the four strings
from pool.rs plus its trailing word. Compare equal progress, decoded
content, push and replacement with Rust. Alternate 15 pairs after one
warmup, include a duplicate Rust control and count allocation calls and
peak live requested bytes separately. Keep the candidate lifetime inside
the timed call. No tuning or replacement claim.

## Shared representation

The join keeps opaque descriptors and typed spans in one source.
Two three-arm probes exercise CodeError::at and range guards. Lean
approved 11/12 sites including their callers on native64 and Wasm32.
It retained the checked addition of start and length after the explicit
subtraction guard. The tests include an exact maximum and an overflowing
range. Record declarations without operations receive no coverage credit.
The schema writer must still generate typed row accessors. Within a
joined compilation unit field privacy relies on the accessor convention.
