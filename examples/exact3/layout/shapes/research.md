# Shape port study

[observed] The first circle slice passed one three-arm K test and six
comparisons with Rust. Replacing the radius with zero failed the test
(`"passed":0,"failed":1`). Lean approved 82/83 sites including tests.
The original local `unit.lsrk` represented the subset of exact-layout-unit needed
here, using raw i32 values for LayoutUnit, coordinate pairs for LayoutPoint
and LayoutSize, four coordinates for LayoutRect and a scale of 64.

[observed] The original workspace command failed with
`failed to get ibex-bc as a dependency of package exact-js-ibex` and
`can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)`.
The scratch workspace in `oracle/reference.py` ran all seven original
tests with the same manifests, sources, release profile and lock entries.
The system archiver reported `ar: illegal option -- D` on a probe
(`ar rcsD failed (exit status: 1)`), so the harness links the emitted
C object directly. The first link lacked Rust's thin LTO setting and
failed with `Unknown attribute kind (105) (Producer: 'LLVM22.1.6-rust-1.97.0-stable' Reader: 'LLVM APPLE_1_2100.4.1.1_0')`.
Using the workspace thin LTO setting fixed it.

[observed] With four projectors, the edge selector and the in-place
heap sort, five fixture tests passed. The first mask build reported
`Lean certify gate failed on shapes (33 residual site(s)): sh_mask failed certify no_trap`.
The capacity response has two disjoint fields. Packing them with OR
and a guarded increment preserved the claim (355/386 sites approved
overall, 31 retained). K requires a binding even for a unit call
(`K line 492: use an explicit return, binding or assignment`).

## Final ownership and checks

[observed] The source pin is the one in [PORTING.md](../../PORTING.md).
The compiler pin for the audit rerun is
`dc92ac9bdf9c69cb80b57c2959c232341494323a`.
Counting newlines as wc does gives 595 source lines and 175 test lines.
All seven tests remain in Rust and their inputs run through K replay.
The independent K tests cover arithmetic, internal choices and misuse.
The library uses no Rust callbacks or heap. It joins
the sources in [check.sh](check.sh) to share the row, corner and
edge records. Its only external storage is the synchronous input and
work loans in [README.md](README.md). K reserves scratch from both ends,
checks for collision and releases the polygon region on return. Gaps
overwrite consumed exclusions. The host controls the backing capacity
and retries a whole call after refusal. Unpublished work has no use after
a trap. Both public queries certify no allocation.

[observed] The [earlier trial](../../../shape_exclusions/exclusions.lsrk)
supplied the lattice chord, arc search, corner normalization, run scan,
edge selectors and gap logic. This port also owns the shape dispatch,
record representation, sort, partition and tangent work. The signed
determinant in [polygon.lsrk](polygon.lsrk) subtracts magnitudes before
floating conversion and retains a carry above bit 63 for opposite signs.
The explicit field copies in [model.lsrk](model.lsrk) keep wire offsets
visible but take 34 assignments. A typed array of records constructible
inside K tests would reduce that duplication. No compiler change is
required for this port.

[observed] The merged layout-unit file at snapshot
`daff9eff81aeaf8ef3e2a581964187be2f3c0634` replaces the local subset.
K now uses lu_raw and LU_SCALE directly. The base order helpers produce
a separate permutation, which cannot sort this same mutable loan in
place. The base tree at the merge had no numbered snapshot with that
operation. Keep sh_sort and the signed determinant here. The updated
compiler can share an integer-only declaration. ShPlacedShape still
crosses helper boundaries by value. ShCorners and ShEdge contain f64
fields. None of the joins or declarations can be removed yet. Shapes
share their records in model.lsrk.

[observed] The [independent harvest](oracle/harvest.sh) compiles the
driver without K. All 32 calls in seven fixture functions are captured
and checked against [the saved rows](oracle/fixtures.jsonl). The
Rust-only run supplies the full corpus. K consumes its exact integers
and bytes, including the expected gap count and order. Each generated
test handles at most 128 vectors, allowing Pilot a fresh fuel budget.
Eleven invocations run 348 batches on all three arms, including a Pilot
comparison against every Rust answer.

