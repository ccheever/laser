# Shape port study

[observed] The first circle slice passed one three-arm K test and six
comparisons with Rust. Replacing the radius with zero failed the test
(`"passed":0,"failed":1`). Lean approved 82/83 sites including tests.
The local `unit.lsrk` represents the subset of exact-layout-unit needed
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

## Measurement plan

[inferred] After full correctness checks, compare a mixed batch of all
five shapes over consecutive bands. Include both queries and consume
every output with a checksum. Use optimized builds, prebuilt inputs,
one dropped warmup, rotating Rust, K and duplicate Rust control runs,
paired elapsed times and process peak resident memory. Report median
paired change and range. Keep shipping Rust regardless of this local trial.

[observed] With four projectors, the edge selector and the in-place
heap sort, five fixture tests passed. The first mask build reported
`Lean certify gate failed on shapes (33 residual site(s)): sh_mask failed certify no_trap`.
The capacity response has two disjoint fields. Packing them with OR
and a guarded increment preserved the claim (355/386 sites approved
overall, 31 retained). K requires a binding even for a unit call
(`K line 492: use an explicit return, binding or assignment`).

[observed] K now computes polygon slabs, both fill rules and the
tangent candidates. All seven fixture tests passed. All 44,441 bands
and 88,882 edge queries agreed with unmodified Rust natively and on
Wasm, including 8,192 extreme thin-band polygons. The native driver
also retried 76,206 short loans with canaries. Lean approved 506/577
sites including the seven tests. The exact ordered endpoints matter
because a proof of safe indexing alone cannot detect a wrong winding.

## Final ownership and checks

[observed] The source pin is the one in [PORTING.md](../../PORTING.md).
The compiler pin is `af0e038d40604495d1dd9d5f1d0fccee0baa4487`.
The coverage ledger uses the brief's 774-line convention, counting the
empty line after each final newline. The port has 765 K library lines and
239 K test lines. The library uses no Rust callbacks or heap. It joins
the sources in [check.sh](oracle/check.sh) to share the row, corner and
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
refusals. Node replayed successful capacities and checked the trailing
canary. All seven Rust tests passed. The seven ported tests plus two
extra tests passed on optimized native, ASan/UBSan with forced checks,
Pilot and both Wasm builds. All 41 [source mutations](oracle/mutations.py)
compiled with Lean and failed an execution assertion on Wasm. The extra
tests cover malformed payloads, retry and representability, determinant
cancellation, the 65th bit, large chords, intersection and saturation.

[observed] Lean approved 307/369 library sites per target. Runtime checks
remain for 30 arithmetic operations, 26 indices and six subslice
operations. Including tests, 537/608 sites were approved, leaving 71.
The verifier's repair queue is distinct from the Lean verdict. Full
reasons are in `scratch/{library,shapes}-{native64,wasm32}.json` under
`lean_residuals`. Verification assumes valid disjoint loans, and does
not establish the numerical answers or native code correctness.

[observed] The repository gate passed all four groups, including 22/22
caps tests. The first invocation let npm perform its automatic version
lookup (`http fetch GET 200 https://registry.npmjs.org/npm 221ms`),
outside the lane's offline rule. No package was installed. The documented
recipe forces offline mode and disables the update notifier.

## Mixed-query baseline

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
footprint bytes from [measure.py](oracle/measure.py).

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
mixed workload on a shared machine. There is no downstream integration
measurement or tuned Rust control here. K inserts active edges in
midpoint order. Rust uses unstable sorting, so arbitrary equal-key orders
on larger nearly coincident polygons remain a risk. K computes the
bounded slope norm with split products and square root. The experiment
checks public rounded results and cannot guarantee identical intermediate
bits to platform hypot. Portable slice counts stop at u32. Keep the
shipping implementation in place.
