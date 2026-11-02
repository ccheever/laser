# Replay inventory and shared environment

[observed] Lane sc-ck1e, Studio B, 2026-11-02. Start 20:32:27 UTC; hard stop
23:32:27 UTC. Work is local to this worktree. No validator source changes,
validator rebuilds, network, agents, commits or stashes. The 1d acceptance
cache was copied to `raw/ck1e/cache/`, with its authentication secret; the
original `raw/ck1d/cache/` remains intact.

[observed] Governing context: [LLP 0010.002 §2](../../llp/0010.002-cheap-checking.plan.md#2-choices),
its stages 1d/1d-L and §8 record, [CACHE.md](CACHE.md), root LLP, repository
rules, `llp-orient` and `style`. Foundation is empty. This is the requested
preparation for 1d-L, not a new gate. Measurements and the running ledger are
under the root-ignored `raw/ck1e/`.

[observed] Primary timing rows use the preserved measured-source hash. The
final source corrects only the private CLI usage comment, and its cache was
populated again with genuine kernel checks under the new hash. The detailed
source comparison and final-cache ledger appear below.

## Inventory and trust boundary

[observed] `replay-cache` imports the existing built target and obtains the
actual imported module list from Lean. It hashes every `.olean`,
`.olean.server` and `.olean.private` part present in that closure on every
run. Paths, sizes and nanosecond timestamps accompany the hashes as evidence;
timestamps never substitute for a SHA-256. Files changed since run launch or
during verification reject the run. As in 1d, a hostile concurrent filesystem
writer is outside this experiment's trust boundary.

[observed] The inventory table is separate from acceptance records in the
copied SQLite database. Each entry binds the module, physical part index,
SHA-256 hashes of that part and its prefix parts, Lean version and executable
hash, and both checking-source hashes. Lean's compacted server/private regions
can refer into earlier sibling regions. Consequently changing a main/server
part also invalidates later snapshots that depend on that prefix. Independent
modules remain reusable. A standalone fixture has one part; its change
re-exports exactly that part.

[observed] Only this tool writes an inventory entry, from a canonical export
it computed in the current run. Each entry contains canonical declaration
content digests, complete reference lists, mutual families, kind and safety.
The expression serialization and SHA-256 content/key algorithm remain those
in 1d. The stored record is authenticated with HMAC-SHA-256 using the existing
mode-0600 secret outside the database. Lookup verifies the MAC and the complete
expected binding before using any record. Invalid records cause re-export;
valid records under another binding cannot be substituted.

[observed] Each physical part is exported from `readModuleDataParts`, which
loads the prefix needed for relocation. Only the imported effective snapshot
contributes constants to checking. A fresh pointer-identity map identifies the
winning module snapshot for every imported constant and rejects incomplete
coverage. Module ownership is supplied by the current import, not the memo.
This preserves Lean's choice when several imports contain compatible duplicate
proofs. All imported implementation attributes are freshly scanned from the
current environment: a later module can attach an attribute to an earlier
constant. These attributes are never taken from the defining part's inventory.

[inferred] Byte-identical compacted module prefixes under the identical
loader/toolchain and exporter yield the same canonical kernel data. SHA-256
collision resistance and HMAC authentication therefore permit reuse of the
previously computed content digests and reference graph. This trusts the same
local tool, kernel/runtime, SHA-256, secret and filesystem permissions as 1d;
it additionally trusts the authenticated export memo to correspond to the
verified bytes. It does not treat inventory presence as kernel acceptance.
A declaration still needs a separately authenticated prior acceptance record
or an actual current-run successful kernel check.

[observed] The full audit runs every time. Python scans all imported inventory
records for forbidden declarations and traverses every safe project root's
entire reference closure, with freshly scanned implementation attributes.
The allowed axiom set and violation rules are unchanged from 1d. No prior
audit result or reachable-set result is reused. Selection parsing builds sets
of declaration/module/prefix names once, then makes one pass over constants;
it no longer scans the closure for every selection line.

[inferred] This audit is no weaker than 1d under the stated byte-binding and
local authentication assumptions: it traverses exactly the same canonical
reference edges, kinds and safety fields, and obtains override flags and
module attribution from this run. Corruption cannot remove an edge without
breaking authentication. Changed olean bytes cannot reuse the old binding.
The audit's trust in the memo is explicit; it is not a claim of a fresh term
serialization on a warm run.

## Shared checking and soundness

[observed] `--mode process` keeps 1d's persistent single-threaded process per
worker. `--mode shared` imports once, builds one exact-name index, and starts
N dedicated IO tasks sharing the immutable source environment. Each task
constructs a fresh empty kernel environment for each miss and installs exactly
its transitively required released dependency units in dependency order.
There is no common mutable checking environment. The shared source remains
alive until all tasks exit.

[observed] Both modes use the same Python dependency scheduler and acceptance
writer. A hit is released only after its dependencies; a miss is dispatched
only after its dependencies are released. Installs are restricted to those
released units. Every checked miss calls `addDeclCore 0 0`; successful checks
retain 1d's comparisons of generated inductives, constructors, recursors and
quotients with the imported records. Only the successful checked response
reaches the acceptance-record write path. Export cannot authorize acceptance.

[inferred] Induct on the dependency DAG as in CACHE.md. A hit witnesses prior
kernel acceptance of the current canonical unit, toolchain and transitive
keys. Each miss's checking environment contains only such hits or units
accepted earlier in this run. Installing those exact dependencies preserves
the induction hypothesis; `addDeclCore` and generated-member comparison extend
it. Independent misses may finish in either order. Sharing immutable source
objects changes ownership and allocation, not the declarations supplied to
any kernel environment. Per-process mode retains earlier released declarations
in a worker as in 1d; the shared mode uses an exact dependency subset per miss.

[observed] Every Lean command is wrapped by the existing external guard.
`LAKE_JOBS=1` throughout. The guard, Lake and fixture compiles use
`LEAN_NUM_THREADS=1`; a launcher inside `lake env` changes the variable only
for the shared checking Lean process, to N. Each guard has `LEAN_GUARD_GB=90`.
The scheduler uses an 89 GB admission budget including coordinator RSS for the measured queue (the CLI default is 88 GB), and a sampled
lane total above 90 GB aborts its workers. It neither signals nor changes the
orchestrator's side build. Shared-mode admission counts its process once;
thread reservations cover independent kernel heaps. Requested N is not a
promise that all N heavy checks fit concurrently.

[observed] Per-process peaks combine 0.25-second libproc sampling and the
child’s wait4 lifetime maximum. Concurrent total RSS is the maximum simultaneous
sample of that run’s coordinator and guarded process trees, counting the shared
process once. It is not the sum of separate lifetime maxima. Short peaks can
fall between total samples, as in 1d. Every measured row records start/end
uptime and the side-build progress ledger. The machine is not claimed idle.

[inferred] Reusing one source environment can remove duplicated imports, but
independent kernel checks still allocate their own reduction heaps. The shared
mode also reconstructs a precise dependency environment for every miss; that
work is charged in scheduling. Sharing imports therefore need not make every
wall time smaller. A real byte-changed image additionally pays for re-exporting
its changed parts; these warm selection runs keep the built oleans unchanged,
following 1d’s measurement convention.

## Trust tests

[observed] `trust-end-process` and `trust-end-shared` pass. Each mode exercises
cold/all-hit replay; altered acceptance record MAC; a valid record substituted
under another key; an actual rebuilt dependency value changing exactly
`ReplayTrust.dep`, `mid`, `last`, `leaf`; a tampered used inventory record;
a toolchain-identity perturbation and a real tool source-hash change; a valid
inventory record substituted under another binding; identical cold/warm full audit;
and reachable `sorryAx`, `Lean.ofReduceBool`, project `extern` and project
`implemented_by`. Every forbidden probe rejects before any acceptance write.
The tiny fixtures are compiled under `raw/ck1e/`, using guarded `lake env lean`
inside `validator/`; no existing validator olean is rebuilt.

[observed] The changed standalone olean re-exports only `[CacheTrust, 0]`,
changes exactly four dependent keys and produces four acceptance misses.
An inventory record altered without its MAC is rejected, re-exported, and
then yields the authentic original keys and zero acceptance misses. Both
identity perturbations yield zero inventory hits and zero acceptance hits.
These tests perturb explicit identity fields while using the same installed
Lean and source, as 1d's toolchain test did. They do not claim a second compiler
installation. Full results and individual run artifacts are retained in
`raw/ck1e/trust-end-{process,shared}-results.json`.

## Measurements

[observed] Both population targets and all twelve warm rows are complete.
The N=4 rows supply the requested projections below.

<!-- MEASUREMENTS -->

[observed] S3 population required two invocations under the 90 GB lane limit. `s3-populate-bound` deliberately yielded after the contract worker retained 65.7 GB RSS. This first pass charged 612.791 s wall, including a 298.782 s initial floor, returned 229,309 successful checks (817.248 kernel seconds), and peaked at 83.967 GB total. Its unfinished checks remain charged in wall time. The resumed invocation below imports fresh workers and reuses only authenticated records. The two invocations have identical checking-source hashes; no unchecked bootstrap was used.

[observed] First-pass process peaks in worker order: 9.865, 65.694, 2.888, 3.006 GB. Its phase split (seconds) is import 0.815, startup-other 1.449, olean hash 1.392, inventory verification 0.091, changed export 284.949, graph/keys 6.014, audit flags/traversal 0.086/0.118, selection 0.000, lookup 1.616. Wall minus floor is 314.010 s, including scheduling and the intentional stop; the success-only scheduling timer is unavailable for this yielded pass.

[observed] Combined S3 population invocation wall: 1439.262 s. Combined completed-check kernel sum: 3242.861 s (including any replay after the last uncommitted batch was rolled back). Population concurrent RSS peak: 83.967 GB. Warm comparisons below exclude both population passes.

[observed] Completed rows below include every phase through worker exit and cache commit. GB means 10⁹ bytes. Warm misses are forced for exactly the original selections, with authentic hits required elsewhere. Population uses the copied 1d cache, whose old source identity yields no acceptance hits on S3. LZ4 population can reuse units accepted by this version during S3 population.

| Tag / N | 1d wall s | New wall s | Δ wall s | Kernel s 1d → new | Critical path s 1d → new | Lean process peaks GB | Coordinator peak GB | Total GB 1d → new | Misses / hits |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|
| `s3-populate-resume` / 4 | — | 826.470 | — | 2425.613 | 310.733 | 24.369, 26.063, 24.571, 2.459 | 2.331 | 79.774 | 503 / 229,248 |
| `lz4-populate-bound` / 4 | — | 101.196 | — | 222.942 | 16.363 | 2.481, 3.231, 2.186, 2.163 | 1.232 | 11.441 | 5,351 / 119,334 |
| `lz4-process-w1` / 1 | 313.331 | 182.048 | -131.282 | 191.502 → 171.724 | 15.167 → 13.355 | 3.287 | 1.200 | 5.883 → 4.400 | 4,570 / 120,115 |
| `lz4-shared-w1` / 1 | 313.331 | 215.927 | -97.404 | 191.502 → 173.609 | 15.167 → 13.863 | 3.309 | 1.205 | 5.883 → 4.432 | 4,570 / 120,115 |
| `lz4-process-w4` / 4 | 178.114 | 62.750 | -115.365 | 219.293 → 210.350 | 16.502 → 15.896 | 3.247, 2.180, 2.219, 2.177 | 1.211 | 12.818 → 11.224 | 4,570 / 120,115 |
| `lz4-shared-w4` / 4 | 178.114 | 72.107 | -106.007 | 219.293 → 210.833 | 16.502 → 15.847 | 4.964 | 1.209 | 12.818 → 6.146 | 4,570 / 120,115 |
| `lz4-process-w8` / 8 | 152.655 | 40.250 | -112.405 | 234.729 → 233.485 | 17.286 → 17.183 | 2.208, 2.125, 3.217, 2.220, 2.190, 2.161, 2.185, 2.144 | 1.203 | 21.723 → 20.197 | 4,570 / 120,115 |
| `lz4-shared-w8` / 8 | 152.655 | 46.439 | -106.216 | 234.729 → 240.007 | 17.286 → 17.597 | 7.319 | 1.203 | 21.723 → 8.443 | 4,570 / 120,115 |
| `s3-process-w1` / 1 | 2020.520 | 1796.451 | -224.069 | 1762.240 → 1777.888 | 77.216 → 77.167 | 26.061 | 2.337 | 30.824 → 28.412 | 938 / 228,813 |
| `s3-shared-w1-overlap` / 1 | 2020.520 | 1812.703 | -207.817 | 1762.240 → 1769.989 | 77.216 → 77.712 | 26.132 | 2.336 | 30.824 → 28.467 | 938 / 228,813 |
| `s3-process-w4` / 4 | 758.491 | 632.448 | -126.043 | 1986.267 → 1869.689 | 87.059 → 81.801 | 25.991, 24.542, 24.535, 2.670 | 2.336 | 95.826 → 80.301 | 938 / 228,813 |
| `s3-shared-w4` / 4 | 758.491 | 643.097 | -115.394 | 1986.267 → 1878.875 | 87.059 → 82.320 | 70.659 | 2.334 | 95.826 → 73.052 | 938 / 228,813 |
| `s3-process-w8` / 8 | 738.023 | 890.801 | +152.778 | 1977.756 → 1796.560 | 87.965 → 76.981 | 24.553, 2.635, 26.011, 2.625, 2.569, 2.712, 2.633, 2.616 | 2.337 | 112.636 → 69.017 | 938 / 228,813 |
| `s3-shared-w8` / 8 | 738.023 | 631.795 | -106.228 | 1977.756 → 1875.299 | 87.965 → 83.190 | 70.734 | 2.338 | 112.636 → 73.116 | 938 / 228,813 |

[observed] Phase wall seconds. Import is the first process’s Lean import timer; startup-other includes tool elaboration, manifest/index construction and waiting for the remaining workers. Audit shows the fresh Lean flag scan / Python whole-closure scan and traversal. Export includes canonical export, SHA-256 content processing, authentication writes and olean stat revalidation. Other-floor accounts for output artifacts, scheduler setup and remaining startup work. Import + startup-other + all other floor columns sum to floor; scheduling follows it. Wall additionally charges shutdown and final cache commit.

| Tag | Import | Startup other | Olean hash | Inventory verify | Changed export | Graph / keys | Audit flags / traversal | Selection | Lookup | Other floor | Floor | Scheduling |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `s3-populate-resume` | 0.824 | 1.468 | 1.370 | 1.626 | 0.057 | 5.579 | 0.085 / 0.116 | 0.000 | 3.493 | 2.739 | 17.358 | 808.460 |
| `lz4-populate-bound` | 0.546 | 1.067 | 0.467 | 0.800 | 34.954 | 3.022 | 0.032 / 0.043 | 0.000 | 1.923 | 1.426 | 44.280 | 56.703 |
| `lz4-process-w1` | 0.279 | 0.908 | 0.435 | 0.826 | 0.022 | 3.096 | 0.033 / 0.040 | 0.093 | 1.970 | 1.525 | 9.227 | 172.609 |
| `lz4-shared-w1` | 0.275 | 0.874 | 0.418 | 0.744 | 0.021 | 2.828 | 0.029 / 0.040 | 0.086 | 1.802 | 1.327 | 8.444 | 207.271 |
| `lz4-process-w4` | 0.339 | 1.018 | 0.418 | 0.776 | 0.023 | 3.058 | 0.032 / 0.046 | 0.099 | 1.843 | 1.433 | 9.087 | 53.389 |
| `lz4-shared-w4` | 0.260 | 0.901 | 0.417 | 0.817 | 0.021 | 3.017 | 0.033 / 0.045 | 0.102 | 1.851 | 1.437 | 8.902 | 62.995 |
| `lz4-process-w8` | 0.500 | 1.218 | 0.418 | 0.825 | 0.021 | 3.085 | 0.032 / 0.041 | 0.091 | 1.816 | 1.471 | 9.519 | 30.463 |
| `lz4-shared-w8` | 0.272 | 0.902 | 0.418 | 0.811 | 0.021 | 3.016 | 0.032 / 0.042 | 0.093 | 1.867 | 1.423 | 8.898 | 37.395 |
| `s3-process-w1` | 0.579 | 1.304 | 1.359 | 1.608 | 0.055 | 5.495 | 0.092 / 0.137 | 0.188 | 3.462 | 2.833 | 17.112 | 1778.841 |
| `s3-shared-w1-overlap` | 0.592 | 1.443 | 1.425 | 1.762 | 0.055 | 5.829 | 0.091 / 0.139 | 0.189 | 3.594 | 2.853 | 17.974 | 1794.221 |
| `s3-process-w4` | 0.846 | 1.466 | 1.365 | 1.610 | 0.054 | 5.634 | 0.089 / 0.141 | 0.189 | 3.620 | 2.787 | 17.801 | 613.961 |
| `s3-shared-w4` | 0.580 | 1.345 | 1.367 | 1.694 | 0.065 | 5.627 | 0.086 / 0.124 | 0.176 | 3.551 | 2.744 | 17.359 | 624.997 |
| `s3-process-w8` | 1.217 | 1.668 | 1.405 | 1.618 | 0.053 | 5.653 | 0.089 / 0.118 | 0.173 | 3.393 | 2.679 | 18.065 | 872.166 |
| `s3-shared-w8` | 0.599 | 1.343 | 1.350 | 1.633 | 0.053 | 5.566 | 0.089 / 0.136 | 0.185 | 3.556 | 2.626 | 17.136 | 613.914 |

[observed] Each row’s start load and last side-build progress marker follow. Full start/end snapshots and all available progress text remain in that row’s `meta.json`.

| Tag | UTC start | Start uptime | Last side-build progress line |
|---|---|---|---|
| `s3-populate-bound` (yield) | 2026-11-02T20:51:53.872002+00:00 | 12:51  8 users, load averages: 3.70 3.34 3.20 | 20:47:06 start validator-shape |
| `s3-populate-resume` | 2026-11-02T21:02:54.672228+00:00 | 13:02  8 users, load averages: 3.24 4.17 3.76 | 20:47:06 start validator-shape |
| `lz4-populate-bound` | 2026-11-02T21:16:41.771294+00:00 | 13:16  8 users, load averages: 7.05 5.61 4.83 | 20:47:06 start validator-shape |
| `lz4-process-w1` | 2026-11-02T21:18:23.325223+00:00 | 13:18  8 users, load averages: 6.19 5.57 4.90 | 20:47:06 start validator-shape |
| `lz4-shared-w1` | 2026-11-02T21:21:25.691346+00:00 | 13:21  8 users, load averages: 2.87 4.35 4.51 | 20:47:06 start validator-shape |
| `lz4-process-w4` | 2026-11-02T21:25:01.954600+00:00 | 13:25  8 users, load averages: 3.32 3.96 4.32 | 21:22:09 start validator-dscan |
| `lz4-shared-w4` | 2026-11-02T21:26:05.024071+00:00 | 13:26  8 users, load averages: 5.16 4.33 4.43 | 21:22:09 start validator-dscan |
| `lz4-process-w8` | 2026-11-02T21:27:17.458511+00:00 | 13:27  8 users, load averages: 5.41 4.59 4.52 | 21:22:09 start validator-dscan |
| `lz4-shared-w8` | 2026-11-02T21:27:58.021891+00:00 | 13:27  8 users, load averages: 6.88 5.03 4.68 | 21:22:09 start validator-dscan |
| `s3-process-w1` | 2026-11-02T21:28:44.779624+00:00 | 13:28  8 users, load averages: 7.79 5.50 4.87 | 21:22:09 start validator-dscan |
| `s3-shared-w1-overlap` | 2026-11-02T21:29:02.375117+00:00 | 13:29  8 users, load averages: 6.36 5.32 4.82 | 21:22:09 start validator-dscan |
| `s3-process-w4` | 2026-11-02T21:59:15.717846+00:00 | 13:59  8 users, load averages: 3.77 4.06 4.05 | 21:22:09 start validator-dscan |
| `s3-shared-w4` | 2026-11-02T22:09:48.763554+00:00 | 14:09  8 users, load averages: 4.61 4.79 4.53 | 21:22:09 start validator-dscan |
| `s3-process-w8` | 2026-11-02T22:20:32.463807+00:00 | 14:20  8 users, load averages: 4.57 4.92 4.73 | 21:22:09 start validator-dscan |
| `s3-shared-w8` | 2026-11-02T22:35:23.842113+00:00 | 14:35  8 users, load averages: 3.67 4.13 4.32 | 21:22:09 start validator-dscan |

[inferred] Requested T1 projection = the measured N=4 floor + measured N=4 kernel critical path. This is an optimistic DAG lower bound, not an observed end-to-end wall prediction. Finite four-worker throughput, scheduling, dependency insertion and the actual image/audit pipeline can add time.

| Target / mode | New N=4 floor s | N=4 critical path s | Floor + CP s | Amount above 60 s | Floor + max(CP, sum/4) s | Measured warm N=4 wall s |
|---|---:|---:|---:|---:|---:|---:|
| LZ4 / process | 9.087 | 15.896 | 24.983 | 0.000 | 61.675 | 62.750 |
| LZ4 / shared | 8.902 | 15.847 | 24.749 | 0.000 | 61.610 | 72.107 |
| S3 / process | 17.801 | 81.801 | 99.602 | 39.602 | 485.224 | 632.448 |
| S3 / shared | 17.359 | 82.320 | 99.679 | 39.679 | 487.078 | 643.097 |

<!-- END MEASUREMENTS -->

## What remains above T1

[observed] At N=4, the per-process floors are 9.087 s for LZ4 and 17.801 s
for S3; shared floors are 8.902 s and 17.359 s. The requested floor-plus-critical-
path projections are 24.983/24.749 s for LZ4 (process/shared) and
99.602/99.679 s for S3. These use the N=4 declaration timings, not N=1 weights.

[inferred] The critical-path projection leaves out the finite four-worker
work bound. With the measured N=4 weights, LZ4’s floor plus kernel sum/4 is
61.675 s per-process and 61.610 s shared, already above 60 s. Its observed
walls are 62.750 s and 72.107 s. Further reductions in proof work or orchestration
are needed; the shared mode adds repeated dependency installation. LZ4 stays
under 32 GB at N=4 in both modes. Its faster N=8 rows exceed T1’s worker limit.

[inferred] S3’s atomic N=4 critical path alone is 81.801/82.320 s, so it cannot
reach 60 s with the current proof shape even if its floor vanished. Its measured
four-worker work bounds including floor are 485.224/487.078 s; observed walls
are 632.448/643.097 s. N=4 total RSS is 80.301/73.052 GB, above T1’s 32 GB cap.
Sharing the imported environment reduces duplicated data, while independent
kernel reduction heaps remain. These are preparation results for 1d-L, not a
claim that the complete image audit pipeline has met T1.

[observed] S3 N=8 per-process is slower than N=4 under the 89 GB policy:
890.801 s versus 632.448 s. Its duplicated imported closures leave room for
two heavy checks, while N=4 runs three. Shared N=8 takes 631.795 s at
73.116 GB total, spending saved import memory on concurrent checks. The raw
samples and dispatch events retain that admission history. Compared with
1d’s N=8 wall of 738.023 s, the per-process regression accompanies a smaller
memory budget; it does not undo the measured floor reduction.

## Commands and validation

[observed] The driver changes into PACKAGE before running Lake. The primary
commands below used the preserved measured source; the final delivery differs
only by the usage-comment correction documented below. Tags name fresh directories. The
first S3 population command used the default 88 GB admission budget; the
remaining primary invocations used `--memory-budget-gb 89`. The original 1d
rows used 128 GB. This budget difference and changing side-build load are part
of the comparison; wall deltas are not an isolated causal estimate of either
optimization.

```sh
python3 showcase/checking/replay-cache s3-populate-bound validator Validator.S3.Axioms -j 4 --mode process --cache raw/ck1e/cache --deadline 2026-11-02T23:28:00+00:00
```

[observed] After the contract worker retained 65.7 GB, the first pass was
yielded with this local error request. It causes failure and rollback of the
last uncommitted batch; it cannot authorize an acceptance:

```sh
python3 - <<'PY_YIELD'
import os
fd = os.open('raw/ck1e/s3-populate-bound/w0.in', os.O_WRONLY | os.O_NONBLOCK)
os.write(fd, b'["population-memory-yield"]\n')
os.close(fd)
PY_YIELD
```

[observed] Resume, LZ4 population and the normal warm invocations used:

```sh
ck1e_deadline=2026-11-02T23:28:00+00:00
python3 showcase/checking/replay-cache s3-populate-resume validator Validator.S3.Axioms -j 4 --mode process --cache raw/ck1e/cache --memory-budget-gb 89 --deadline "$ck1e_deadline"
python3 showcase/checking/replay-cache lz4-populate-bound validator-lz4w Lz4W.Headline -j 4 --mode process --cache raw/ck1e/cache --memory-budget-gb 89 --deadline "$ck1e_deadline"
for n in 1 4 8; do
  for mode in process shared; do
    python3 showcase/checking/replay-cache lz4-$mode-w$n validator-lz4w Lz4W.Headline -j "$n" --mode "$mode" --cache raw/ck1e/cache --memory-budget-gb 89 --deadline "$ck1e_deadline" --invalidate showcase/checking/lz4-image.selection
  done
done
python3 showcase/checking/replay-cache s3-process-w1 validator Validator.S3.Axioms -j 1 --mode process --cache raw/ck1e/cache --memory-budget-gb 89 --deadline "$ck1e_deadline" --invalidate raw/cc0b/s3-marginal.selection
python3 showcase/checking/replay-cache s3-shared-w1-overlap validator Validator.S3.Axioms -j 1 --mode shared --cache raw/ck1e/overlap-cache --memory-budget-gb 89 --deadline "$ck1e_deadline" --invalidate raw/cc0b/s3-marginal.selection
for n in 4 8; do
  for mode in process shared; do
    python3 showcase/checking/replay-cache s3-$mode-w$n validator Validator.S3.Axioms -j "$n" --mode "$mode" --cache raw/ck1e/cache --memory-budget-gb 89 --deadline "$ck1e_deadline" --invalidate raw/cc0b/s3-marginal.selection
  done
done
```

[observed] Only the two S3 N=1 rows overlapped. Before launching shared N=1,
`overlap-n1.py` used SQLite's backup API to copy the signed database into
`raw/ck1e/overlap-cache/`; it uses the same parent authentication secret. Each
row still has exactly one kernel worker. The combined sampler peaked at
57.000 GB, including a 100 MB allowance for external batch/report helpers.
The original sequential queue's redundant shared N=1 startup was deliberately
superseded after 5.767 s and is excluded from the primary table. All N=4/8 rows
are sequential. The overlap is recorded here because it can affect timings.

[observed] Exact absolute argv, cache paths, source hashes, snapshots and wait4
statuses are in each row's `meta.json` and guard logs. Queue/control sources
are `raw/ck1e/run-measurements.py` and `raw/ck1e/overlap-n1.py`. These preserve
the executed commands rather than claiming the shell block itself launched
the overlap. Development probes with older source hashes and one premature
attempt rejected by SQLite's writer lock are retained as raw evidence and
excluded. The successful final-source population's intentional yield is
charged separately above.

[observed] For shared mode, the guarded command expands as follows, with cwd
set to PACKAGE. The launcher changes the thread variable only after Lake has
started the checking command. Per-process mode uses `--lean-exec 1`, substitutes `1 process i` for
`N shared 0`, and launches one guard per worker.

```text
python3 /Users/ccheever/projects/laser-lanes/_orch/lean-guard.py
  raw/ck1e/TAG/w0.log
  python3 showcase/checking/replay-cache --child raw/ck1e/TAG/w0.status.json
  lake env python3 showcase/checking/replay-cache --lean-exec N
  lean --run showcase/checking/ReplayCache.lean TARGET raw/ck1e/TAG N shared 0
```

[observed] Actual argv uses absolute paths for the checking files, run directory
and status file. The FIFO protocol is documented at the top of
`ReplayCache.lean`. For a later 1d-L run, supply a future `--deadline` without
editing the checking sources; editing them intentionally invalidates the
inventory and acceptance cache. All three source files remain under 1,500 lines.

[observed] The final trust commands passed in both modes:

```sh
python3 showcase/checking/cache-trust.py --tag trust-end-process --mode process
python3 showcase/checking/cache-trust.py --tag trust-end-shared --mode shared
python3 raw/ck1e/validate.py
python3 raw/ck1e/validate-canonical-keys.py
```

[observed] `validation.json` independently verifies all 14 primary rows:
exact selected miss sets; dependency readiness before every dispatch; one
outstanding job per logical worker; exact transitive dependency installation
in shared mode; complete acceptance coverage; kernel sums and critical paths;
and audit equality with 1d. `population-resume-validation.json` confirms every
resume hit was accepted in the yielded first pass, with 61 checks replayed
after rollback of its last uncommitted batch. `input-validation.json` records
all distinct imported parts, checks their bytes across all rows and against
the current filesystem, and compares the available 1d hashes.

[observed] `canonical-key-validation.json` recomputes the authenticated
inventory under 1d’s recorded identity and reproduces all 229,751 S3 and
124,685 LZ4 unit keys, memberships and dependency edges exactly. This is a
read-only comparison; it never creates acceptance records under another
identity.

[observed] Primary measurements used Lean-source SHA-256
`3fd31946cfc7f3360cf54f7816eaf52f99b2fff9c5068aaa3f926e2b50df4043`.
After the final primary row, the internal usage comment was corrected to add
`OFFSET`. The final Lean-source hash is
`82e6f9d5016846a66b4c6cfeb3cc0fbe2c66a2afc3433fc91216f59826c7144c`.
The measured source is preserved as `raw/ck1e/ReplayCache-measured.lean`.
Validation asserts that this single non-executable comment change is the
entire byte difference. The Python checking source is identical in every
primary row and in the final delivery. The final trust suites use the corrected
source.

[inferred] The primary timings measure the delivered checking logic. The
comment correction changes its bound identity and hence its cache keys; it
does not change executable tokens, imported proof data or kernel operations.
The original per-row hashes remain explicit so the measurements are not
mislabelled as executions of the corrected bytes.

## Final source cache preparation

[observed] The corrected source was populated from a fresh copy of 1d’s database. Every final-version inventory entry came from an export computed in that run; every final-version acceptance came from an actual kernel check. The inventory prepass exited after export, then a cache-preserving population yield released the retained contract heap. Successful resume and LZ4 population completed the cache. The default `raw/ck1e/cache/` now holds that final version; the measured-version database is preserved as `raw/ck1e/cache-measured/`. No record was migrated to another tool identity.

| Tag | Status | Wall s | Floor s | Kernel seconds returned | Acceptance misses / hits | Total peak GB |
|---|---|---:|---:|---:|---:|---:|
| `final-inventory` | failed | 290.997 | 290.996 | 0.000 | 229,751 / 0 | 9.496 |
| `final-s3-populate` | failed | 294.151 | 18.175 | 780.624 | 229,751 / 0 | 76.863 |
| `final-s3-resume` | passed | 827.532 | 17.322 | 2429.035 | 503 / 229,248 | 79.752 |
| `final-lz4-populate` | passed | 97.643 | 43.420 | 212.171 | 5,351 / 119,334 | 11.486 |
| `final-s3-process-sanity` | passed | 18.243 | 17.231 | 0.000 | 1 / 229,750 | 11.509 |
| `final-s3-shared-sanity` | passed | 17.875 | 16.995 | 0.000 | 1 / 229,750 | 4.780 |
| `final-lz4-process-sanity` | passed | 9.464 | 8.959 | 0.000 | 1 / 124,684 | 6.759 |
| `final-lz4-shared-sanity` | passed | 9.514 | 9.076 | 0.000 | 1 / 124,684 | 2.656 |

[observed] Each sanity row forces only the small `True` inductive unit to miss; all other entries must be authentic hits. They verify final-source cache usability in both modes, not a second set of image-selection measurements. Their selection is `raw/ck1e/final-tiny.selection`. Full argv, per-process RSS, phase splits, start/end uptime and side-build progress remain in each final row’s `meta.json`. The preparation script and its control messages are preserved in `raw/ck1e/final-cache.py`.

| Final row | UTC start | Start uptime | Last side-build progress line |
|---|---|---|---|
| `final-inventory` | 2026-11-02T22:48:00.420749+00:00 | 14:48  8 users, load averages: 2.15 3.90 4.38 | 22:42:27 start validator-layout |
| `final-s3-populate` | 2026-11-02T22:52:52.337425+00:00 | 14:52  8 users, load averages: 3.46 3.32 3.94 | 22:42:27 start validator-layout |
| `final-s3-resume` | 2026-11-02T22:57:47.296736+00:00 | 14:57  8 users, load averages: 4.43 4.63 4.45 | 22:42:27 start validator-layout |
| `final-lz4-populate` | 2026-11-02T23:11:35.416600+00:00 | 15:11  8 users, load averages: 4.80 4.97 4.82 | 23:10:33 start validator-s6final |
| `final-s3-process-sanity` | 2026-11-02T23:13:13.386297+00:00 | 15:13  8 users, load averages: 4.86 4.86 4.79 | 23:10:33 start validator-s6final |
| `final-s3-shared-sanity` | 2026-11-02T23:13:32.214071+00:00 | 15:13  8 users, load averages: 4.38 4.75 4.75 | 23:10:33 start validator-s6final |
| `final-lz4-process-sanity` | 2026-11-02T23:13:50.679232+00:00 | 15:13  8 users, load averages: 4.05 4.65 4.71 | 23:10:33 start validator-s6final |
| `final-lz4-shared-sanity` | 2026-11-02T23:14:00.461973+00:00 | 15:14  8 users, load averages: 4.36 4.69 4.73 | 23:10:33 start validator-s6final |

[observed] The final sanity rows match 1d’s full audits, have exactly one tiny-unit miss each, and otherwise use authentic final-version acceptances. `final-cache-validation.json` records those checks. `original-cache-preserved.json` confirms the original 1d database is byte-identical to its recorded pre-measurement hash. All measurement and preparation workers have exited. No validator source was changed and no commit was made.


[observed] Final `npm run check` passed (exit 0, 4.94 s): caps, 22/22 regression
tests, issue format and LLP validation (134 documents, 9,572 references, zero
errors or unchecked references). The temporary index included all four
deliverables; the real index is unchanged. The exact gate command was:

```sh
GIT_INDEX_FILE="$PWD/raw/ck1e/check.index" \
GIT_OBJECT_DIRECTORY="$PWD/raw/ck1e/check-objects" \
GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects \
npm run check
```

[observed] Handoff 2026-11-02T23:19:10.002312+00:00, before the 23:32:27 UTC hard stop. All lane workers
have exited. An unrelated `showcase/checking/PROFILE-LAYOUT.md` appeared during
the run; it was left untouched and excluded from this lane’s temporary index.