[observed] Both release and forced-check builds on native64 and Wasm32
agreed with the unmodified Rust oracle on the following final corpus.
Each input runs one band and two next-edge queries. The original
[parity cases](../../../shape_exclusions/parity.rs) supplied the random,
spill and repeated-crossing inputs. See [compare.rs](oracle/compare.rs).

| Input family | Bands |
|---|---:|
| Original fixture calls | 32 |
| Mixed benchmark bands | 16 |
| Six polygon counterexamples and three half-open clip probes | 9 |
| Margin-free ellipse at a binary64 lattice boundary | 1 |
| Margins, invalid bands and empty batches | 11 |
| Large thin-band polygons, seed 92847 | 8,192 |
| Spills, extreme dimensions and saturated edges | 46 |
| Repeated crossings and both fills | 160 |
| Random singles and groups, seed 8272119 | 36,000 |
| Total | 44,467 |

[observed] In the audit rerun the new corpus has 88,934 edge values.
Native and Node start at zero capacity and check both canaries through
76,286 retries per mode. Seven standalone tests run on optimized native,
forced ASan/UBSan, Pilot and both Wasm builds. All 74
[source mutations](oracle/mutations.py) compiled with Lean and failed
an execution assertion on Wasm. See [the response](AUDIT-RESPONSE.md)
for the mapping from findings to checks. The extra native release
family in [pyth.rs](oracle/pyth.rs) uses independently generated
Pythagorean slopes, reflected triangles, both orientations and
commensurate margins. It matched three million more bands and six
million edge queries. This is a new generator using seed 12. The
auditor's original generator was outside this checkout.

[observed] Lean approved 377/458 library sites on each target, leaving
81 runtime checks. Including the standalone tests, 493/575 sites were
approved and 82 remained checked. Verification assumes valid disjoint
loans. The proof does not establish numerical equivalence or native
correctness. The [evidence file](evidence.json) records pins, commands
and counts. Detailed site reports are under
`$CARGO_TARGET_DIR/shapes-check/{library,shapes}-{native64,wasm32}.json`.

[observed] The [adapter workspace](oracle/adapter/workspace.py) removes
all Rust implementation modules and extracts the public type declarations
from the pinned source. The ordinary locked offline suites ran against the
optimized K library with debug Rust callers. All seven shape tests passed,
with 27 band calls and five edge calls. Although the assignment's normal
dependency count was zero, layout-block declares a test dependency.
Its linked_shape_and_balance_policies_run_in_registry test made three
band calls. The full dependent suite passed 192 tests, leaving 21 ignored
by upstream. The adapter trace counts successful public calls, with no
Rust fallback. Integration exercises a subset of the possible polygons
and masks. The vector suite remains the larger numerical comparison.

[observed] The repository gate passed all four groups, including 22/22
caps tests. The first invocation let npm perform its automatic version
lookup (`http fetch GET 200 https://registry.npmjs.org/npm 221ms`),
outside the lane's offline rule. No package was installed. The documented
recipe forces offline mode and disables the update notifier.

## Audit benchmark

[observed] A fresh `./check.sh bench` pair gave 125,411,250 ns and
2,424,832 bytes peak RSS for Rust, 137,305,625 ns and 2,113,536 bytes
for K. The checksums were both 14357236337838931592. The harness uses
wait4 for RSS and records one pair. K took longer in this pair while
other work was running. No timing threshold is part of the gate.

## Earlier benchmark before the audit

[observed] `./check.sh bench` ran the mixed workload once on macOS
arm64. Each optimized implementation ran 4,096 sweeps of 16 bands
with both queries on the same five prebuilt shapes. The timer excludes
encoding. The process counters include startup and the Rust driver.
K uses a reusable 512-byte loan while the Rust path returns owned vectors.

| Path | Elapsed ns | Peak RSS bytes | Retired instructions | Peak footprint bytes | Checksum |
|---|---:|---:|---:|---:|---:|
| Rust | 122100625 | 2408448 | 897837438 | 1704272 | 14357236337838931592 |
| K | 113292125 | 2080768 | 809976694 | 1425744 | 14357236337838931592 |

