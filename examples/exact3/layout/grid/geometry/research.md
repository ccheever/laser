# Grid geometry experiment

## Scope and ownership

The assignment covers style.rs and geometry.rs. The lead had landed a
second implementation while this lane was paused. The merge kept its
production routines, frozen record layout, direct helper replay and
interfaces for the other groups. The lane connected the full capture
and integration harness to those routines. The shared vendor directory
supplies unchanged layout unit, API core, length and scroll functions.
The earlier locally written length evaluator has been retired. No
external crate, platform math function or new vendor copy was needed.

The frame holds the slots referenced by GdBoxGeometry and GdItemGeometry.
K computes both axes in local drafts. Errors carry the first diagnostic,
and a refusal leaves the caller's slots untouched. The full harness
tests sentinel values on invalid preferred lengths and margins. Floating
point payloads cross the ABI as words. The scratch API exposes the
ratio bits, authored decimal words and borrowed calculation table
without converting them through a second floating point format.

The original tree proxy records the order of requested styles. The K
walk accepts breadth-first tables for the joined caller and visit-order
prefixes for a live tree. In the latter mode a request identifies a
parent visit and an ordinal. The adapter fetches that child, adds one
38-word record and any row-track tags, and reenters K. Each accepted
child consumes one of 64 credits when its sibling list is reserved.
K uses fixed arrays for 65 pending visits, levels and parent flags.
The root can finish without reading a child. Natural sizing borrows
layout API facts including length resolution without a basis, basis
dependency bits and leaf finality. These are supplied by the Rust
layout API for live tree records. The remaining style operations use
the vendored K length evaluator. The Rust adapter converts enum tags,
packs buffers and reconstructs owned Rust return values for its callers.

The live protocol trades bounded repeated work for a small interface.
It can replay prefixes of lengths 1 through 65. It projects more fields
per visited node than a short-circuiting Rust expression may read.
Only child request order, remaining credit in direct probes, and
results are compared. Arbitrary side effects in field getters are
outside this evidence. No fragment or host capability crosses this ABI.

## Correctness

The pinned Rust source stays untouched. A separate capture copy renames
both original files, adds field access for private constructor results
and records distinct little-endian calls. The reference ran all 65 grid
tests including ignored cases. The capture ran the same 65 tests and
fourteen extra fixtures. Seeds 918273645 and 0x791bc2d3 supplement the
domain sweeps. The integration copy replaces both original files and
compares the test trees byte for byte with the pin before Cargo runs.
The adapter's capture branches are disabled there.

| Evidence | Observed result |
|---|---|
| Helper archive | 1,203 approved sites and 514 residual checks |
| Full archive with K guard tests | 1,185 approved sites and 508 residual checks on each target |
| Direct helper replay | 3,058 forwarded rows, 10,384 comparisons and a missing-root guard in 23 tests, plus Wasm replay |
| Full replay | 46,454 distinct calls across 27 operations, 2,336 batches plus one guard test, and Wasm |
| Native overlay | 65 grid and 181 block passed, four block tests ignored |

Operation 10 includes 32 release inputs from the Rust point helper
with the check flag cleared. For the new boundaries, the checked
capture returns eight additional panic replies while the release
helper returns packed coordinates. Twelve new item calls isolate
the clamp after block-to-inline transfer. Both NaN bounds return
NanInput and both succeed when the measure pass skips transfer.

The two replays overlap. Their counts should stay separate. Both run
optimized native, ASan and UBSan native, and Pilot through laser test.
Node replays the same calls against release Wasm. The full trace includes
584 container calls, 6,993 item calls and 212 tree
requests or answers. See [evidence](evidence.json) for the individual
operation frequencies, hashes, host, toolchains and commands.
The block suite includes the named-placement edit test. Its ignored
cases cover hourly restart, generated edits, million-line clamping and
a release link map. The bounded-runs file requires macOS arm64 and
contributes no cases on this Linux host.

## Audit checks

The reference, capture and integration builds use separate Cargo target
directories. Capture checks each fixture name in the Cargo output.
An earlier experiment reused an old binary and reported 72 passes,
omitting the new cases. A clean archive also exposed a ThinLTO mismatch.
Both Cargo and direct rustc now link native objects in release mode.
The check uses output paths under CARGO_TARGET_DIR. It compares both
committed vector sets with new captures before accepting them.

The old undefined helpers in SILENT-FINDINGS are covered by
`gd_nonzero_defaults`. It checks both safe bits, the maximum offer,
both absent fixed sizes and distinct nonzero content alignments.
The constructors use the declared default space and conversion
functions. The K ABI uses gd_flag. No K floating-point arithmetic
depends on untyped literals.

