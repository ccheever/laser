# CK1L: built re-layout levers

[observed] Lane sc-ck1l, Studio B. Resumed **2026-11-03 02:17:39 UTC**;
hard stop **06:17:39 UTC**. The previous two-minute attempt supplied the
initial `Indexed`, `FrozenForms`, `Parameterized` sources and protected-source
inventory. No commits, agents, network, clones, remote commands or stash.
Only this new sibling package was changed. Raw evidence: `raw/ck1l/`.

[observed] **1,927 original declarations have structurally identical stored
statement expressions**, including all 940 block decision auxiliaries, their
940 public wrappers, 30 groups, two block assemblies, and all 15 declarations
in `PartitionChecks`. `Audit.lean` also rejects direct use of replaced original
proofs by any safe new declaration and checks every safe new constant's
transitive axiom set. All axioms are standard. The 979 public theorem source
statement spans are byte-identical; auxiliary statements are checked as stored
Expr values, including universe parameters, without normalization.

| [observed] Lever, median of three | Original kernel s / peak GB | Replacement kernel s / peak GB | Factor | Largest replacement unit s |
|---|---:|---:|---:|---:|
| Frozen inventory, all blocks/assembly | 493.809542 / 6.726 | 159.677244 / 6.554 | 3.09× | 1.798191 |
| Indexed partition tables | 112.338146 / 20.823 | 2.679831 / 6.278 | 41.92× | 0.886508 |

[observed] Shared helpers are included in those totals. Their median costs
are **0.569026 s** for the frozen inventory and
parameterized checker, and **0.462769 s**
for the indexed-table definitions, validity/flattening/lookup correspondences
and partition bridges. Family totals add; their helper sets are disjoint.

[observed] Largest replacement addition across all three family repetitions
and substitution: `CheckCostLayout.Blocks.block_0043_decision._proof_1`, **1.798191 s**,
in `local-replacement-2`. Maximum complete replacement-family/substitution sampled RSS:
**6.555 GB**.
The measured proof-shape budget (about 3 s / 8 GB per declaration)
passes.
RSS is a process-tree measurement including imported state and retained
allocations, not a declaration-local heap census; 0.1-second sampling can miss
short peaks. Whole-run replacement peaks bound the observed unit peaks.

[observed] The partition family's largest addition is
`CheckCostLayout.PartitionProofs.order_positions_decision._proof_1`,
0.886508 s.

**Method and proof construction**

[observed] Applied `llp-orient` and `style`; read the root LLP, empty
foundation/current inventory, LLP 0010.002 §§2–3/8, KERNEL-1K in full and its
`project.py`, PROFILE-LAYOUT's selections/graphs, CK1A, CK1Z and CACHE.
The binding experiment constraint is LLP 0010.002 §2: rewrite evaluation,
never statements. The lakefile directly requires only `../validator-layout`.
Its manifest reuses the existing local path closure. No dependency build or
update was requested; every compilation is `lake env lean -o` for an own module.

[observed] `FrozenForms.lean` copies 1k's proposer: the same 192 inventory
records, preserving original private parser constants. `forms_eq` checks the
complete list, including parser functions, by kernel reflexivity;
`decodeFrozen_eq` transports decoding. `Parameterized.lean` abstracts only
the decoder, proves the original instantiation reflexively, and transports
the frozen one by function congruence. The original opaque fallback remains
unchanged; both opaque-only blocks 927 and 932 are included in the measured
940-block family. `generate.py` reads the original block statements and
generates all decision replacements, wrappers and group compositions.

[observed] `Indexed.lean` proves lookup/flattening correspondence for a
balanced table with checked cuts. Three generated 940-entry tables have
leaves of at most eight entries and seven internal decisions per lookup.
Each has a kernel-checked validity fact and a reflexive equality of its
flattened list with the original array's list. No per-index linear-array
bridge is computed. The inverse checks use those indexed getters; positive
lengths use `Array.all_toList`; the physical-order construction scans
`order.toList` sequentially with indexed block lookup. `physical_eq` uses
function congruence, avoiding a repeated concrete linear-lookup bridge.
The normative arrays, decoder, checker definitions, image and headline remain
unchanged. The generated candidate data are not trusted: the kernel checks
their bridges.

[observed] All selected additions, including generated matchers, syntax
support, literal definitions, validity proofs and generic helpers, are charged.
The target of every comparison is exactly `CheckCostLayout`, importing both
the unchanged headline and all replacements. The unchanged repository
`ReplayProfile.lean` times `Kernel.Environment.addDeclCore 0 0`; unselected
dependencies are inserted unchecked. No acceptance-cache entries are written.
This is the CK1A selection-control method, not authenticated warm acceptance.

