# File-host integration

Twelve launch groups partition all 110 files. The lead owns core and
the common records. GROUPS.tsv was committed at f4712c07. No other
file-host group had landed through 9a723f226. The shared import probe
passed 36 records and all 273 fields. All 67 dependency files match
their providers. The new compiler accepts the system archive tool.

## Current build

The 18-source release build on compiler 2f0700f0 verified with
284 approved sites, 194 residual sites and zero counterexamples.
All 652 K tests passed on 39,178 observations. The new reader
crosses 4 GiB in a synthetic boundary case. It uses one frame and
a u64 cursor in the native adapter. The separate path check matched
one million pairs and 87,381 exhaustive spellings. The focused
omission audit caught 28 skipped K calls. The call marker alone
detected two of them. The combined rerun on this compiler is in
progress. The Unix library builds natively. The additional full
wasm32 attempt failed with unknown type name LaserArena.

The committed 17-source check on 2f0700f0 passed 651 tests on 39,178
observations, rejected all 226 targeted changes, passed 1,065 Rust
cases and reported zero findings with 5,459 injected faults. The
additional wasm32 check runs 543 tests on 39,071 rows without the
numbered disk model. It requires -O0. The release build also failed
to link the guarded wide multiplication in service pricing.

The 15- and 16-source checks matched all 1,187 default Rust outcomes
and passed both additional cases. The 16-source run spanned the
compiler change. The prior observer mismatch on NotFound now passes
the isolated 45-case check. The 74 file and directory observations
also agree between stock and adapter. Earlier results below reflect
the older provider before the K read adapter was introduced.

## Historical 14-source check on 378c10b8

The reference is fa6a2bcc with rustc 1.100.1 (20ddd0171 2026-11-25). The core
join has zero counterexamples and 223 approved and 181 residual sites.
38,035 rows passed 634 tests on optimized native, forced checks
under ASan/UBSan and Pilot. Each of 184 targeted changes failed a test.

The adapter matched staging names and parents on 87,381 raw Unix paths against the Rust
standard library. It passed 1,007 file-host cases and 56 SQLite cases. The
default suites ignored 117 and 7 respectively. The hourly service
case and hourly error explorer also passed. The explorer injected
5,459 failed operations with 0 findings. This brings the
total to 1,065 passed and 122 still ignored. All 1,187 default outcomes
match the stock test names and verdicts. Only four files differ in
the overlaid store sources. The dependent and both suites are unchanged.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 0 | 101 | 46,608 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 9 | 3,844 |
| 4 | 0 | 0 |

Two source files are complete. The fault and native names files are
partial, with only the methods listed in the README covered. Five
Rust test files were replayed. These results cover core alone.
The numbered file model now returns K answers and checks every reply
against Rust. Remaining work includes name event payloads, observer storage,
instrumented medium, host effects and the eleven other groups. See
BLOCKERS.md for compiler restrictions and research.md for failed probes.
The previous timing and coverage below describe an earlier checkout.

## Earlier pacing checkpoint

Group A reached rung 3. The whole crate has not reached rung 3.
K owns request measurement, record and extent accounting, admission
and refusal, the tear unit, fractional worker charges, waits, jumps,
slices and service snapshots. The consuming Rust handle, disk, native
volume, host effects and probes remain outside this integration.

Exact3 is pinned to fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
Laser is dc92ac9bdf9c69cb80b57c2959c232341494323a. The branch is
lane/store-file-host-lead. The lead froze types at 2790c8c3 and
committed the ownership plan at 9a790044, the public API at 50399e91
and the first differential at a004b12b. The first integration was
1edc9ac8. Refreshes 8e24ba29 and 162a8c57 brought the provider copies
through a4758abd. The subsequent audit covers runtime initialization, snapshots
and rollover.

## Coverage

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 107 | 49,775 | Untouched, groups B–L |
| 1 | 0 | 0 | |
| 2 | 0 | 0 | |
| 3 | 3 | 677 | Complete src/debt.rs and src/pool.rs, replayed src/service_tests.rs |
| 4 | 0 | 0 | |
| Total | 110 | 50,452 | |

Every Rust path matches the brief once in coverage.csv and once in
PLAN.md. The schema hash still matches the initial freeze. All 55 K
files from API, files, faults, reader, SQLite and web match their
providers byte for byte. Scaffolding and vendored code receive no credit.

## Results

From examples/exact3/store/file-host, run ./check.sh build, ./check.sh
and ./check.sh bench. README.md gives the environment. The machine used
macOS on arm64. The crate's cfg(unix) backend has no wasm32 target.

* K built without the Rust tree. Lean approved 62 of 108 sites, verified
  13 of 23 functions and produced zero counterexamples. The 46 residual
  checks stay active.
* The observer ran all five service tests. The order-preserving trace
  includes 33,147 calls. With 1,118 additional rows, 34,265 comparisons
  passed under native-o3, native-asan-ubsan and Pilot in 281 tests.
  All 60 seeded K mutations failed a check.
* The unmodified default tests passed through the adapter with 1,007
  file-host passes and 117 ignored, plus 56 passes and seven ignored
  for the SQLite dependent. The separately run hourly service case
  passed. Total 1,064 passes, zero failures and 123 still ignored.
  These match the default stock totals plus that additional case.
* The admission benchmark compared 11 pairs of 592,896 calls. Median
  time was 2,318,625 ns in Rust and 3,035,500 ns in K including the
  binding. The median paired increase was 30.93%. Both children peaked
  at 2,260,992 bytes. Each child validated both implementations first.
  This measures the process, including common allocations.
* The repository check passed 22 of 22 cap tests, issue format and
  reference validation. The Rust scaffolding passed rustfmt.

The two machine-readable records are evidence.json and benchmark.json.
They identify the same K source. The Rust oracle and shipping Rust
tree remain unchanged. An isolated store workspace avoids the unrelated
git dependency. All 51 registry entries match the reference lock.

## Blockers and next integration

The lead owns group A and integration. Group B is the next provider
for fault injection, names and the effect loop. The 107 files in groups
B–L await their designated writers' implementations, tests and adapters.
No such group output was present in the shared branch through a4758abd.
The next joins need C identity and ancestors, D legacy disk, E descriptors
and retirement, F logs and segments, G heads and recovery, H fill and
witnesses, I volume, J native directory, K store orchestration and L guest
and probes. Keep their file assignments disjoint. Host support still
needs effect, refusal, cancellation and crash traces.

Web has groups A and C at this merge. Its log group, native layout and
run publication, directory and store operations are missing. The
web-host browser debt included from src/lib.rs also lacks a K provider.
Group A needs no Exact3 stand-in. K supplies integer ceiling, saturation
and scaled division locally because base snapshot 003 lacks these helpers.
See the lane BLOCKERS.md for the per-group counts and compiler probes.
There is no remaining compiler blocker for A.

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
  for arm64e.x1-macos. Use llvm-ar and the Apple linker in scratch.
  The first transitive adapter link gave `error[E0463]: can't find crate for fh_k`.
  Supplying the dependency search path resolved it.
* The compiler probes reported `[LSR0203]` for a record argument across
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
