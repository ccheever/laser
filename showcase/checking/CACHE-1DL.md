# Layout-dscan replay scheduler

[observed] Lane sc-ck1dl, Studio B, 2026-11-03. Start **03:22:58 UTC**;
hard stop **07:22:58 UTC**. Work is local, without commits, agents, network,
remote commands or stashes. Raw evidence lives under ignored `raw/ck1dl/`.
**Partial result:** the scheduler repair and both trust suites pass; four fixed
Lake rebuilds are byte-identical; a real re-layout builds successfully. The
idle prerequisite did not clear by 06:30Z, so **no valid warm timing or warm
peak-RSS row completed**. The real cache lookup comparison is complete.

[observed] Governing context: repository rules and scope fence, root LLP,
`llp-orient`, `style`, [LLP 0010.002 §§2–3/8](../../llp/0010.002-cheap-checking.plan.md#2-choices),
[CACHE.md](CACHE.md), [CACHE-1E.md](CACHE-1E.md), and
[PROFILE-LAYOUT.md](PROFILE-LAYOUT.md). Foundation is empty. The requested
scheduler repair, tests and report add no gate and change no replay policy.

## Idle-memory repair

[observed] The original admission formula charges every process worker's
retained RSS, including idle workers. Two idle 25 GB workers plus a 2 GB
coordinator cannot admit a 28 GB reservation under a 50 GB budget, despite
having no in-flight work. The old scheduler raises `scheduler deadlock`.

[observed] The patched driver first uses the existing conservative admission
formula. If no check is active and ready work cannot fit, it stops the idle
process worker with the largest reclaimable RSS and starts a fresh guarded
worker in a distinct generation directory. It waits for the clean import,
compares its fresh import manifest (module paths, winning declarations and
implementation flags), and checks the toolchain response, executable/tool
hashes and original olean size/mtime/ctime bindings. It then retries
admission against actual RSS. Its
installed set starts empty, so the normal dependency walk re-sends every
required accepted dependency. It never recycles an active worker. Each slot
can be tried only once until a task is dispatched; an impossible baseline
budget fails explicitly instead of restarting forever. Recycles, retained
RSS, generation logs and lifetime peaks remain in the raw evidence.

[inferred] The dependency-DAG induction in CACHE.md/1E is unchanged. Recycling
removes a checking environment and recreates it empty; the imported source
is never a checking environment. Only released, authenticated hits or
current-run acceptances can be installed. Each miss still calls `addDeclCore`,
and only a successful response reaches the signed acceptance writer. No
cache identity, authentication, inventory verification or full audit is
bypassed. Shared mode retains its existing admission policy because its tasks
share a process and cannot be restarted individually.

[observed] The deterministic policy regression reconstructs the blocked
50 GB case and verifies that recycling restores admission. A second case
checks that a 1 MB retained heap can also trigger recovery at a tight budget. The integration
regression uses real guarded Lean workers with synthetic retained-RSS
readings (25/27 GB; no actual large allocation), observes a real restart of
logical slot 1 and verifies
dependency re-sending. A deliberately changed recycled import manifest is
rejected before any task is sent to that fresh worker. Process and shared
trust suites both pass, including
corrupt/substituted acceptance and inventory records, changed dependency,
changed tool/toolchain identity, fresh cold/warm audits and all forbidden
construct probes. Results: `trust-release-process-results.json` and
`trust-release-shared-results.json`.

[observed] **Tool identity consequence:** the repair changes the Python source
hash, so §2 requires all old acceptance and inventory keys to miss under the
patched driver. The fully populated supplied cache binds the original
`73edb1f9eb3580058d4e9df8b77824c384020cd099f2ad1d27a491a33abd2134`
Python source. Its unchanged copy is `raw/ck1dl/replay-cache-original`.
The invalid diagnostic using that copy is labeled baseline-version data;
records are never migrated to the patched identity. Repopulating the patched
identity would require genuine whole-closure kernel checks, including the
fixed 65 GB contract, which cannot run under this lane's pre-06:20Z 60 GB cap.

[inferred] The historical accepted-call durations for these 334,151 units
sum to **40,274.3 kernel s**. Even ideal four-worker scheduling gives a
**10,068.6 s (2.80 h)** cold-population lower bound, before orchestration.
These weights span earlier loads and are a price, not a new cold timing.
Together with the fixed contract exceeding the pre-06:20Z lane cap, a patched
cache bootstrap plus the requested warm matrix does not fit this box.
`patched-population-price.json` records the calculation.

## Fixed rebuilds

[observed] Before source edits, guarded `lake --offline --no-build build
Layout.Dscan.Integration.Axioms` inside `validator-layout/` reports
**All targets up-to-date (10115 jobs)**. No chain rebuild is required.

[observed] Four faithful Lake rebuilds **all matched their original olean bytes**:
`Layout.Partition`, `Layout.Dscan.Checker`, `Layout.Dscan.Relation`, and
`Layout.Dscan.SliceG.Finite`. Lake rebuilt exactly these four removed outputs,
in 8.2 s / 3.07 GB guard peak. Original/rebuilt SHA-256s and byte equality
are in `fixed-lake.json`; the complete command is in `rebuild-fixed-lake.py`.
The original `.olean` outputs were backed up, deleted, then rebuilt through
Lake, including its `--setup` context. No other module was rebuilt.

[observed] Preliminary direct `lake env lean -o` compilations into separate
output paths also succeeded, but **0/4** matched. They omit Lake's setup
context and are not evidence of a cross-worktree reproducibility failure.
Their exact commands and hashes remain in `fixed-rebuild.json`.

## Real re-layout

[observed] `raw/ck1dl/relayout.py` is a local untrusted producer with a
branch-retention parameter. The tracked experiment `layout3.py` exposes only
v1/v2, with fixed greedy block ordering; `SliceG/Build.py` is a build driver,
not a data producer, and `regenerate-route-b.sh` delegates through shape.
`laser audit layout` checks the existing literal/receipt boundary rather than
searching layouts. The local producer first reproduced the current v2
payload **byte-for-byte**, then retained the last two deleted unconditional
branches in physical order: blocks **798 and 802**. It kept all block ordering
and old dscan inputs, recomputed placements and every branch/ADR/literal
PC-relative encoding, and appended the exact original suffix.

[observed] Candidate payload SHA-256:
`2333b8020c25cf976fa21bc82d4fe5a7e9c6325c7312bd9961769f8a3ff42c41`.
The old layout was
`90dbcda6de4ebf31b495964b1a0d35b2648b004b6da03bbf8305309ed2c3783b`;
the unchanged dscan is
`15c204c800f6576163a778ee6902a94d9857d850d7bc14ca60d85416a43ef806`.
The candidate has **5,950 words**, **4,268 code words**, **940 blocks**, the
same **6,728-byte suffix**, and a pool at byte **23,488** rather than 23,480.
Exactly **53 block placements** move, with two edit changes.

[observed] Fourteen local source regenerations, never delivered:
`SliceG/{Words,Map,Getters,FastCheck,PartitionChecks,Suffix,PinnedOld}.lean`,
`SliceG/Blocks{24,25,26,28,29}.lean`, and
`Integration/{Literal,StatementPins}.lean`, all beneath
`validator-layout/Layout/Dscan/`. No old image, generic checker or universal
headline definition changes. `relayout.json` records every path and old/new
source hash; the exact patch and generated inputs remain in raw data.
The copied `SInline.Integration.Context` embeds the original worktree root.
The local `StatementPins` invocation therefore passes a relative directory
selector resolving to this worktree, so its unchanged literal-pin checker
reads the regenerated Literal.lean. No fixed dependency source is edited.

[observed] No-build preflight found only changed layout roots out of date.
The first Lake build failed after **166.2 s**, because the staged
`PinnedOld.pinnedView` still quoted the old 5,948-word size. Updating that
quoted size to 5,950 repaired the type mismatch. The retry **passed**,
including all 940 blocks, the assembled candidate
acceptance, applied refinement theorem, literal pins and final integration
audit. It took **687.3 s**. Combined Lake wall is **853.5 s**, with a
**17.77 GB** largest guard peak (retry 8.60 GB). The failed wall remains
charged. Exactly **49 distinct modules** rebuilt, all in the expected
49-module local dependency closure. No predecessor package rebuilt. Logs:
`relayout-build{,2}.log` and guard outputs; retry argv/PID/start/end snapshots
are in `relayout-build2.json`.

## Actual cache misses and the bounded idle wait

[observed] The required 60-second polling loop ran from **03:49:22Z to
06:30:00Z**. PID 59146 exited; PID 16368 remained runnable at the cutoff,
with **68.045 GB RSS**. The idle prerequisite was therefore unsatisfied.
`wait.jsonl` records every snapshot; no external PID was signaled.

[observed] The raw controller incorrectly started `real-process4` after the
wait expired, at **06:30:02.950Z**. A cross-session stop of this own controller
was sandbox-denied; the run was canceled through its owned request FIFOs and
execution session. Its driver and workers exited. Original sources/build
artifacts and the authenticated baseline cache were restored. The raw controller
now exits before launching rows if the bounded wait expires with a live PID;
its pre-fix source is preserved as `measure-controller-before-idle-fix.py`. This is an
**invalid non-idle diagnostic**, not an idle measurement or a completed warm
check. Its 73.336 s wall and 278 completed calls / 146.449 kernel s remain
charged as attempted work; no partial B acceptance records are retained.

[observed] The diagnostic finished byte-bound inventory verification, export,
key computation, the full audit and authenticated lookup **before** replay
was canceled. Its graph gives **2,055 misses / 332,096 hits** in 334,151 units.
Independent comparison with baseline A finds **exactly the same 2,055 changed
keys**, with no new or removed units. Of those, **146** have changed canonical
declaration content; **1,909** change only through dependency keys. The audit
traverses 155,834 constants, with only `propext`, `Classical.choice`,
`Quot.sound` and zero violations. This establishes the miss set, not complete
current-run acceptance. `relayout-lookup-comparison.json` and
`relayout-misses.txt` preserve it.

[observed] Compared with the 2,061-unit `layout-image.selection`, **eight
selected units retain their keys**: `blockHintWord`, `blockHint`, `order`,
`positions`, `order_positions`, `positions_order`, and the latter two
`._proof_1` auxiliaries, all in `Layout.Dscan.SliceG`. The layout keeps its
physical order and old-coordinate hints, so their data and inverse proofs
stay unchanged.

[observed] **Two unselected auxiliaries change**:
`Layout.Dscan.SliceG.structural_checked._proof_6` and
`Layout.Dscan.SliceG.suffix_eq._proof_2`. Guarded type-print probes of A and B
show the former's closed inequality changing from `4*5948 < 2^32` to
`4*5950 < 2^32`, and the latter's arithmetic premise changing from
`4266+index < 5948` to `4268+index < 5950`.

[inferred] These auxiliaries contain elaborated numeric literals rather than
stored references to the seeded arrays, so reverse closure from the selection's
seeds misses them. Canonical content hashing detects them. Conversely, many
unchanged proof expressions still reference the whole changed words/map and
correctly inherit changed dependency keys. The arithmetic is
**2,061 − 8 + 2 = 2,055**. Real A→B lookup therefore differs materially from
forcing the selection, even with the same old dscan image.

[observed] Requested timing matrix, all using `--cache raw/ck1dl/cache`:

| Boundary | Mode | N | Warm wall / phase split / kernel sum / CP / peak RSS |
|---|---|---:|---|
| Real re-layout | process | 1 | unmeasured: idle prerequisite unmet |
| Real re-layout | process | 4 | invalid canceled diagnostic only; no warm result |
| Real re-layout | shared | 4 | unmeasured: idle prerequisite unmet |
| `layout-image.selection` | process | 1 | unmeasured: idle prerequisite unmet |
| `layout-image.selection` | process | 4 | unmeasured: idle prerequisite unmet |
| `layout-image.selection` | shared | 4 | unmeasured: idle prerequisite unmet |
| `dscan-layout-image.selection` | process | 1 | unmeasured: idle prerequisite unmet |
| `dscan-layout-image.selection` | process | 4 | unmeasured: idle prerequisite unmet |
| `dscan-layout-image.selection` | shared | 4 | unmeasured: idle prerequisite unmet |

[observed] Invalid diagnostic only, phase wall seconds:

| Startup (import within) | Olean hash | Inventory verification | Changed export | Keys | Audit flags / traversal | Lookup | Floor |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 9.774 (7.346) | 4.605 | 2.279 | 0.609 | 8.994 | 0.155 / 0.347 | 4.883 | 36.344 |

[observed] Its sampled concurrent RSS reached **26.903 GB**, but cancellation
makes this a partial peak, not the requested warm peak. At launch, uptime was
`22:30  8 users, load averages: 1.66 1.71 1.96`; S6 checker 16368 was active,
59146 had exited, and no other large Lean process was observed. Full start/end
libproc snapshots list other processes above 100 MB in `measurements.json`.
The baseline driver counts coordinator and worker trees every 0.25 s, and
retains worker lifetime maxima; short concurrent peaks can be missed.

[observed] The intended independent A→B rows each restore the authenticated
A-only database before importing B, with **no selection file**. The preserved
driver retains its original `raw/ck1e/` output root; the invalid directory is
now under `raw/ck1dl/real-process4/`, with an ignored relative symlink at its
original path. Its exact argv and all events remain available. The producer,
B source bytes and built B objects are preserved in raw data for continuation;
only the three deliverable files remain changed in the worktree.

## T1 and the 1L projection

[observed] **Build + warm N=4 is unmeasured**, and **warm N=4 alone is
unmeasured**. The build already costs **853.5 s**, so build plus any nonnegative
warm check fails the 60 s bar. The idle-machine warm-only 60 s / four workers /
32 GB gate remains untested. The 17.77 GB guard maximum belongs to the build;
the canceled diagnostic's partial 26.903 GB is not a completed warm peak.

[observed] The 1L spike in
`sc-cc0-build/validator-checkcost-layout/CK1L.md` has landed. Its three-pair
medians are **493.810 → 159.677 kernel s (3.09×)** for all block/assembly
work with a frozen decoder inventory, and **112.338 → 2.680 s (41.92×)**
for indexed partition tables. All helpers are charged. It structurally
compares 1,927 stored statement expressions; the largest replacement addition
is 1.798 s and the complete replacement-family sampled peak is 6.555 GB.
These are control/substitution measurements, not an authenticated A→B cache
transition of this lane's new layout.

[inferred] Its transformed graph has **175.322 serial kernel s**, a
**1.749 s critical path**, and **43.830 s max(CP, sum/4)** using paired median
weights. The faster single substitution pass gives 149.215 / 1.432 / 37.304 s.
Those are kernel-work lower bounds on 1L's transformed control graph.
Holding the **non-idle diagnostic** setup floor of 36.344 s fixed would give
optimistic totals of **80.174 s** (paired) or **73.648 s** (single substitution),
before scheduler/install overhead. This is a conditional projection, not an
idle-machine measurement, and the port's import/export floor is unmeasured.
Actual porting and an authenticated B-image replay are required for the gate.

[inferred] Four times the 1L observed process peak is **26.22 GB**, before
this tool's coordinator. That is a memory budget estimate, not an observed
four-worker peak; concurrent allocation and the ported closure still require
measurement. 1L does not measure this re-layout's build-time reduction, so no
factor is applied to the 853.5 s Lake wall. Its port price is 2–3 lane-hours,
plus the separately required fresh S6Final record's machine time and refreshed
layout/S6 receipts.

## Exact commands and checks

[observed] Commands start from the repository root unless a package cwd is
shown. Raw Python drivers preserve expanded argv, timestamps and PIDs.

```sh
# Cwd: validator-layout; all Lake invocations use this package directory.
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 /Users/ccheever/projects/laser-lanes/_orch/lean-guard.py ../raw/ck1dl/lake-no-build.log lake --offline --no-build build Layout.Dscan.Integration.Axioms
# Return to repository root for the raw Python drivers below.
python3 raw/ck1dl/rebuild-fixed.py
python3 raw/ck1dl/rebuild-fixed-lake.py
# Faithful four-output rebuild, cwd validator-layout, guarded as above:
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 /Users/ccheever/projects/laser-lanes/_orch/lean-guard.py ../raw/ck1dl/fixed-lake-build.log lake --offline build Layout.Partition Layout.Dscan.Checker Layout.Dscan.Relation Layout.Dscan.SliceG.Finite
python3 raw/ck1dl/relayout.py
python3 raw/ck1dl/build-relayout.py
python3 raw/ck1dl/measure.py
python3 raw/ck1dl/compare-lookup.py
python3 raw/ck1dl/validate-measurements.py
python3 showcase/checking/cache-trust.py --tag trust-release-process --mode process --output-root raw/ck1dl --deadline 2026-11-03T07:20:00+00:00
python3 showcase/checking/cache-trust.py --tag trust-release-shared --mode shared --output-root raw/ck1dl --deadline 2026-11-03T07:20:00+00:00
```

[observed] Planned measurement command template; only the canceled diagnostic
started. Fresh output tags and a new deadline are required to continue:

```sh
python3 raw/ck1dl/replay-cache-original ck1dl-TAG validator-layout Layout.Dscan.Integration.Axioms \
  -j N --mode process --cache raw/ck1dl/cache --memory-budget-gb 88 \
  --deadline 2026-11-03T07:18:00+00:00
# Selection controls append one of:
# --invalidate showcase/checking/layout-image.selection
# --invalidate showcase/checking/dscan-layout-image.selection
# Shared rows use --mode shared -j 4. Before 06:20Z the budget is 58, not 88.
```

[observed] All **14 regenerated source files** and **392 saved build artifacts**
were restored byte-for-byte. The restored cache again validates **334,151
baseline units**, including MAC, identity, key and member checks. Both release
trust suites pass against the current driver hash. Whitespace and
`npm run check` pass through the temporary-index method; the real index is
unchanged. `handoff-validation.json` and `check-final.{json,log}` retain the
checks. No commit was made. The pre-existing untracked
`validator-checkcost-layout/` is untouched.

[observed] Deliverables are only `replay-cache`, `cache-trust.py`, and this
report. The real re-layout's sources and artifacts remain in ignored raw data,
with all validator source diffs removed. Idle warm walls, complete warm RSS,
and the warm-only T1 verdict remain unmeasured because the required machine
state did not become available within the bounded wait.

## Orchestrator continuation: the warm matrix

[observed] The orchestrator ran the nine rows after the lane's box closed,
2026-11-03 09:00–10:27Z. It used `raw/ck1dl/measure-orch.py`, a copy of the
lane's `measure.py` queue with the same baseline driver
(`raw/ck1dl/replay-cache-original`), cache, selections and row order. It
differs from the lane's queue in four ways:

- It installed the preserved B sources and artifacts before the real rows,
  and restored A before the selection rows. The final install was A, and
  `validator-layout` is clean in Git.
- It gave N=4 rows a 120 GB admission budget, so that the baseline driver's
  idle-memory deadlock could not fire.
- It had no lane deadline.
- It started at 09:00Z **while the `S6Final.Axioms` catch-up was still
  running**: one `leanchecker` process, one core, 63–64 GB. The machine was
  therefore not idle, and every row's start and end snapshots record this.

Each real row restored the A-only acceptance database before it started.

| Row | Status | Wall s | Floor s | Schedule s | Misses | Kernel s | CP s | Peak GB |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| real, process, N=4 | passed | 183.3 | 32.5 | 149.9 | 2,055 | 545.7 | 17.9 | 33.2 |
| real, process, N=1 | passed | 477.2 | 28.3 | 448.1 | 2,055 | 445.7 | 16.1 | 14.2 |
| real, shared, N=4 | passed | 189.3 | 28.6 | 159.8 | 2,055 | 539.4 | 17.5 | 15.7 |
| layout selection, process, N=4 | passed | 201.6 | 29.1 | 171.7 | 2,061 | 622.9 | 38.1 | 47.6 |
| layout selection, shared, N=4 | passed | 212.4 | 29.1 | 182.5 | 2,061 | 617.4 | 37.4 | 34.7 |
| layout selection, process, N=1 | passed | 555.1 | 28.5 | 525.8 | 2,061 | 523.4 | 33.8 | 21.6 |
| dscan selection, process, N=4 | **failed**: the driver's 90 GB lane cap | 134.6 | 30.1 | — | 10,175 | — | — | 90.1 |
| dscan selection, shared, N=4 | passed | 832.7 | 28.2 | 803.4 | 10,175 | 2,786.8 | 73.8 | 63.9 |
| dscan selection, process, N=1 | passed | 2,431.2 | 27.8 | 2,402.5 | 10,175 | 2,398.7 | 62.5 | 29.2 |

[inferred] What the rows show:

- **Selection versus a real re-layout.** The real re-layout costs less than
  forcing the selection, at N=1 445.7 s against 523.4 s. The difference is
  mostly the two 36 s partition proofs, whose keys a real re-layout does not
  change.
- **Kernel time at N=4.** Summed kernel seconds rise by about 1.22× at N=4
  compared with N=1, from contention.
- **Overhead beyond the floor.** Wall − floor − kernel/4 is 14.4 s (process)
  and 25.8 s (shared) for the 2,055-unit real transition.
- **Memory.** Only shared mode keeps the real re-layout under 32 GB.
- **A new dscan image.** At N=4 it needs shared mode just to finish, and then
  takes 833 s at 64 GB.
