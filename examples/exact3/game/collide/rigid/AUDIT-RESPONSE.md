# Response to the independent rigid source audit

## Second audit, finding 1. Vendored base and snapshot verification

The second audit confirmed the six earlier fixes and the 19 rung 3
[coverage rows](coverage.csv). Its only finding was a stale radix
helper exported by the generated ABI and a missing snapshot comparison.

Commit 40a595b33 added the failing `+123` case to the [native ABI
driver](oracle/example.rs) and [K guards](oracle/guards.lsrk). The
old library returned 65536. Rust's `u32::from_str_radix` returned 291.
Commit 1446aced8 copied checksum and radix unchanged from
[base 006](../../../base/snapshot/006/INDEX.md) and updated [modules](modules).
The normal parser now returns 291. The new strict parser requires
four digits. The guards check the strict and short-input cases too.
A [seeded mutation](oracle/mutations.tsv) restores the old behavior.

Every [check.sh](check.sh) mode runs [the snapshot check](oracle/snapshots.py)
before building. It compares the joined file set to the vendor directory,
prints the newest matching snapshot for each file, rejects a stale or
unpublished copy, and verifies [the pinned hashes](oracle/base.sha256).
Standalone copies without the snapshot tree check the hashes alone.
[Scratch probes](research.md#second-independent-audit) confirmed that
a stale file and one-byte edits fail. Both files matched 006 in the
clean checkout. Regenerated rigid vectors and traces stayed identical.

## First audit

The first audit refuted four rows. Commit 2799b0bcf marked them partial.
Commit fe8dd5511 added the failing cases before the K changes. The
implementation and further regression checks are in 6a1d1acbe and
826aab8cf. [Coverage](coverage.csv) now lists ten complete sources,
two complete examples and seven replayed tests and fixtures at rung 3.

## F1. Bounds with a NaN first vertex

**Reproduced.** With the nonfinite-level fault enabled, heights
`[NaN, 2, 4, 3]` gave Y bounds `[NaN, NaN]` on the old adapter. The
unmodified Rust crate returned `[2, 4]`.

**Change and check.** [part.lsrk](part.lsrk) now uses the binary32
minimum and maximum helpers in [lib.lsrk](lib.lsrk). A numeric operand
replaces a NaN accumulator. Numeric ties keep the first word, including
its zero sign. The `nan_vertex_bounds` test in [refusals.rs](oracle/refusals.rs)
moves the NaN through all four corners. Operation 21 in the
[K replay](oracle/state.lsrk) also covers all NaNs, infinities and zeros.
The development [Rust driver](oracle/levels.rs) supplies the expected
results because release Rust disables the fault.

A follow-up test found that the old adapter classified a copy of geometry
containing a NaN vertex as `Adjacency`. Rust returns `Shape`. Geometry
equality, revision change detection and movement now compare vertex
coordinates numerically. Change detection includes ghost points.
Patch and feature words retain their integer comparisons.

## F2. A saved NaN height span

**Reproduced.** `decoded_nan_span` builds a valid receipt, replaces its
two span words at byte offsets 56 and 60, decodes it, writes 5 at the
origin and revises. The old adapter kept two NaNs. Rust returned
`[5, 5]`.

**Change and check.** [rg_accept](revision.lsrk) uses the same extrema
helpers as bounds. Operation 22 compares both span endpoints with Rust,
including cases with only one bad endpoint and a new NaN. The public
test checks that the decoded span starts as two NaNs and the revision
reuses the receipt. NaN outputs compare by class. All other floating
outputs compare by bits.

## F3. Extreme dyadic exponents

**Reproduced.** With both mantissas equal to one, exponents
`(1500000000, -1500000000)` and `(2147483647, 0)` both returned ABI
status 2 in the old library. Calling the original Rust order method
gave `Greater` for both.

**Change and check.** [rg_order](exact.lsrk) widens the exponent and
mantissa width before addition and subtraction. Equal highest bits
bound the remaining alignment shift to 127 places. The narrowing check
also widens its top-bit expression. Operation 17 gets the original
Rust results from [private.rs](oracle/private.rs), including negative
mantissas, equal highest bits and the signed exponent endpoints. Both
direct native ABI probes now report `rc=0 ok=1 ord=2`.

## F4. Disjoint range listing

**Reproduced.** The old implementation scanned every range for each
output cell. On this machine a development run of the new 5,000-singleton
test took 37.18 ms with the old adapter and 1.68 ms with Rust.

**Change and check.** [cells.lsrk](cells.lsrk) sorts start events,
reuses consumed slots for active indices, and merges the active Y spans
once per interval of unchanged membership. It resumes inside a span
after a callback batch fills. For n disjoint singletons this costs
O(n log n) time and O(n) scratch. [The K tests](oracle/guards.lsrk)
vary batch sizes, range order, empty ranges, duplicates, touching and
separated spans, both signed extremes and the unmerged fault.

`disjoint_ranges` populates every cell at `[2*i, 0]`, checks the complete
sequence of emitted keys and the visit charge, and times five lists per
size. The table gives medians in milliseconds from the clean run.

| Ranges | Rust (ms) | K adapter (ms) | K/Rust |
|---:|---:|---:|---:|
| 1,250 | 0.421 | 0.521 | 1.24 |
| 2,500 | 0.860 | 0.947 | 1.10 |
| 5,000 | 1.591 | 2.012 | 1.26 |

The measurements include callbacks and geometry. They are descriptive
on a shared macOS arm64 host. The reviewer's Linux measurements used a
different machine. The [count benchmark](oracle/bench.txt) measures a
separate operation.

## F5. Compiler identity and portability

[check.py](oracle/check.py) runs `printenv K_PIN`, falling back to
`printenv LASER_PIN` when the primary variable is unset. It also records
the compiler binary hash, joined source hash and `rustc --version`.
The fresh archive used the primary pin without a rollout file. A second
build used only the fallback pin with the Rust tree unset. It emitted a
native library and import-free wasm. Node returned `0x40daebf9e7dd8a75`.
[artifacts.py](oracle/artifacts.py) reads library paths from Cargo's
compiler-artifact JSON for the selected build. The full runner requires
wasm-ld and exercises wasm on both hosts. This lane reran it on macOS
arm64. The second audit also ran on macOS arm64.

## F6. Host-derived counts

[integrate.py](oracle/integrate.py) runs both original packages on this
host, then runs their tests against the K adapter. It compares sorted
passing test names by package and profile, checks each result against
the test runner's own summary and rejects ignored tests. [capture.py](oracle/capture.py)
does the same for the additional probes. Coverage is checked against
the actual source tree and physical newline counts. Automatic mutation
totals are checked against the number of sites kmutate reports.

## What executes in K

[skip.py](oracle/skip.py) builds a separate copy of the adapter. Each
probe suppresses one binding, returns success with the default result
and leaves output slots untouched. The positive controls must pass.
Every bypass must be observed and cause a failed test. The ordinary
integration runs use the compiler's unchanged bindings.

The adapter retains the game's binary Data derives for Grid, Heights,
HeightReceipt, Patch, SourceMotion, TileEdits and TileReceipt. Core and
tiles supply storage and the save codec. There is no serde derive,
handwritten parser or decoder in the rigid sources, so the parser
generator rule has no entry point here. This port claims no K save
codec. See [ownership](README.md#interface-and-ownership).

## Verification

I extracted the crate and base snapshots from commit 1446aced8
with `git archive` and ran
`./check.sh wide` from that copy with fresh Cargo and Laser directories.
The checkout comparison was empty. The [command record](evidence.json)
identifies compiler `2f0700f0c59dbe568fb89bcc0548a577065dcede` and
`rustc 1.100.1 (20ddd0171 2026-11-25)`.

* Lean approved 1,698 of 2,667 sites per target. Both native64 and
  wasm32 kept 969 runtime checks.
* All 107 cases matched across 65,841 trace records. Each library passed
  9 additional public probes.
* 3,922 vectors in 63 groups and the private guards passed optimized native,
  ASan/UBSan, Pilot and wasm. The separate entry check reached all
  140 local K functions. All 41 binding bypasses caused failures.
* Rust and K passed matching suites of 116 rigid tests in development
  and 59 in release, plus 2 dependent checks in each profile.
* The first reviewer caught ten seeded faults and the second caught eight.
  The new run rejected all 52 hand-seeded changes. The 40-site sample
  across 17 files yielded 616 automatic changes, 608 refusals and
  8 [documented equivalents](mutation-survivors.tsv), with no timeouts.
  The record-only types file had no mutation sites. Automatic refusals
  include build failures. The registry retains explanations from earlier
  samples as well.