[observed] Repetitions are serial and interleaved: repetition 1 local
original/replacement then partition original/replacement; repetition 2
partition replacement/original then local replacement/original; repetition 3
repeats repetition 1. No cache flushing or dependency build occurs between
pairs. Every run records its exact argv, start/end uptime, S6/cache process
state and scheduler metadata. `ps` is sandbox-denied; read-only libproc gives
BSD state/RSS and follows descendants of the cache driver in its metadata.
Those external processes were never signalled.

[observed] `run.py` sets `LAKE_JOBS=1 LEAN_NUM_THREADS=1 LEAN_GUARD_GB=40`
and `LEAN_GUARD_JOBS=1`, wraps each Lean command in the required external
guard, and separately samples/enforces a 39.8 GB aggregate tree stop.
There is one own Lean process at a time. GB means 10⁹ bytes.

**Complete paired measurement ledger**

[observed] Each row exited zero. Peak includes import and replay. F is the
existing S6 fresh checker; C lists observed cache Lean PIDs and BSD states.
Raw JSON retains exact UTC and both endpoints, RSS and CPU counters, ledger
tails and metadata paths. BSD `run` does not assert exclusive CPU execution.

| Tag | Kernel s | Wall s | Peak GB | Start uptime | Concurrent state |
|---|---:|---:|---:|---|---|
| `local-original-1` | 485.738941 | 548.537 | 6.726 | 18:30  8 users, load averages: 5.88 5.97 5.69 | F 16368:run; C 34887:run, 34885:run, 34886:run |
| `local-replacement-1` | 159.831112 | 221.882 | 6.552 | 18:39  8 users, load averages: 5.43 6.17 5.97 | F 16368:run; C 34887:run, 34885:run, 34886:run |
| `partition-original-1` | 112.409623 | 174.791 | 20.820 | 18:43  8 users, load averages: 5.74 5.98 5.93 | F 16368:run; C 34887:run, 34885:run, 34886:run |
| `partition-replacement-1` | 2.679831 | 64.957 | 6.273 | 18:46  8 users, load averages: 6.77 6.42 6.12 | F 16368:run; C 34887:run, 34885:run, 34886:run |
| `partition-replacement-2` | 2.738779 | 64.134 | 6.278 | 18:47  8 users, load averages: 5.97 6.26 6.08 | F 16368:run; C 34887:run, 34885:run, 34886:run |
| `partition-original-2` | 111.226697 | 173.153 | 20.832 | 18:48  8 users, load averages: 5.63 6.11 6.03 | F 16368:run; C 34887:run, 34885:run, 34886:run |
| `local-replacement-2` | 159.677244 | 222.790 | 6.554 | 18:51  8 users, load averages: 5.54 5.84 5.92 | F 16368:run; C 34887:run, 34885:run, 34886:run |
| `local-original-2` | 494.500377 | 556.759 | 6.716 | 18:55  8 users, load averages: 5.51 5.71 5.85 | F 16368:run; C 34887:run, 34885:run, 34886:run |
| `local-original-3` | 493.809542 | 556.250 | 6.732 | 19:04  8 users, load averages: 5.52 5.71 5.80 | F 16368:run; C 34887:run, 34885:run, 34886:run |
| `local-replacement-3` | 159.049336 | 222.365 | 6.555 | 19:13  8 users, load averages: 7.45 6.45 6.12 | F 16368:run; C 34887:run, 34885:run, 34886:run |
| `partition-original-3` | 112.338146 | 174.547 | 20.823 | 19:17  8 users, load averages: 6.65 6.37 6.14 | F 16368:run; C 34887:run, 34885:run, 34886:run |
| `partition-replacement-3` | 2.596293 | 64.400 | 6.280 | 19:20  8 users, load averages: 5.92 6.19 6.10 | F 16368:run; C 34887:run, 34885:run, 34886:run |

**Substitution replay and dependency graph**

[observed] The substitution checks all 134 untouched selected units and
every new safe kernel-addition unit; all 1,927 replaced originals are inserted
unchecked. The original 2,061-unit selection is covered exactly. This follows
CK1Z: the same-statement replacements are checked independently while
unchanged consumers still import the original proof names. It is not
`leanchecker --fresh` on a ported tree.

