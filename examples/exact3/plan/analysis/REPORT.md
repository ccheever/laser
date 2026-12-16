# Exact plan analysis

All 11 source files (3,840 lines) are complete at rung 3. No files
remain at rungs 0, 1 or 2. There are no dedicated test files or rung 4
claims. No implementation blocker remains.

## Shared timer limit for semantics/difftest

The standalone K import in [shared/timer.lsrk](shared/timer.lsrk)
returns the same u32 limit of 4,096 as the production module and the
Rust values vector. [EXPORTS.md](EXPORTS.md) gives the stable signature.
The consumer retains the due counter. Its adoption belongs to the
semantics/difftest lane.

The focused rerun covered one import test, both values tests with all
352 committed vectors on Pilot and both native arms, and five Wasm
boundary checks in a scratch consumer. Both possible timer mutations
were refused. This publication leaves the analysis implementation and
coverage unchanged. The full crate figures below are from round 3.

## Round 3

The reviewer confirmed all rows. I added eleven K replay vectors and
seven permanent negative tests. The new vectors isolate two-input
sorting and deduplication and the ninth link of an AVL insertion.
The original corpus accepted both faults. Each now fails K-only replay.

The adapter check now changes completed K outputs and requires the
public answers to change. In a separate scratch copy tools::sends
called K and then substituted Rust's instruction scan. The integrated
check rejected it at bridge with "discarded K output in lib::sends:1".
The no-call control also failed in delivery::production. See
AUDIT-RESPONSE.md for the individual tests and their limits.

## What moved into K

delivery.rs (547 lines) was the last partial row. K now supplies the
development constructor and the authority predicate in Rust const
expressions as well as runtime calls. The adapter executes the actual
compiled K Wasm bodies in both contexts. The Rust-only const variant
and handwritten debug formatter were removed. Native K still owns receipt
parsing and admission. Production omits the development constructor.

The small interpreter implements only the straight-line i32 instructions
emitted for these two exports. A new compiler could require additional
instruction support. Node's direct execution matched 519 scalar checks
across the production and linked modules. Both injected Rust answers
failed the Wasm execution probes. The same adapter library passed the
const consumer, runtime replay and generated comparisons.

## Verification

All six vendored base files match 007 byte for byte. The check compares
contents with the latest published snapshot. The final run used an
archive of the staged source, coverage and published snapshots.
The before and after hashes matched for all 186 archived crate files.
The committed implementation, test sources, vectors and coverage match
that archive. Evidence, measurement tables and documentation were
refreshed after execution.

Linux x86-64 ran compiler 3214567e49a7c269f30b969994aa3e2fde1541a2,
rustc 1.100.1 (20ddd0171 2026-11-25) and Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The independent review reproduced
the preceding Linux receipt on macOS arm64 including Wasm. This revision
ran on Linux only.
The complete receipt is in evidence.json.

All 12 Lean builds passed and produced native and Wasm code. Across
these builds, 8,165 of 14,324 sites were approved with 6,159 residual
sites retaining runtime checks. Production had 1,904 of 3,346 sites approved and 1,442 residual.
The development link had 1,906 of 3,348 sites approved and 1,442 residual.
A separate build from K, vendor, order and join.py with RUST_TREE unset
produced identical joined source, native library and Wasm module.

The 34 Laser tests passed on Pilot, optimized native and native
ASan/UBSan. All 10,583 vectors passed on those arms and Wasm, including
10,529 answers or refusals and 54 expected panics. Production and
development Wasm replayed the same corpus under their respective authority
policies. All 93 hand-seeded faults failed their designated tests. Every
version 2 test report identified the requested path and completed entry.

| Suite | Cases | Panics included | Rejected faults |
|---|---:|---:|---:|
| check | 21 | 0 | 5 |
| delivery | 464 | 0 | 13 |
| device | 885 | 0 | 9 |
| page | 6,570 | 0 | 5 |
| project | 569 | 24 | 7 |
| reads | 46 | 3 | 7 |
| scans | 99 | 12 | 12 |
| surface | 134 | 6 | 13 |
| values | 352 | 6 | 10 |
| viewport | 1,443 | 3 | 11 |
| Production authority | — | — | 1 |

All 28 inline analysis tests and 9 exact-plan-kernel-helpers
tests passed unchanged through K. The 37 test names matched Cargo.
The dependent wake path and 53 native boundary and ROM comparisons
passed. The adapter reproduced 10 answer files and 6 panic files.
All 67 entries rejected a correct-answer bypass and an answer
independent of K's result. The separate capacity test checked final
growth to u32::MAX. Five grid cases matched stock in both crossed
combinations of overflow checking and debug assertions.

The release comparison ran 1,000,000 rounds for each listed entry in
AUDIT-RESPONSE.md with seed 5eed12345678, and checked all
1,112,064 Unicode scalars. No differences were observed.
The float comparison covered 4,108 values per parameter. NaN results
compare by class. Signed zeros and all other floats compare by bits.

The combined kmutate survey covered 27 local files, rejected 840 of 861
changes and had zero timeouts. On Update 7 the two new samples for
reader.lsrk and row_deps.lsrk rejected 76 of 80, all in the Pilot
stage. Four survivors also passed Wasm. The other 25 samples retain
their historical inputs and compiler pins. mutation-survivors.tsv explains the 21 equivalent
changes and two equivalent reviewer cases. The earlier entry probes reached
all 146 local K functions.

## Cost and scope

The eleven paired page-background samples gave medians of 1,238,239 ns
for Rust and 2,730,780 ns for K per million calls. Each returned 500,000
true answers. This scalar call allocates no heap storage. An earlier
paired process peaked at 1,536 KiB RSS. The comparison excludes plan
projection and adapter allocation.

The following release timings include the adapter and reflect the shared
host. Each workload also compared the returned values or errors.

    keys 2000 duplicate=false Rust 903.556µs K 4.697492ms
    keys 2000 duplicate=true Rust 847.973µs K 1.637469ms
    keys 8000 duplicate=false Rust 4.21658ms K 6.287028ms
    keys 8000 duplicate=true Rust 6.117274ms K 7.162944ms
    keys 32000 duplicate=false Rust 18.839503ms K 48.724919ms
    keys 32000 duplicate=true Rust 15.534591ms K 35.952243ms
    keys 64000 duplicate=false Rust 40.584218ms K 70.56783ms
    keys 64000 duplicate=true Rust 36.897623ms K 82.048416ms
    descending slots 1000 Rust 70.947µs K 915.164µs
    descending slots 2000 Rust 120.08µs K 456.495µs
    descending slots 4000 Rust 259.88µs K 966.691µs
    descending slots 8000 Rust 449.955µs K 2.050068ms
    descending slots 16000 Rust 1.043036ms K 4.830091ms

Large grids require host memory for the final Vec. The check tests page
transitions and distant offsets without allocating a multi-gigabyte result.
Packed input and work loans use u32 lengths. An entire encoded request
must fit one input loan. Internal plan links must be valid. See research.md for the remaining
representation costs and measurement limits.
