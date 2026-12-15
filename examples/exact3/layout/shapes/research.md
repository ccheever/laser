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
The compiler pin is `af0e038d40604495d1dd9d5f1d0fccee0baa4487`.
The coverage ledger uses the brief's 774-line convention, counting the
empty line after each final newline. The port has 764 shape library lines,
368 vendored layout-unit lines and 239 existing test lines in K. The
vector reader is test scaffolding. The library uses no Rust callbacks or
heap. It joins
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
operation. Keep sh_sort and the signed determinant here. The compiler
pin did not change on merge. Shapes share all their records in model.lsrk.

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
| Margins, invalid bands and empty batches | 11 |
| Large thin-band polygons, seed 92847 | 8,192 |
| Spills, extreme dimensions and saturated edges | 46 |
| Repeated crossings and both fills | 160 |
| Random singles and groups, seed 8272119 | 36,000 |
| Total | 44,457 |

[observed] All 88,914 edge values and all gap counts, order and raw
endpoints matched in each run. Each native run started with zero
capacity, checked canaries on both sides of each loan and retried 76,268
refusals. Node used 4,096 work words per call and checked the trailing
canary. All seven Rust tests passed. The previously ported seven tests plus two
extra tests passed on optimized native, ASan/UBSan with forced checks,
Pilot and both Wasm builds. All 41 [source mutations](oracle/mutations.py)
compiled with Lean and failed an execution assertion on Wasm. The extra
tests cover malformed payloads, retry and representability, determinant
cancellation, the 65th bit, large chords, intersection and saturation.

[observed] With the vendored unit file, Lean approved 363/434
library sites on each target. The 71 remaining runtime checks cover
30 arithmetic operations, 27 indices, eight call preconditions and six
subslices. Including standalone tests, 593/673 sites were approved and
80 remained checked. Verification assumes valid disjoint loans. The
proof does not establish numerical equivalence or native correctness.
The [evidence file](evidence.json) records the pins, commands and counts.
Detailed site reports are under `scratch/{library,shapes}-{native64,wasm32}.json`.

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

## One benchmark run under the revised rules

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
on larger nearly coincident polygons remain a risk. K computes the
bounded slope norm with split products and square root. The experiment
checks public rounded results and cannot guarantee identical intermediate
bits to platform hypot. Portable slice counts stop at u32. Keep the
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