[inferred] This single pair checks the benchmark path. It cannot
establish performance parity. Timing stays outside the evidence gate.

## Archived baseline before the rule change

[observed] Apple arm64, Apple Clang 21.0.0 with -O3 and
-ffp-contract=off, rustc 1.97.0 release with thin LTO and one codegen
unit. [bench.rs](oracle/bench.rs) prepares both representations in the
same binary. Each process times 4,096 sweeps of 16 bands, 65,536 calls
to each query. Each band spans one pixel of a 40-pixel container with
a circle, offset ellipse, rounded inset, concave polygon and alpha mask.
All 39 runs including the discarded warmup triple returned checksum
14357236337838931592. The 12 retained triples rotate through all six
orders twice. [Raw paired samples](oracle/samples.csv) include order,
load, nanoseconds, maximum resident bytes, retired instructions and peak
footprint bytes from the original driver at commit `4dbeca7d`.

| Median per process | Rust | K | Duplicate Rust |
|---|---:|---:|---:|
| Timed loop, ms | 102.854 | 100.198 | 102.661 |
| Maximum resident bytes | 2,310,144 | 2,064,384 | 2,310,144 |
| Peak footprint bytes | 1,622,352 | 1,425,744 | 1,622,352 |
| Retired instructions per band and edge pair | 13,610 | 12,345 | 13,634 |

[observed] The median paired time change was −2.30%, ranging from
−5.65% to +4.89%. The duplicate Rust control changed by −0.62%
(range −2.54% to +1.18%). Process memory and instruction counters
include startup. The loop includes K ABI calls and Rust Vec allocation
and destruction. K uses a reusable 512-byte stack loan. Neither input
construction nor encoding is timed. These process peaks do not isolate
temporary allocation cost.

[inferred] The baseline is inconclusive. It includes a K regression in
one pair, uses different temporary storage strategies and covers one
mixed workload on a shared machine. There is no downstream timing
measurement or tuned Rust control here. K inserts active edges in
midpoint order. Rust uses unstable sorting, so arbitrary equal-key orders
on larger nearly coincident polygons remain a risk. The earlier split-product norm failed on the audit
cases below and has been removed. Portable slice counts stop at u32. Keep the
shipping implementation in place.

## Independent audit reproduction

Before changing polygon arithmetic, I harvested the six polygons from
the audit with the unmodified crate. Replaying each line of
`oracle/polygons.jsonl` separately with `node oracle/replay.mjs` failed
on both the previous release and forced Wasm builds. In input order the
assertions reported actual edges 220, 54524, 5581, 11208, 4084, 15470
against expected 221, 54525, 5582, 11207, 4085, 15471. I lowered the
polygon rung pending correction. The harness also includes the three
wrap flows on the four insets touching or outside the container.

### Measuring Rust before replacing the norm

I used rustc 1.97.0 at -O with unmodified binary64 `f64::hypot` and
black-boxed arguments. Input order in `oracle/hypot_inputs.rs` is the
21 edges of the six failing polygons in both directions followed by
3,000,000 seeded signed rational slopes. The second argument is 1.
The macOS arm64 and Linux x86-64 runs agreed on 2,627,987 pairs and
disagreed on 372,055. On the disagreements macOS was one ulp above the
exactly rounded value 186,208 times and one below 185,847 times. The
Linux result was correctly rounded throughout. For example, at index 0
the slope bits c00545d1745d1746 gave 4006ba2e8ba2e8bb on macOS and
4006ba2e8ba2e8ba on Linux. At index 14 both gave 3ff39ac6ea39ac6f.
These conclusions are sample-specific.

Local Docker daemons were offline. I booted a disposable, networkless
Linux 6.8.0-117-generic arm64 VM from a cached image. Apple's Linux
Rosetta ran the static x86-64 ELF. This measures translated x86-64
userspace, without native x86 hardware. The Linux toolchain was Zig
0.17.1 targeting x86_64-linux-musl. Crucially, llvm-nm reports the
hypot symbol in libzigc.a, so this is **not** a glibc measurement.
The Rust object has exactly one undefined symbol, hypot. I repeated
the run with the committed linux_probe.c and its stdout directed to a
scratch disk. The complete 24,000,336-byte streams compared equal to
the two reconstructed K streams with cmp on both platforms.