[observed] Substitution: **3,120 checked units,
149.215225 serial kernel s**, **206.239 command s**,
**6.553 GB** peak. Start: 2026-11-03T03:21:20.569585+00:00;
uptime `19:21  8 users, load averages: 5.32 5.96 6.02`; F 16368:run; C 34887:run, 34885:run, 34886:run.
The largest unit in the complete selection is
`CheckCostLayout.Blocks.block_0043_decision._proof_1` at 1.416224 s.

[observed] **Concurrent load changed for substitution:** the cache population
reported `passed` at **03:21:32.488 UTC**, during substitution startup.
Three cache Lean workers are present in the start snapshot and absent at the
end; the S6 checker remains present. `cache-completion.json` pins that ledger
evidence. Substitution's local/partition costs are
133.803785/2.165542 s,
below the paired medians. This faster whole-selection pass is retained as the
measurement it is, without attributing the whole difference to the levers.

[inferred] To price the actual port's graph, `analyze.py` redirects consumers
of the replaced names to their structurally identical replacements, includes
every measured helper node and its stored dependencies, and coalesces Table's
constructor/recursor members into its inductive kernel unit. It independently
checks all untouched selected edges against 0b's graph. The measured weights
give **1.431944 s critical path** and
**37.303806 s max(CP, sum/4) at N=4**.
This is a kernel-work lower bound, excluding import, cache hashing,
scheduling, auditing and build costs; it is not measured four-worker wall time.

| Basis | Serial kernel s | CP s | max(CP, sum/4), s |
|---|---:|---:|---:|
| [observed weights / inferred bound] 0b-warm selection control | 590.949 | 36.651 | 147.737 |
| [inferred] 1k two-lever point projection | 188.1 | 2.42 | 47.0 |
| [observed weights / inferred bound] CK1L substitution | 149.215 | 1.432 | 37.304 |
| [inferred] CK1L paired-weight projection | 175.322 | 1.749 | 43.830 |

[inferred] The paired-weight row substitutes the three-run median for every
new declaration in the same DAG and keeps the 134 untouched declarations at
their substitution-run weights. It is a mixed-load projection, not another
measured replay; it distinguishes the stable paired-family evidence from the
faster substitution pass. `paired-weight-graph.json` records every weight.

[inferred] Relative to 1k's point, the measured-weight N=4 bound differs by
-9.696 s; its stated sensitivity was 35.6–70.4 s.
The 0b comparison spans different concurrent load conditions. The three
within-lane pairs provide the controlled family factors; the historical
graph comparison is not an idle-machine speedup. This lane does not establish
T1's end-to-end 60-second gate or an actual changed-image cache transition.

[inferred] Critical chain (all other graph nodes and fixed boundary edges
are retained in `substitution-graph.json`):

| Declaration | Kernel s |
|---|---:|
| `Layout.Dscan.SliceG.blockHintWord` | 0.003249 |
| `Layout.Dscan.SliceG.blockHint` | 0.000014 |
| `CheckCostLayout.Parameterized.searched` | 0.000009 |
| `CheckCostLayout.Blocks.block_0043_decision._proof_1` | 1.416224 |
| `CheckCostLayout.Blocks.block_0043_decision` | 0.000035 |
| `CheckCostLayout.Blocks.block_0043` | 0.011217 |
| `CheckCostLayout.Blocks.group_01` | 0.000430 |
| `CheckCostLayout.Blocks.all_blocks` | 0.000385 |
| `CheckCostLayout.Blocks.blocks_checked` | 0.000121 |
| `Layout.Dscan.SliceG.structural_checked` | 0.000157 |
| `Layout.Dscan.SliceG.proof` | 0.000053 |
| `Layout.Dscan.SliceG.lexer_layout_refines` | 0.000038 |
| `Layout.Dscan.lexer_layout_dscan_refines` | 0.000011 |

**Port scope and price**

[inferred] A concrete port keeps the helper namespace below `Layout` and
adds the frozen inventory/decoder and parameterized-checker files, the generic
indexed table, three generated literal tables and partition bridges under
`validator-layout/Layout/Dscan/SliceG/`. It changes proof bodies/imports in
`Blocks00.lean`–`Blocks29.lean` and `PartitionChecks.lean`, and updates
`Build.py`'s explicit order (its historical deadline also needs renewal).
The block assembly may keep its original source and original public theorem
names; the sibling spike re-proves it for complete family measurement.
The generator must emit the new helpers and preserve the 979 source statement
spans. No edit to `Map.lean`, image words, decoder definitions, `Refines`,
`Program.validate` or headline statements is needed.

