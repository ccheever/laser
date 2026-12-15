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
seven extra fixtures. Seeds 918273645 and 0x791bc2d3 supplement the
domain sweeps. The integration copy replaces both original files and
compares the test trees byte for byte with the pin before Cargo runs.
The adapter's capture branches are disabled there.

| Evidence | Observed result |
|---|---|
| Helper archive | 1,174 approved sites and 487 residual checks |
| Full archive with K guard tests | 1,074 approved sites and 481 residual checks on each target |
| Direct helper replay | 3,046 forwarded rows, 10,372 comparisons in 22 tests and Wasm |
| Full replay | 46,182 distinct calls across 27 operations, 2,322 batches plus one guard test, and Wasm |
| Native overlay | 65 grid and 181 block passed, four block tests ignored |

The two replays overlap. Their counts should stay separate. Both run
optimized native, ASan and UBSan native, and Pilot through laser test.
Node replays the same calls against release Wasm. The full trace includes
531 container constructions, 6,948 item constructions and 198 tree
requests or answers. See [evidence](evidence.json) for the individual
operation frequencies, hashes, host, toolchains and commands.
The block suite includes the named-placement edit test. Its ignored
cases cover hourly restart, generated edits, million-line clamping and
a release link map. The bounded-runs file requires macOS arm64 and
contributes no cases on this Linux host.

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

The helper suite seeds 45 changes. The full suite seeds 16 more,
including sibling order, error propagation, transfer and fitting.
The separate [sample](oracle/full/kmutate.tsv) tries four mutations
per production file, seed 1. Its one equivalent survivor is explained
in [mutation-survivors.tsv](mutation-survivors.tsv). After visiting 65
nodes the stack is necessarily empty. These samples are finite and
cannot prove full input coverage.

The first compiler rejected bare void calls. Using `let _=...` preserved the
edit-only constructor API. The reserved word `out` could not name an
edited parameter, so the code uses `draft`. Named parameters caught a
parent and child reversal before execution. The grid build still joins
the nested and edited records in the order in SOURCES.

## Timing and memory

The workloads and timing rule follow the lead's existing benchmark.
Each of 15 pairs alternates which implementation runs first. A third
Rust run measures noise. The checksums include geometry and job credit
in the solve. The interval uses the fourth and twelfth ordered relative
time changes. RSS is the median of three process high-water marks.
Both arms use optimized builds, the same API field readers, fixtures
and host. Other jobs shared the machine.

| Workload per sample | K time change | Interval | Rust control | Rust RSS | K RSS |
|---|---:|---:|---:|---:|---:|
| [524,288 alignments](oracle/alignment.csv) | +6.73% | +6.42 to +8.70% | −0.46% | 2,359,296 B | 2,359,296 B |
| [128 solves with 16 children](oracle/solve.csv) | +195.14% | +189.22 to +210.22% | −0.42% | 2,359,296 B | 2,359,296 B |

The solve includes full style projections, repeated temporary Rust
vector allocations, native calls and K work. The measurements do not
isolate their respective costs. The RSS granularity cannot resolve
small allocation differences. Both timings regress. Keep the shipping
Rust implementation in place. A later optimization pass should measure
reusable packing buffers and a single frame-level transfer.
