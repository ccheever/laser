# Base 006 response to the independent audit of 005

The audit ran on Linux x86-64. This response uses macOS arm64, compiler
2f0700f0 and Rust 1.100.1. The auditor's 7.7 billion comparisons describe
the earlier snapshot. The counts below come from the new runs.

## F3. Wide objects

The JSON writer now pushes a key offset in constant time. At each
closing brace it restores source order, finds strictly increasing
runs, and merges adjacent runs on the existing tape. Ties keep the
right-hand value. Each pass reduces the number of runs by at least
half, rounding up. Already sorted keys need one scan and arbitrary
order needs O(n log n) comparisons. This applies to both writers.

[The scale check](oracle/json_scale.rs) compares exact compact and
pretty bytes with Rust for 5,000, 10,000, 20,000 and 40,000 keys in
ascending, descending and mixed order. On the published run 40,000
ascending keys took a median 7.94 ms in K and 6.13 ms in Rust. The
paired ratios varied widely. See [all pairs](oracle/json006.csv).
The audit's 34.3 seconds on 005 is a different machine and build.

The [006 TOML reader](snapshot/006/toml/reader.lsrk) uses splay trees
for sibling lookup during construction. It publishes links in creation
order or decoded key order without insertion sorting. The event layout
and capacity contract are unchanged. It passed the owner's Rust
differential and downstream checks using the [staging script](oracle/toml_snapshot.py).
The [wide-table check](oracle/toml_scale.rs) compares every key, value
and last-child link in both modes. [Raw pairs](oracle/toml006.csv)
measure sorted reading. Public lookup on a completed tape is linear.
For iteration walk the links once.

## Typed unknown values

The audit's standalone skip already accepted 5,000 nested containers.
The filesystem and grants readers each impose a local depth check at
128. A fixed skip buffer can independently limit discarded values.
The [K fixture](oracle/typed.lsrk) exercises the complete transition from
a key through base_skip_field to the following id and end of input.
The [Rust generator](oracle/pull_vectors.rs) compares a derived type
and Value at depths 0, 1, 125 through 129, 200, 512 and 1,024 with
arrays and objects, including truncated inputs. A 200-deep discarded
field passes. A full Value refuses opening number 128. One byte short
of the required stack gives a retryable storage error, leaving the
reader unchanged. There is no fixed recursion budget for discarded
values. [Migration instructions](ADOPT.md#changes-since-005) explain
how callers avoid imposing one. No consuming crate was edited.

## F2 and F6. Regression cases and build coverage

All seven accepted behavior changes and the four native-only catches
are now explicit runtime mutations in [mutations.tsv](oracle/mutations.tsv).
The successful test build runs the same assertions under native O3,
ASan/UBSan, Pilot and Wasm. The normal mutation loop runs laser test.
The large native counts remain separate from the four-build samples.

| Audit | New comparison |
| --- | --- |
| m01 | Exact binary32 and binary64 midpoints padded to 799, 800, 801 and 837 significant digit positions, with zero and nonzero tails |
| m02 | Three decimals around 8388609.5, including the exact f32 result 0x4b000002 |
| m09, m16b | Real final-block helpers on both sides of the 2³²-bit carry and at maximum lengths. Full SHA-256 and SHA-512 against sha2 on 536,870,911, 536,870,912 and 536,870,913 bytes on optimized native |
| m17, m18 | Exact, one-short and one-long destinations for display and digits, including zero, signs and integer limits |
| m26 | Low surrogate DFFF after high halves D800 and DBFF and invalid E000, through unquote and both Value writers |
| m03, m04 | Quarter and three-quarter values near 2⁵⁰ for Rust Display and serde_json's different tie rule |
| m07 | Lone DFFF in the pull stream, with exact error code and cursor |
| m13 | Missing exponent digits after the sign in 1e- |

The samples also include seeded binary32 round trips, the full Unicode
scalar sweep and a 100,000-number JSON replay. The optimized native
generator ran 1,015,754 documents, 1,000,038 JSON numbers and one
million quoted tokens with one million edits. Integer and float parsing,
UTF-8, word reads, hex and base64 decoding and percent encoding and
decoding each have million-input native sweeps. The [base evidence](evidence.json)
records the commands and results. It includes 137 deliberate runtime
mutation refusals and 74 separate binding bypasses detected by Rust
assertions. The derive probes supply expected answers only.

The supplementary [kmutate sweep](oracle/kmutate.tsv) covers 32 files.
Of 1,184 trials, 1,146 were refused and 38 have [equivalence
arguments](mutation-survivors.tsv). No trial timed out in the final set.
The audit's m08b is redundant because a second digit after zero fails
the enclosing delimiter check. In m25 a lone DFFF still fails scalar
encoding in unquote. The Value writers also validate it in the pull
reader. Neither observation is counted as a runtime rejection. The discarded trials m08 and m16 earned no credit.

## F5. Plus signs

Before the change the new +000 and +0 regressions each failed on 005.
base_hex4 now matches u32::from_str_radix on exactly
four bytes. base_unhex follows u8::from_str_radix on each two-byte pair.
The comparison no longer prefilters hex digits. All 65,536 pairs and
1,500,625 four-byte fields were checked, including the 22 and 10,648
valid plus forms. base_hex4_strict requires four actual hex digits.
JSON uses it on the pull, materialized and discarded paths.

## F1 and F7. Clean runs and dependencies

[check.sh](check.sh) ran unedited from a Git archive with a new Cargo
target and the locked dependencies. The offline error identifies the
stage and missing crate. An empty-cache test reported base64 0.23.1.
The lock retains crc32c 0.6.9, cpufeatures 0.3.2 and hybrid-array 0.4.16.
The full command attempts the five upstream suites and records any
missing optional dev package. Explicit upstream runs require them.
The default cache here lacked automod 1.0.17. With the dev cache set,
112 upstream tests passed. See [reproduction](CHECKS.md). No Rust
checkout is needed to build the base K sources.

## F4. Comparison cost and remaining limits

The Linux result for compare256 was **26.2× Rust**, with 26.8× by
minima. The prior 18.61× measurement was specific to macOS arm64.
The new [byte pairs](oracle/text006.csv) and [permutation pairs](oracle/merge006.csv)
still show substantial costs. Shipping Rust remains in place.

All 17 executable base modules have rung 2 evidence. No Rust file is
assigned here, so coverage.csv remains header-only. All 1,088 tests
passed per hosted build. Wasm ran 1,083. The five Arena tests require
a hosted runtime. Residual Lean checks remain. See [research](research.md)
for scope, memory and timing uncertainty.
