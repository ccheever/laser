# File-host integration

The core group has 9 paths with rung 3 evidence. Two are complete
source files, two are partial source files and five are replayed Rust
test files. The 11 other groups have 101 paths pending. Their
implementations and requests had not appeared in the coordinator's
branch through aa1a78cb3. The coordinator handles staffing. No status
of an unmerged lane can be inferred from this checkout.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 0 | 101 | 46,608 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 9 | 3,844 |
| 4 | 0 | 0 |
| Total | 110 | 50,452 |

The counts are physical Rust lines in files at the indicated rung.
Partial files are included at their full length. The lead's
coverage.csv and pending.csv account for each original path once.
GROUPS.tsv at f4712c07 established the twelve assignments. The schema
frozen in 2790c8c3 is unchanged. All 80 vendored files match their
upstream copies. The 13 additions at aa1a78cb3 left the joined
production source and schema byte-identical.

## What runs in K

K owns pacing and admission in src/debt.rs and the tear unit in
src/pool.rs. It also selects numbered file failures, computes tears,
replays the disk model, classifies names, accounts for work and
orders publication, reads, positioned writes, creation, metadata,
resizing and sync. The reader holds a u64 cursor and a single
previous effect. It crossed 4 GiB in a synthetic boundary test.
The largest real file tested directly was 1,048,583 bytes.

Two source files remain partial.

* In src/fault.rs, Rust keeps the callback, trace, test schedules and
  reference model. Reconstructing the K image from its history has
  quadratic cumulative cost. The current provider limits writes
  and truncation to 16 MiB.
* In src/native/names.rs, Rust still retains OS handles, paths,
  error text, event payloads, the simulated medium, lease and
  platform operations including allocation and read advice. Tests
  exercised macOS on arm64. Linux-specific effects remain unverified.

## Native evidence

The 18-source native join used Laser 2f0700f0, Exact3 fa6a2bcc and
rustc 1.100.1. Run ./check.sh from examples/exact3/store/file-host.
The results below are in evidence.json and core/evidence.json.
The full rerun at 61e3b747f reproduced both files byte for byte.
Rustfmt and the repository checks passed, including 22 budget tests
and 1,673 references.

* Lean approved 284 sites and left 194 runtime checks with zero
  counterexamples. All 36 records and 273 fields passed the import
  probe, including 72 argument and return calls across modules.
* The 652 tests replayed 39,178 observations on optimized native,
  ASan/UBSan with forced checks and Pilot. All 241 targeted changes
  failed at least one test. The separate independent sample on the
  revised reader rejected all 40 changes.
* The Rust file-host suite passed 1,007 tests with 117 ignored.
  The SQLite dependent passed 56 with seven ignored. All 1,187
  default names and outcomes matched stock. Running two hourly
  cases separately brought the total to 1,065 passes and 122 still
  ignored. The error explorer reported 5,459 failed operations and
  zero findings.
* The integrated probe matched 45 metadata and read observations and
  74 creation, resize, directory and sync observations. It compared
  37 real reads, one live identity, 87,381 exhaustive path spellings
  and one million generated path pairs.
* The omission check covered 28 K binding entries. Early returns
  changed 26 outcomes. The guard detected the absent calls to
  fh_draw_valid and fh_service_default even when the return values
  matched. Only the four named production files changed in the Rust
  overlay. The 514 remaining files and all 51 projected registry
  entries matched the pin.
* Eleven admission pairs ran 592,896 calls each. Median time was
  1,831,000 ns in Rust and 3,015,875 ns in K. The Rust repeat median
  was 1,833,458 ns. Peak process sizes were 2,260,992 and 2,244,608
  bytes respectively. This is a pacing benchmark on a shared host.
  See benchmark.json and ./check.sh bench.

## Portability and next integration

The native build works without a Rust checkout via ./check.sh build.
Read-only shared records can cross sibling function boundaries.
Mutable record arguments, arena parameters and shared private helpers
still need a common root. Pricing uses local K arithmetic because
u128 is unavailable. See the lane BLOCKERS.md for minimal cases.

The crate targets Unix. The extra ./check.sh wasm replay passed 543
tests on 39,071 observations at -O0. All 36 record probes also ran in
wasm32. The full build failed with `unknown type name 'LaserArena'`.
The 107 disk-model observations excluded from wasm.json stay in the
native tests. The optimized subset also failed with
`undefined symbol: __multi3` on a guarded product.

Identity and handles can start directly on core. Disk also needs
identity. PLAN.md gives the remaining ordering, including native
store and probe integration. Web groups A through F have sources.
Web directory H and native store K and the web-host debt include
still lack complete K providers. No completed whole-crate result
is claimed. The lead remains the sole writer of the frozen records.

## Earlier failed checks and recovery

The following excerpts preserve failures before the passing checks.
The lane's BLOCKERS.md and the crate's research.md give the reproductions,
input changes and limitations.

* The full workspace stopped with `failed to get ibex-bc` and
  `you are in the offline mode (--offline)`. A projected store workspace
  and one missing-package fetch for hashlink 0.12.3 and nix 0.31.4
  allowed offline locked runs.
* The first capture stopped with `FileNotFoundError: [Errno 2] No such file or directory: 'oracle/vectors.txt'`.
  The Rust answers are now committed and regenerated for comparison.
* Darwin rejected `ar: illegal option -- D` and
  `ld64.lld: error: could not load TAPI file` with `unknown architecture`
  for arm64e.x1-macos. The current compiler accepts the system archive tool. The driver selects the Apple linker.
  The first transitive adapter link gave `error[E0463]: can't find crate for fh_k`.
  Supplying the dependency search path resolved it.
* Earlier compiler probes reported `[LSR0203]` for a record argument across
  modules, `[LSR0101]` for u128, `[LSR0105]` for a mixed-width shift
  and `function 0 failed Lean cutpoint check` for a quotient used as
  a loop bound. A joined function root, local K pricing arithmetic,
  an explicit shift width and a named loop bound address them.
* The initial oversize, needless and unlimited mutations each returned
  `{"ok":true,"passed":20,"failed":0}`. The record_charge mutation
  returned `{"ok":true,"passed":22,"failed":0}`. The revised mutations
  and new seed, extent and refusal boundaries detect all four.
* Scalar probes found division by zero at (4294967295, 0) and
  (2147483647, 4294967295, 0). Positive denominator preconditions
  eliminated both. The extra counter-limit replay originally returned
  `{"ok":false,"passed":2,"failed":1}`. Explicit release rollover now
  agrees with Rust. Nine vectors and five mutations guard those edges.

* The isolated metadata check found a refused NotFound callback
  incorrectly treated as a missing file. The observed result was
  `Ok(())` instead of `Err(NotFound)`. K now separates observation
  failures from operating-system lookup results. Using separate Cargo
  targets also removed a synthetic observer test from the stock
  test binary. research.md records the failures and corrected counts.