[observed] `Validator.S3.SourceAudit` discovers and hashes every Lean source
in contributing local roots; the layout integration audit calls that
Kernel-source audit. The receipt inventory in `affected-receipts.json` finds
221 current `validator-layout/` paths in each of
`showcase/lexer/arm-d/image/layout/literal-receipt.json` and
`showcase/lexer/arm-d/image/s6/audit-receipt.json`.

[inferred] A port rebuilds the layout integration/SourceAudit snapshots and
downstream S6Final objects, runs `laser audit layout --refresh` (literal and
audit receipts, statement pins, admissions, implementation and Kernel-source
audits), then `laser audit s6 --refresh` (shared S6 receipt and source inventory).
The layout audit receipt is
`showcase/lexer/arm-d/image/layout/audit-receipt.json`. The earlier image
receipts do not hash this downstream package. The normal fresh S6Final record
must rerun after the port under existing policy; the concurrently running
pre-port catch-up cannot certify changed proofs. This spike refreshes no receipts.

[inferred] Price: **1–2 lane-hours** to port the proved helpers, generator and
imports; **1 further lane-hour** to rebuild/recheck the concrete port and
refresh receipts, plus the fresh S6Final replay's several hours of machine
time. Allow **2–3 lane-hours total**, plus the serial fresh record at its
separately measured duration; that whole-closure run is outside the lane-hour
estimate and its completion time is not established here. These are estimates,
not a measured port. No lever was stopped for a
false or obstructed correspondence.

**Exact commands and validation**

[observed] From this package directory, own-module build order:

```sh
python3 generate.py
python3 build.py CheckCostLayout.Indexed CheckCostLayout.FrozenForms CheckCostLayout.Parameterized
python3 build.py CheckCostLayout.BlocksTable CheckCostLayout.OrderTable CheckCostLayout.PositionsTable
python3 build.py CheckCostLayout.PartitionBridge CheckCostLayout.PartitionProofs CheckCostLayout.Partitions
python3 - <<'PY'
from build import build
for i in range(30):
    build(f'CheckCostLayout.Blocks{i:02d}')
build('CheckCostLayout.Blocks')
build('CheckCostLayout')
build('CheckCostLayout.Audit')
PY
python3 replay.py --deps
python3 replay.py
python3 replay.py --substitution
python3 analyze.py
python3 validate.py
python3 report.py
```

[observed] Replays expand to the following exact form; `run.py` records the
absolute guard/log paths and forces package cwd. Existing measurement tags
are rejected instead of overwritten. The lane deadline is enforced by the
runner; reproductions after it must explicitly set a new deadline in `run.py`.

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 LEAN_GUARD_GB=40 LEAN_GUARD_JOBS=1 \
python3 /Users/ccheever/projects/laser-lanes/_orch/lean-guard.py \
  ../raw/ck1l/local-original-1.log \
  lake env lean --run ../showcase/checking/ReplayProfile.lean CheckCostLayout \
  select:../raw/ck1l/local-original.selection ../raw/ck1l/local-original-1.tsv
```

[observed] Selection files, all per-addition TSVs, module inventory, dependency
export, statement-pair mapping, graph, result JSON, input hashes and start/end
process snapshots are under ignored `raw/ck1l/`. Failed compile trials are
excluded from timings. An early `physical_eq` simplifier trial's build tag
was reused before overwrite protection; its terminal diagnostic is described
in `worklog.md`, not presented as a preserved raw log.

[observed] Preservation checks: 9,273 source
hashes and 16,709 existing olean size/mtime
records unchanged; deterministic generation; 979
byte-identical public source statement spans; all 1927
structural statement pairs pass; no forbidden Lean source constructs.
Largest delivered file: 336 lines at validation.
Python source syntax checks pass. `validation.json` pins delivered sources,
selection and the unchanged profiler.

[observed] Final `npm run check`: exit 0, 4.903 s. The temporary index/object store includes every deliverable; the real index is unchanged. Full output is `check-final.log`.

```sh
GIT_INDEX_FILE="$PWD/raw/ck1l/check.index" \
GIT_OBJECT_DIRECTORY="$PWD/raw/ck1l/check-objects" \
GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects \
npm run check
```

[observed] Handoff 2026-11-03T03:30:06.819974+00:00, before the hard stop. Maximum sampled own tree RSS across guarded commands: 20.832 GB. All recorded commands have exited; no own Lean process remains. The real Git index is unchanged. No commit was made.