To reproduce the streams, build in an empty output directory with
`o` set to this crate's oracle directory. Run the Linux binary on Linux.

```sh
rustc -O "$o/platform.rs" -o platform
./platform > mac.bin
./platform inputs > slopes.bin
rustc -O --target x86_64-unknown-linux-gnu -C panic=abort --crate-type=lib --emit=obj "$o/platform.rs" -o platform.o
zig build-exe -j2 -target x86_64-linux-musl -static -O ReleaseSmall "$o/linux_probe.c" platform.o -lc -femit-bin=probe
./probe > linux.bin
python3 "$o/rounding.py" .
cmp platforms.z "$o/platforms.z"
```

SHA-256 of mac.bin is `f41e733d5daf45839fc56137076eee3257d5a610202382468be4c772b2d66378`.
For linux.bin it is `61eaa69ea8df6f6db4caeb3756762ecdb51fccd78ea96a1de8e5192e6659b3a1`.
The zlib stream in `oracle/platforms.z` records *every* input by index,
one byte per pair. Divide by three and subtract one for the macOS
signed error in ulps. Take the remainder and subtract one for Linux.
The independent Python reference squares arbitrary-precision integers in
units of the smallest subnormal, takes an integer square root, then
compares against the exact squared midpoint.


### Rounding once and reproducing polygon behavior

[observed] The standalone [hypot](hypot.lsrk) keeps two u64 limbs for
four times the sum of squares in units of the larger input's squared
ulp. The hidden bit is absent for subnormals. A nonzero discarded
fraction breaks an apparent tie upward. When the exponent gap is at
least 28, the smaller operand contributes less than half an ulp of
the root. Otherwise, at most 54 bits need shifting. A binary search
compares the squared midpoints, doubling their spacing if the root
crosses into the next binade. An exact tie selects the even endpoint.
The search rounds once, including at zero, the normal boundary and
overflow. Infinity overrides a NaN. K canonicalizes other NaNs.

[observed] The [stream check](oracle/hypot_check.rs) ran sh_hypot on
all 3,000,042 recorded pairs. It matched both Rust results on all
2,627,987 agreements and the integer reference on all 372,055
disagreements. Applying the recorded signed errors to the K bits
reproduced both full SHA-256 digests. An additional 100,000 finite
binary64 pairs including close exponents and subnormals agreed with
[the independent integer calculation](oracle/rounding.py).
[Standalone vectors](hypot_vectors.lsrk) cover exact halfway cases,
extremes and the failing edge slopes. The base lane should take those
vectors with the standalone file.

[observed] macOS arm64 matched
`sqrt(round(smaller² + round(larger²)))` on every measured slope,
where the smaller square remains exact until the addition. A plain
`sqrt(s*s+1)` missed 73,635. On this host the shape path uses
[darwin.lsrk](darwin.lsrk) to reproduce the former rule in K for
bounded slopes. When the smaller input is the slope, integer limbs
allow a single nearest-even rounding of its square plus one. For
larger slopes the smaller input is exactly one. This explains why
substituting the correctly rounded helper directly into the macOS
polygon path would still fail some audit vectors. The portable
polygon path calls sh_hypot directly. I tested that path separately
on the three native arms and the 32 original Wasm fixture calls.
Other system libraries and unseen ties remain outside the claim.

[observed] The first freestanding Wasm link failed with
`undefined symbol: __multi3` for checked u64 products. Midpoint
products fit in 55 bits. Explicit shifts and bounded wrapping
multiplication removed that dependency. The first malformed-row test
kept a borrow through a later write and failed with
`[LSR1003] aliasing conflict on row`. Giving the short row its own
array removed that conflict. The clean archive built K without the
Rust workspace, using only committed K and the pinned tools.