Of the distinct calls, 69 expect a panic. The projection preserves
missing calculation IDs until K actually reaches a lookup. This
matters for baseline selection, early tree hints, auto-repeat, row
tracks, stretch and competing diagnostics on different sides.
Tree records carry separate states for a missing leaf source and
a source that can still change its natural height. The harness tests
the width of an input count at u32::MAX and at the next value without
allocating either buffer. Captured replay batches have fixed scratch
sizes chosen for the corpus. The runtime adapter takes borrowed input
slices with checked lengths.

After the stock suites, a test-only binding looks up every fixture
input in the fresh Rust capture. It compares all native answers and
records the operation only after entering the native library. Each
of 27 shortcut runs returns the correct answer for one operation
without entering K. The missing call mask must identify precisely
that operation. Separately, the K replay compares full LaBoxStyle
entry points with the projected results on 838 valid calls.

## Faults and friction

The first draft missed a comparison clamp operand, a normal-inline
minimum transfer and the second minimum-length track operand. The
fixtures now exercise an asymmetric clamp, min and max transfers,
negative zero and independent track operands. A private helper seed
became ambiguous after the new join. Qualifying its original empty
calculation table repaired the test selector.

The first sample found a gap for sideways stretch at saturation, the
invalid tree view guard and publication of a failed draft. The last
two are invisible to valid Rust inputs. The new vectors use opposite
signed margins at MAX minus ten raw units. K tests use invalid depths,
credits and row shapes and inspect draft fields after failure. The
first rerun of an intentionally corrupted intrinsic switch stopped at
`Error: geometry guard 7`. The runner now reports that guard and
still requires a vector mismatch for each targeted mutation.

The helper suite seeds 45 changes. The full suite seeds 23 more,
including sibling order, error propagation, transfer and fitting.
The separate [sample](oracle/full/kmutate.tsv) tries 40 mutations
per production file, seed 1. Its runner rebuilds from the mutated
directory with the grid schema and vendored K files borrowed from the
parent. The current runner exercises both vector sets on Wasm.
The direct helpers catch changes to precomputed cyclic basis flags
which the full vectors alone missed. The additional tree cases
isolate nonzero roots, dependency flags, gap and text gates, missing
minimum lengths, and the difference between wrapped rows and columns.
Of 280 seeds, 273 failed and seven were equivalent. None timed out
in the retained sample. The seven changes are listed individually in
[mutation-survivors.tsv](mutation-survivors.tsv). These finite samples
cannot prove full input coverage.

The first compiler rejected bare void calls. Using `let _=...` preserved the
edit-only constructor API. The reserved word `out` could not name an
edited parameter, so the code uses `draft`. Named parameters caught a
parent and child reversal before execution. The grid build still joins
the nested and edited records in the order in SOURCES.

The merge retains the lead’s additional missing-root regression.
It passes a one-node table with root index one and seven remaining
child credits. The walk must return false without spending any credits.

## Timing and memory

The table below records this lane's Linux run at 7fce24244. Its
two CSV files are available at that revision. The current files in
`oracle/` are the lead's macOS measurements, including the two new
tree workloads, reported in the [grid study](../research.md#paired-measurements-after-both-handoffs).
The workloads and timing rule follow the lead's existing benchmark.
Each of 15 pairs alternates which implementation runs first. A third
Rust run measures noise. The checksums include geometry and job credit
in the solve. The interval uses the fourth and twelfth ordered relative
time changes. RSS is the median of three process high-water marks.
Both arms use optimized builds, the same API field readers, fixtures
and host. Both Cargo and rustc used release optimization without
ThinLTO. This differs from the earlier ThinLTO run. Other jobs shared
the machine.

| Workload per sample | K time change | Interval | Rust control | Rust RSS | K RSS |
|---|---:|---:|---:|---:|---:|
| 524,288 alignments | +108.16% | +99.08 to +135.18% | −1.31% | 2,359,296 B | 2,359,296 B |
| 128 solves with 16 children | +188.08% | +182.45 to +210.52% | +0.77% | 2,359,296 B | 2,359,296 B |

On the merged Linux checkout, both benchmark commands produced
15 pairs per workload. The checksums for alignment, solve, default
tree hints and forced unproven hints matched the corresponding
committed CSVs. Absolute timing and memory vary between hosts.

The solve includes full style projections, repeated temporary Rust
vector allocations, native calls and K work. The measurements do not
isolate their respective costs. The RSS granularity cannot resolve
small allocation differences. Both timings regress. Keep the shipping
Rust implementation in place. A later optimization pass should measure
reusable packing buffers and a single frame-level transfer.
