# Lengths study

## Scope and ownership

The five source rows in [coverage.csv](coverage.csv) account for 1,342
lines at the Exact3 pin. The lead counts segments after splitting on
newlines, including five final empty segments. No Rust test file belongs
to lengths. The results concern these five runtime modules only.

K owns decimal parsing, signed wide arithmetic, construction and traversal
of comparison programs, geometry, alignment, text property updates and
their errors. The caller lends session storage. A published table consists
of a count, the comparison flag and seven words per live expression.
The builder checks dimensions and available space before appending. A
failed insertion can retry on a larger loan without losing the old prefix.
The 64-node bound allows a fixed stack for evaluation in traversal order.
The Rust test callback receives a K-produced visit schedule.

A detached text value with presence bits lets K publish the property and
height together. The Rust adapter transports the result through Arc so
an earlier clone can still observe its previous value. Vec, Arc, test
callbacks and final Debug formatting remain with the Rust API. The
adapter tests runtime calls. It cannot serve Rust const evaluation.
An invalid raw calculation ID produces diagnostic 8 in K. The adapter
restores the indexing failure at the Rust boundary.

The shared unit port provides magnitude products and carries. Local K
implements 128-bit decimal division, conversion and signed saturation.
The lead's source order supplies layout/unit and core exactly once.
Compiler update 3 accepts cross-module fixed-integer records on both
targets. Nested and floating fields such as those of LaCalcExpression
still require the shared join.
All loan positions have u32 semantics on both targets. No allocation
from the directory or layout graph examples survives a call.

## Decimal input and arithmetic

The first slice passed 42 Rust vectors in two replay batches. A second
pass over the mantissa avoids allocating a joined string or overflowing
on removable trailing zeros. Only ASCII decimal syntax can succeed.
Tests call the precision check directly at and above the signed count
limit instead of constructing multi-gigabyte strings.

The old compiler accepted an unknown unsigned conversion and returned
zero. All 234 arithmetic Wasm rows disagreed. The signed conversion of
a shifted magnitude with a sticky low bit avoids both the missing
operation and double rounding. The next 276 rows passed. The current
compiler also rejects undeclared calls.

A later probe combined the largest and smallest decimal exponents.
Wasm reported `{ count: 1976, bad: 6 }`, with the first disagreement
`[ [ 9, 1, 0 ], [ 10, 11, 0 ], [ 12, 2147483648, 0 ] ]`.
Rust release subtraction wraps at signed width before unsigned_abs.
Taking the magnitude of the wrapped difference fixed all six. Debug
overflow behavior is outside the comparison.

## Math reference

Snapshot 005 supplies the integer power, floating power, fused arithmetic,
cube and selection modules. The copies and license are unchanged. This
replaces the local power specialization. The default path follows Rust
powi. In exact_core_no_std the crate uses libm::pow. The 638 bitwise
power comparisons cover exponents -325 through 310 and two extreme
inputs. The codec canonicalizes floating NaNs.

The first signed-zero probe reported `{ count: 2012, bad: 2 }`. On macOS
arm64 the stock folds took negative zero for min and positive zero for
max in either order. Rust libm 0.2.16 takes the second operand on a min
tie and the first on a max tie. Each operation differs from stock on
one of two inputs, with zero ULP distance. A later division can observe
the sign. As required by PORTING.md the four folds use libm as the
reference for the pixel word. The gate records both sets of bits and
checks the adapted public generator separately for these cases.

## Original differential evidence before the audit

The stock and observed suites each passed 112 tests. The trace recorded
1,277 calls before deduplication. The generator combines those records
with public probes, boundary values and a seeded sequence. The 2,120
unique vectors check values, diagnostics, optional presence, stored rows
and post-error state. All passed in Node Wasm and in 111 replay batches
under optimized native, ASan/UBSan and Pilot. Fourteen private tests
exercise capacities, inactive words, metadata, invalid IDs, interval
corners, wide rounding and retry. See [evidence.json](evidence.json)
for pins, commands, hashes, counts and mutation witnesses.

