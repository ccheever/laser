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

## Current numerical contract

The second audit applies the revised [porting rule](../../PORTING.md).
Rust calls the host for binary64 hypot and sqrt. K must reproduce
libm 0.2.16 on every host. The [reference build](oracle/reference.py)
retains the pinned Rust crate for its seven unchanged tests and the
host measurements. In a second scratch package the only two Rust
source edits replace `slope.hypot(1.)` by `libm::hypot(slope, 1.)` and
the chord's square root by `libm::sqrt`. The build selects the exact
entry from Cargo.lock. No source in the Rust checkout is modified.

I copied [roots.lsrk](vendor/base/libm/roots.lsrk) and its license
unchanged from examples/exact3/base/libm at revision
`6d96044e3ce1a24b35e911c632df004d6bb6dd45`. The numbered 004
snapshot omits libm. Polygon tangents now use base_hypot and both
square roots in geometry use base_sqrt. There is a single join for
all hosts and targets. I withdrew the earlier recommendation to
adopt the lane's correctly rounded helper. The last bit of an exact
rounding can differ from libm's split-square evaluation.

### Regression history

The original split-product approximation differed from macOS on
six polygons. I previously matched that library on arm64 and used
a correctly rounded norm elsewhere. On the second audit's **libm**
answers, I replayed all [eight inputs](oracle/polygons.jsonl)
individually before changing the implementation. The old portable
Wasm assertions gave actual/expected endpoints 54524/54525,
5582/5581, 11207/11208, 2208/2209 and 11424/11425 in cases
2, 3, 4, 7 and 8. The old Darwin Wasm gave 221/220, 5582/5581,
11207/11208, 4085/4084 and 15471/15470 in cases 1, 3, 4, 5 and 6.
Cases 7 and 8 use whole pixels. All eight are now compared directly
during harvest and on every replay arm.

### Host measurements

Each direct math row compares K against the pinned libm crate, including
finite values, both signed zeros and infinities by bits. NaNs compare
by class. The separate platform columns below count disagreements
between **Rust(libm) and Rust(platform)**. The local numbers come from
[the math driver](oracle/hypot_check.rs) and the unmodified platform
package. No archived answer stream substitutes for a runtime call.

| macOS arm64, Rust 1.100.1 | Inputs | Platform differences | Maximum |
|---|---:|---:|---:|
| hypot on audit edges, both signs | 50 | 10 | 1 ulp |
| hypot on the previous seeded slopes | 3,000,000 | 106,756 | 1 ulp |
| hypot on rational slopes with small coordinates | 3,000,000 | 134,527 | 1 ulp |
| hypot on arbitrary finite magnitudes against one | 3,000,000 | 655 | 1 ulp |
| hypot on general pairs including exceptions | 100,048 | 354 | 1 ulp |
| sqrt on magnitudes and exceptions | 3,000,008 | 0 | 0 ulp |
| Replay bands | 44,472 | 5 | 1 raw unit |
| Targeted polygons with translated origin | 3,000,000 | 0 | 0 raw units |
| Targeted polygons near zero | 3,000,000 | 5,083 | 1 raw unit |

The [targeted generator](oracle/pyth.rs) uses seed 12 and
Pythagorean slopes with commensurate margins. Repeating the same
triangles with zero inline translation makes endpoint rounding much
more visible. A large positive origin can absorb low-order differences
before the final floor or ceiling. No edge query differed.

The independent reviewer measured **Linux x86-64 glibc 2.39** on
Linux 6.8.0-149, rustc 1.100.1, in Round 2 of the lane audit. The
reviewer's three million rational slopes gave 400,355 libm-versus-host
hypot differences of one ulp. The reviewer's three million Pythagorean
bands gave **568** libm-versus-host differences of one raw unit.
The **24** in the steering note is the reviewer's other comparison,
the removed portable K against the same host on that family. The
old portable K differed from libm on 548 of those bands and two
of 231,168 whole-pixel triangles. Substituting base_hypot in the
reviewer's scratch copy removed every libm difference on both families
and nine million slopes. The original Linux generator was outside
this checkout. These figures are attributed measurements on different
inputs. I did not run glibc locally. The earlier Linux Rosetta run
linked Zig libc and is excluded from current evidence. The reviewer
reported no separate Linux sqrt count. A run on Linux now measures
both functions directly with the same driver as macOS.

## Ownership and checks