The initial exploratory sweep left 31 of 196 changes undetected. Added
cases exercise zero interval endpoints, expression flags, truncation,
non-finite products, signed rescaling, exact capacities, alignment,
text equality, margin trimming, terminal host actions and side-specific
failures. The old reciprocal-at-zero mutation disappeared with the
switch to base. The earlier high-word conversion comparison can only
tie at magnitude 2^127 with a zero low word. The modified comparison
returned the same bits (0x47e0000000000000) on all three arms there.

| Implementation | Seeded by kmutate | Refused | Equivalent |
|---|---:|---:|---:|
| calculation | 40 | 40 | 0 |
| percentage | 40 | 35 | 5 |
| positioned | 36 | 36 | 0 |
| resolve | 40 | 39 | 1 |
| style_forms | 40 | 40 | 0 |

The first 196 trials used a development Wasm build
and the committed corpus. Refusal means the probe exited unsuccessfully.
The two forced exponent branches ran for 47 and 48 seconds with a
45-second limit on the Node child. Count these as bounded execution
checks. The [six original survivors](mutation-survivors.tsv) change comparisons
at ties where the result is unchanged. This exploration samples faults.
The separate release gate requires explicit vector disagreements for
81 selected mutations and failing private tests for six more.

## Harness and integration

Early Cargo probes reported E0463 (missing exact_layout) and E0514
(incompatible rustc). The gate now gets library paths from Cargo JSON
and uses the pinned Rust toolchain. On macOS the release link also failed
with `Not an int attribute (Producer: 'LLVM23.1.5-rust-1.100.1-stable' Reader: 'LLVM APPLE_1_2100.4.1.1_0')`.
Using `-Clto=thin` lets rustc consume its own bitcode. Stopping the
first collection to switch drivers left `error: Broken pipe (os error 32)`
in a Cargo subprocess. Both suites ran again.

At integration d45a2a5d3 the root build stopped in coverage_summary
with `AssertionError: (PosixPath('lists/coverage.csv'), 'layout/api/src/child_list.rs')`.
The inventory has 886 lines, the lists ledger 885. See NOTES.md. To
check source compatibility separately, the lead's assignments, production
and names helpers joined the same manifests in scratch. A temporary
hyphenated filename produced `error: expected ';' after top level declarator`
in a generated C symbol. Using the lead's filename combined.lsrk fixed
this. The direct join resolved 2,292 declarations. Both targets approved
6,175 of 10,820 sites with 4,645 residual checks. The group build with
the probe ABI has a different scope. Its two targets approved 1,069 of
1,676 sites each and retain 607 checks each.

## Percentage sum baseline

[Raw pairs](oracle/bench.csv) measure 65,536 sum_against calls per
process over eight decimals, changing bases and signed counts. Order
alternates. Startup and parsing are outside the timed loop. Rust calls
the optimized crate and K pays one generated ABI call per item. The
checksum covers both whole words and the fraction bits. All nine pairs
returned 6202113608735214722.

Median elapsed time was 5.198 ms in Rust and 27.784 ms in K. The median
of paired K/Rust ratios was 5.20. Both median peak RSS values were
1,968 KiB from wait4, converting Darwin bytes to KiB. Process RSS cannot
isolate stack use. Neither timed loop allocates heap storage. Two-word
division and the ABI are plausible costs. The sample is noisy on this
shared host, and integrated performance remains unmeasured. Shipping
Rust stays in place.

## Integrated run before the audit

On compiler 378c10b8 and rustc 1.100.1 the adapter passed 112 tests of
exact-layout and 67 of exact-layout-flex, with zero ignored. These include
the compile-fail examples, release-symbol check and Wasm edge-share test.
The 33 files under the two packages' test and example directories matched
the pinned tree in both the capture and adapter workspaces. The public
generator matched stock bytes, and both signed-zero orders matched libm.
The K-only build also succeeded with RUST_TREE pointing to a nonexistent
directory. Both direct combined builds completed. The lead later fixed the root
ledger check in f192f3361, accepting both line-count conventions.

The repository check printed `LLP references and metadata: spawnSync python3 ETIMEDOUT`
and `Gate exceeded its 60-second budget.` All four commands passed
individually. Caps inspected seven categories, all 22 regression tests
passed, issue format passed, and ref-check validated 271 LLP documents
and 1,522 references with zero errors or unchecked entries.