The four rows count 595 source lines and 175 replayed test lines.
The crate keeps one definition per record in model.lsrk. Compiler update 3
supports record arguments across files. ShEdge and ShCorners still
use f64 fields, so the build continues to join the K sources.
The merged layout-unit snapshot at
`daff9eff81aeaf8ef3e2a581964187be2f3c0634` supplies lu_raw and
LU_SCALE. The [earlier trial](../../../shape_exclusions/exclusions.lsrk)
supplied the lattice chord, arc search, corner normalization, run scan,
edge selectors and gap logic. The determinant uses unsigned magnitudes
and a carry above bit 63. The base order helpers create a separate
permutation, so this library retains its in-place heap sort.

K reserves scratch from both ends and releases the polygon region
on return. Gaps overwrite consumed exclusions. The host supplies
disjoint backing storage and retries a whole query on capacity refusal.
Both public queries certify no allocation. Lean approved 376/449 library
sites with 73 runtime checks, and 557/631 including tests, leaving 74.
Those counts match on native64 and Wasm32. They establish neither
numerical equality nor termination.

The [evidence file](evidence.json) contains the toolchain identities,
measured retries and checks. The [mutation account](AUDIT-RESPONSE.md)
distinguishes the 76 regression edits from the 360 kmutate probes.
The private midpoint test takes endpoints −1 and the binary64 successor
of 1. The sum-first edit gives 2^-53 instead of zero. Equality within
a tie uses stable insertion in K. Rust leaves its unstable sort order
unspecified. Large coincident groups beyond the checked inputs remain
a risk. Portable slice counts stop at u32.

In Round 2 the full gate ran in a fresh clone of f7c812ac2 from outside the work
tree. With the K sources unchanged, I repeated both Wasm replays after
strengthening the empty-query assertion. All 44,469 bands and 88,938
edges passed with 76,290 retries in each mode. The final K-only archive
test also exercised the revised temporary-directory fallback. I then
regenerated evidence after promoting the polygon row. That rung was
the sole difference from the clone's JSON.

In Round 3 the full gate ran on compiler `2f0700f0` with fresh caches.
The library digest stayed the same. The three new horizontal cases
brought each native and Wasm replay to 44,472 bands, 88,944 edges and
76,293 capacity retries in both modes. All 15 private tests passed.
The crossing test added three Lean approvals and no runtime checks.
A separate K-only run passed with both Rust tree variables unset.

The [adapter workspace](oracle/adapter/workspace.py) removes all shape
implementation modules. K supplies both queries and constructor defaults.
The seven shape tests made seven constructor calls, 27 band calls
and five edge calls. The layout-block
test dependency passed 192 tests with 21 upstream ignores. Its three
band calls came from one test and there were no dependent edge calls.
These integration counts are narrower than the numerical replay.

### Build and verification notes

The independent Linux run of the former script failed with
`E0463: can't find crate for exact_layout_shapes`. The pinned Cargo
places archives in per-package build directories. Taking each filename
from Cargo JSON eliminated all assumptions about that layout.
The old archive gate failed with `git ls-files failed`. An actual
clone now runs the repository check. An export records that the Git
check was skipped. The K-only archive build was also exercised with
no Rust tree or preselected build directories. The first macOS
mktemp fallback ignored TMPDIR and placed an output directory in the
system temporary area. I moved it into scratch, switched to Python
temporary-directory creation and verified that the K-only rerun wrote
beneath TMPDIR.

I stopped a preliminary clone run during vector generation after adding
the last private guards. Its log ends with `Terminated: 15` and a
broken pipe from the interrupted child. The replacement run started
in a new clone with fresh caches. In a supplemental mutation probe
I initially changed the first OR of the empty-mask condition, which
produced `wasm32 Lean certify gate failed (553/628 sites Lean-certified)`.
That edit removes the division guard. The surviving second OR keeps
the guard and is covered by the empty-row reasoning in the ledger.

The original setup let npm perform an automatic version lookup
(`http fetch GET 200 https://registry.npmjs.org/npm 221ms`), outside
the lane's offline rule. No package was installed. The current recipe
forces offline mode and disables the update notifier.

## Current single-pair benchmark

A fresh `./check.sh bench` reported 354,038,000 ns and 2,375,680
peak resident bytes for Rust(libm), and 401,394,000 ns and 2,064,384
bytes for K. Both checksums were 14357236337838931592. The mixed loop
does 4,096 sweeps of 16 bands and edge queries. K took longer during
this pair on a shared machine. A single comparison gives no reliable
performance ranking.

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
on larger nearly coincident polygons remain a risk.
