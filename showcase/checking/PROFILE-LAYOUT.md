# Layout-dscan warm checking and declaration graph

[observed] Stage 0b-warm, lane sc-cc0w, Studio B. Start 2026-11-02
23:14:09 UTC; hard stop 2026-11-03 01:14:09 UTC. Target
`Layout.Dscan.Integration.Axioms`, headline
`Layout.Dscan.lexer_layout_dscan_refines`. **Partial result: selection graphs,
complete control costs and term inspections are available; authenticated cache
population did not finish within the time box, so the four warm rows and
build-to-authenticated-accept remain unmeasured.** Raw evidence and the local cache
are under root-ignored `raw/cc0w/`. No validator sources, package builds,
network, agents, stashes or commits are used.

[observed] Governing context: repository rules/scope, root LLP and
`llp-orient`, [LLP 0010.002](../../llp/0010.002-cheap-checking.plan.md)
§§1–3/8, [PROFILE.md](PROFILE.md), [CACHE.md](CACHE.md), and
[CACHE-1E.md](CACHE-1E.md). Foundation is empty. This is a measurement of the
existing proofs and cache, with no change to replay policy.

[observed] At launch the build ledger ended with `23:09:52 end
validator-layout exit=0` followed by `23:10:33 start validator-s6final`.
No `raw/cc0b/s6final-fresh.*` files existed. Every run records full start/end
uptime, the build ledger, S6Final build tail and fresh-replay file tails.

[observed] Setup copied 1e's authenticated final-source cache with SQLite's
backup API and its mode-0600 authentication secret. Its final-source promotion
was recorded at 23:14:10 UTC. A target population run checks all additional
misses; imported inventory alone never grants kernel acceptance. Population
used N=3, then N=4, N=2 and N=4 with fresh workers, a 75 GB admission
budget and a 77.5 GB lane RSS stop. The requested warm rows are per-process
mode at N=1 and N=4. Every worker uses the
required guard, `LAKE_JOBS=1 LEAN_NUM_THREADS=1`, `LEAN_GUARD_GB=90`.

## Method and selections

[inferred] The two boundaries are another layout of the same frozen dscan
image, and a changed dscan image plus its downstream layout evidence.
Following PROFILE.md, seed independently quoted image inputs and follow the
reverse graph of stored constant references. Keep fixed predecessor images,
source semantics and generic mathematics cached. The exact safe selections are:

| Boundary | File | Constants | Kernel units | Declaration modules |
|---|---|---:|---:|---:|
| [inferred] Another layout, same dscan | `layout-image.selection` | 2,061 | 2,061 | 45 |
| [inferred] New dscan plus layout | `dscan-layout-image.selection` | 10,383 | 10,175 | 808 |

[observed] The previous conservative `layout-image.selection` was **replaced**
with exact declaration names. It matched 2,208 constants / 2,204 safe units;
the replacement removes 143 safe units and adds none. Removed units include
reusable finite-range and generic map-lookup helpers, the fixed old-image
getter, and the metaprogram's name-only `imageExpr`. The old file is preserved
as `raw/cc0w/layout-image-stage0.selection`; the complete difference is in
`selections.json`.

[observed] Re-layout seeds are the nine safe declarations in
`Layout.Dscan.SliceG.Words`, `.Map` and `.Hint`: `wordChunks`, `words`,
`blocks`, `order`, `positions`, `map`, `candidate`, `blockHintWord` and
`blockHint`. Reverse stored references include the block checks, partition,
suffix, getter/flattening facts, applied theorem and integration literal pins.
`Layout.Dscan.headline` remains unselected; the applied
`lexer_layout_dscan_refines` is selected.

[inferred] A new dscan means the same source and fixed predecessor image,
with analogous four image-transfer stages and a downstream layout. It does
not price arbitrary new source or changed upstream S3 allocation. Additional
seeds cover stages 1–4, code-prefix and changed-range metadata, site addresses,
source pool address, image digest, independently quoted instruction/path/home
and analysis tables in both dscan and layout, and SliceG's pinned old words.
The new-dscan boundary keeps the current fixed-predecessor source windows
and source-analysis proposals. Moving those windows changes this reuse
boundary; the larger pre-review candidate is retained in raw data.
There are 123 additional seed names: 24 quotation outputs, 86 literal
instruction/path/home definitions, four site records and nine explicit image
inputs. The source review excludes 59 quotation outputs derived solely from
the fixed `SShape` predecessor: stage-0 `inline_code%`/`helper_code%`,
`one_target_instruction%` (which reads `SShape.Certificate.target`), and five
source-only typing/origin/replay proposals. Their stored dependencies are still
followed normally; exclusion from the seed set does not suppress actual
references to changed dscan data. This removes 1,562 units from the initial
conservative candidate set. `fixed_predecessor_seed_exclusions` in
`selections.json` records every exclusion. Literal plans are conservatively
seeded even where a smaller edit
could preserve them. The selection is reverse-closed and includes the frozen
universal layout headline; re-layout is a strict subset.

[observed] Both sets exclude `LaserFragment.program_contract._proof_1_1`
and `Validator.Lower.FragmentV1Alloc.lexerLabels17_eq._proof_1_1`.
The frozen IR contract and S3 predecessor-label evidence remain cached.
`Layout.Dscan.Integration.Axioms` imports no `SDscan.Integration.*` or
`SDscan.Audit` modules; dscan's separate integration commands are outside
this target's measured closure.

[observed] `raw/cc0w/make-selections.py` regenerates the files from the
HMAC-verified bound inventory, using the actual imported module ownership.
`selections.json` lists every seed, its source/line where applicable, every
unit and boundary assertion. Mutual inductives include all family members;
that accounts for the constants/units difference. Exact-name matching avoids
the hygienic-name round-trip problem documented in PROFILE.md.

## Measurements

[observed] **No authenticated warm row completed.** The initial lookup found 230,056 authenticated hits and 104,095 misses in 334,151 kernel units. Population was still checking fixed predecessor proofs at the measurement cutoff. It is not permissible to accept those misses from imported inventory or from the supplementary PROFILE controls. The signed cache retains only genuine completed `addDeclCore` acceptance records. This is a time-censored bootstrap, not a measured warm result.

| Requested warm row | Wall / phases / kernel / CP / RSS | Uptime; catch-up state |
|---|---|---|
| layout, N=1 | not run: population incomplete; no warm estimate substituted | not run; see population ledger below |
| layout, N=4 | not run: population incomplete; no warm estimate substituted | not run; see population ledger below |
| dscan, N=1 | not run: population incomplete; no warm estimate substituted | not run; see population ledger below |
| dscan, N=4 | not run: population incomplete; no warm estimate substituted | not run; see population ledger below |

[observed] The imported manifest has 9,483 modules, 14,195 physical olean parts and 348,460 constants. The first population exported 5,760 changed canonical parts (2,739,495,392 bytes). Every population invocation passed the bound-inventory check and full audit: 155,834 reachable constants; axioms `propext`, `Classical.choice`, `Quot.sound`; zero violations. Import flag scan: 1,295; closure flag scan: 295. Both selections passed independent reverse-closure validation.

### Population ledger

[observed] Every row below is population, not selection-warm replay. Completed checks include uncommitted work subsequently rolled back and rechecked; their time remains charged. The first three invocations deliberately yielded using the invalid-FIFO-request mechanism documented by CACHE-1E, freeing retained worker snapshots. Their `unknown request` errors are controller yields. The last invocation stops at the time cutoff. No failed or interrupted call grants acceptance. `meta.json`, events and lane RSS logs retain every invocation.

| Invocation / N | Wall s | Initial hits / misses | Completed calls / kernel s | Total sampled peak GB | Outcome | Start → end uptime; catch-up state |
|---|---:|---:|---:|---:|---|---|
| `layout-populate` / 3 | 750.821 | 230,056 / 104,095 | 8,081 / 1205.108 | 55.346 | yield (unknown request) | 15:14  8 users, load averages: 3.10 4.31 4.58; 23:10:33 start validator-s6final; fresh files absent → 15:27  8 users, load averages: 4.61 4.28 4.20; 23:10:33 start validator-s6final; fresh files absent |
| `layout-populate-resume` / 4 | 1148.469 | 238,120 / 96,031 | 15,618 / 4448.859 | 72.776 | yield (unknown request) | 15:27  8 users, load averages: 4.61 4.28 4.20; 23:10:33 start validator-s6final; fresh files absent → 15:46  8 users, load averages: 5.91 5.92 5.46; 23:10:33 start validator-s6final; fresh files absent |
| `layout-populate-resume2` / 2 | 2746.576 | 253,736 / 80,415 | 983 / 5433.773 | 50.745 | yield (unknown request) | 15:46  8 users, load averages: 5.91 5.92 5.46; 23:10:33 start validator-s6final; fresh files absent → 16:32  8 users, load averages: 3.68 4.26 4.73; 00:17:44 start s6final-fresh; s6final-fresh.log:0B, s6final-fresh.out:0B |
| `layout-populate-resume3` / 4 | 1172.458 | 254,632 / 79,519 | 632 / 4536.299 | 44.884 | TimeoutError('lane deadline reached') | 16:48  8 users, load averages: 2.88 2.83 3.32; 00:17:44 start s6final-fresh; s6final-fresh.log:0B, s6final-fresh.out:0B → 17:08  8 users, load averages: 5.72 5.90 5.23; 00:17:44 start s6final-fresh; s6final-fresh.log:0B, s6final-fresh.out:0B |

[observed] The first yield rolled back 17 completed calls / 313.562 kernel s; `population-rollback.json` names them. Later yield/timeout work is likewise charged in wall and successful-call totals rather than reported as warm replay. The cache is reusable for continuation, but it is not fully populated for this target.

[observed] Final read-only HMAC/key/identity/member/schema verification: **255,144 authenticated hits / 79,007 remaining units**, of 334,151. `cache-final-validation.json` records the lookup reasons; `cache-remaining-units.txt` names the remaining units. No acceptance entries were created by this validation.

[observed] Measured population setup phases (seconds; each row carries its load/catch-up snapshot):

| Invocation | Startup (import within) | Olean hash | Bound inventory | Changed export (Lean within) | Keys | Full audit | Selection | Lookup | Floor | Uptime; catch-up state |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `layout-populate` | 3.864 (1.772) | 3.899 | 1.668 | 312.532 (120.677) | 9.965 | 0.347 | 0.000 | 4.131 | 340.841 | 15:14  8 users, load averages: 3.10 4.31 4.58; 23:10:33 start validator-s6final; fresh files absent |
| `layout-populate-resume` | 3.963 (1.772) | 3.655 | 2.296 | 0.089 (0.000) | 10.086 | 0.349 | 0.000 | 4.423 | 29.116 | 15:27  8 users, load averages: 4.61 4.28 4.20; 23:10:33 start validator-s6final; fresh files absent |
| `layout-populate-resume2` | 3.743 (1.622) | 3.562 | 2.169 | 0.089 (0.000) | 9.867 | 0.360 | 0.000 | 4.539 | 28.646 | 15:46  8 users, load averages: 5.91 5.92 5.46; 23:10:33 start validator-s6final; fresh files absent |
| `layout-populate-resume3` | 4.005 (1.767) | 3.693 | 2.238 | 0.092 (0.000) | 9.751 | 0.346 | 0.000 | 4.422 | 28.918 | 16:48  8 users, load averages: 2.88 2.83 3.32; 00:17:44 start s6final-fresh; s6final-fresh.log:0B, s6final-fresh.out:0B |

[observed] Import is part of startup and Lean export is part of changed-export wall, so the parenthesized values must not be added again. Floor is the driver’s pre-worker elapsed wall. Population wall minus floor includes worker startup, scheduling, installs, checking, persistence and interrupted work; failed invocations do not have a complete warm phase decomposition.

### Build-to-accept

[observed] Existing build evidence was read without running Lake: `raw/cc0b/validator-layout-2.out` records 1,645.3 s / 17.769 GB; `validator-dscan-2.out` records 4,817.9 s / 25.233 GB. SliceG’s 45 module timers sum to 746.8 s in the current layout log; integration adds 159.9 s, including the 153 s audit. PROFILE.md’s earlier 664.01 s / 17.76 GB SliceG observation is from a separate 2026-11-01 session.

[inferred] The rebuild estimate follows reverse **source imports** from modules containing changed declarations, including consumers whose own safe units do not change. It sums the existing rounded serial Lake module timers. This is not a measured incremental build of a changed image. All relevant timers exist; `build-costs.json` records modules and source log tags.

| Image boundary | Rebuilt modules | Existing module timer sum s [inferred] | Authenticated N=1 / N=4 build-to-accept | Historical load/catch-up evidence |
|---|---:|---:|---|---|
| Same dscan, new layout | 49 | 907.1 | unmeasured / unmeasured | uptime not retained in original build logs; builds precede S6Final fresh |
| New dscan plus layout | 1,141 | 5687.8 | unmeasured / unmeasured | uptime not retained in original build logs; builds precede S6Final fresh |

[inferred] A build-to-accept estimate requires `module timer sum + measured authenticated warm wall`. The missing warm matrix prevents reporting that cost today. For graph projection only, the conditional build-plus-kernel-work subtotals below exclude the cache floor, import, scheduler/install/persistence overhead, audit/export changes and proof-shape changes; they are not merge-time measurements.

| Boundary | Build + N=1 control kernel s [inferred] | Build + max(CP, sum/4) s [inferred] | Control uptime; catch-up state |
|---|---:|---:|---|
| layout | 1498.049 | 1054.837 | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| dscan | 8268.845 | 6333.061 | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |

### Supplementary selection-only controls

[observed] The first dscan control stopped at 00:28:40 UTC when combined profile/population memory reached **75.021 GB**, including a 300 MB controller allowance. It completed 5,502 selected kernel additions. After population yielded, a fresh control completed the remaining 4,673 units. The composite graph has exactly one successful cost per selected unit and retains its source invocation. Both invocation walls, interrupted work and repeated startup are charged. No control writes cache entries.

[observed] The orchestrator ledger records `00:17:44 end validator-s6final exit=0` and `00:17:44 start s6final-fresh`; its `.log` and `.out` files exist. All 14,195 target olean parts matched their initial SHA-256 hashes before the continuation. No package rebuild was run by this lane.

[observed] The controls use PROFILE.md’s unchanged `ReplayProfile.lean`, with unselected dependencies inserted unchecked. They provide declaration costs, term-inspection choices and a graph model, while authenticated fixed-proof population remains incomplete. They do not provide 1e warm acceptance.

[observed] Every Lean command runs through the required external guard with `LAKE_JOBS=1 LEAN_NUM_THREADS=1`. Cache workers have `LEAN_GUARD_GB=90`; selection-only controls and inspections have 32 GB guards. The lane sampler and combined control monitor stop only this lane’s recorded process trees. Full uptime/build-ledger/fresh-file snapshots are retained for every invocation.
<!-- CONTROLS -->

[observed] Completed supplementary controls below use the unchanged PROFILE harness. Unselected declarations are inserted unchecked to model fixed accepted dependencies; no acceptance records are written. These are not authenticated 1e warm runs. Exact selected-unit coverage and DAG costs were independently validated.

| Selection / N | Units | Kernel / serial sum s | Command s | Critical path s | Peak process / sampled tree GB | Uptime; catch-up state |
|---|---:|---:|---:|---:|---:|---|
| layout / 1 | 2,061 | 590.949 | 650.519 | 36.651 | 20.739 / 20.825 | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| dscan / 1 | 10,175 | 2581.045 | 2687.874 | 68.948 | 27.823 / 27.909 | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |

[observed] Kernel-only times sum current-run `addDeclCore` calls. Command wall additionally includes import, traversal of the full environment, unchecked insertion, event output and shutdown. The separate combined RSS logs include this control, the concurrent two-worker population and a 300 MB allowance for controllers. They enforce the lane limit. Every row retains full start/end uptime and catch-up snapshots.

[observed] Control phase split uses differences within Lean’s monotonic clock. Import includes the first one-second sampling pause; inventory includes the second. Replay-other includes traversal, unchecked fixed insertion and event work outside kernel timers. Other-command is startup/shutdown outside these marked intervals. These are PROFILE control phases.

| Control | Import interval s | Inventory interval s | Kernel s | Replay-other s | Other-command s | Uptime; catch-up state |
|---|---:|---:|---:|---:|---:|---|
| layout-kernel-profile | 2.355 | 35.974 | 590.949 | 20.044 | 1.197 | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| dscan-kernel-profile | 2.380 | 35.246 | 1776.645 | — interrupted | — interrupted | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| dscan-rest-kernel-profile | 2.275 | 33.331 | 804.399 | 18.472 | 1.148 | 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |

[observed] The interrupted first dscan call has no `replay_end` or inner command exit; its successful kernel sum is retained, and all unfinished work remains charged in wrapper wall. The successful Lean commands report `command_rc=0`. Their outer `/usr/bin/time -l` wrapper reports exit 1 because `sysctl kern.clockrate` is denied; the inner `wait4` result and local RSS samples provide resource measurements. `control-resources.json` retains these distinct exits, interval marks and process-tree peaks.

[observed] Individual dscan control invocations (wall includes the interrupted first call; completed kernel cost excludes that unfinished call):

| Invocation | Completed units | Kernel s | Charged wrapper s | Exit | Uptime; catch-up state |
|---|---:|---:|---:|---|---|
| `dscan-kernel-profile` | 5,502 | 1776.645 | 1827.725 | 143 | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `dscan-rest-kernel-profile` | 4,673 | 804.399 | 860.149 | 0 | 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |

[observed] The dscan row, when present, combines two N=1 controls after the first was stopped by the combined memory cap. Its wall is the charged sum of both wrapper invocations, including interrupted work; each selected unit has exactly one successful kernel measurement. Both invocation load records and actual exits are retained in `profile-analysis.json`. It is not a single uninterrupted command wall.

[inferred] The control graph gives a kernel-work lower bound for four workers of max(critical path, serial sum/4), excluding every cache/scheduler phase. It does not give a measured N=4 wall time.

| Selection | max(CP, sum/4) s [inferred] | Cost source | Uptime; catch-up state |
|---|---:|---|---|
| layout | 147.737 | `layout-PROFILE.selection-graph.json` | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| dscan | 645.261 | `dscan-PROFILE.selection-graph.json` | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |

### layout: top 30 and critical path

[observed] All declaration rows inherit this control run: 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent. RSS is the maximum process sample during that declaration’s flushed begin/end interval; it includes retained allocations. Missing samples are —. Family labels are inferred.

| Declaration | Kernel s | Sampled process GB | Family [inferred] | Source invocation | Uptime; catch-up state |
|---|---:|---:|---|---|---|
| `Layout.Dscan.SliceG.positions_order._proof_1` | 36.638264 | 20.385 | Partition/permutation | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.order_positions._proof_1` | 36.427026 | 20.385 | Partition/permutation | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.new_chain._proof_1` | 17.462954 | 20.385 | Partition/permutation | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.blocks_positive._proof_1` | 17.426320 | 20.385 | Partition/permutation | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0043._proof_1` | 2.077999 | 6.284 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0314._proof_1` | 1.493840 | 5.978 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0631._proof_1` | 1.466886 | 6.284 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0923._proof_1` | 1.442480 | 6.284 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0291._proof_1` | 1.438682 | 6.035 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0112._proof_1` | 1.360115 | 6.040 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0080._proof_1` | 1.359365 | 6.284 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0109._proof_1` | 1.296949 | 6.284 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0045._proof_1` | 1.239288 | 6.284 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0070._proof_1` | 1.227802 | 6.284 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0102._proof_1` | 1.227744 | 6.284 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0055._proof_1` | 1.212011 | 6.044 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0773._proof_1` | 1.126342 | 6.044 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0089._proof_1` | 1.107206 | 6.284 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0085._proof_1` | 0.981818 | 6.284 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0470._proof_1` | 0.963826 | 6.285 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0049._proof_1` | 0.939227 | 6.044 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0392._proof_1` | 0.874100 | 6.044 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0488._proof_1` | 0.861800 | 6.284 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0004._proof_1` | 0.854936 | 6.035 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0935._proof_1` | 0.854182 | 6.285 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0499._proof_1` | 0.851083 | 6.284 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0000._proof_1` | 0.843839 | 6.035 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0054._proof_1` | 0.832395 | 6.044 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0740._proof_1` | 0.830642 | 6.284 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.block_0121._proof_1` | 0.786083 | 5.129 | Local blocks | layout-kernel-profile | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |

[observed] Family totals from the same control data; grouping names are inferred. Each row inherits the invocation context above.

| Family [inferred] | Units | Kernel s | Share | Uptime; catch-up state |
|---|---:|---:|---:|---|
| Local blocks and assembly | 1,912 | 468.409 | 79.26% | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| Partition/permutation | 15 | 108.053 | 18.28% | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| Suffix | 57 | 12.178 | 2.06% | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| Other | 39 | 1.429 | 0.24% | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| Integration literal pins | 16 | 0.464 | 0.08% | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |
| Words/getters | 22 | 0.414 | 0.07% | 15:47  8 users, load averages: 4.56 5.56 5.35; 23:10:33 start validator-s6final; fresh files absent |

[observed] Critical path 36.651106 s, in dependency order:

- `Layout.Dscan.SliceG.order` — 0.001016 s.
- `Layout.Dscan.SliceG.positions_order._proof_1` — 36.638264 s.
- `Layout.Dscan.SliceG.positions_order` — 0.000142 s.
- `Layout.Dscan.SliceG.permuted` — 0.011313 s.
- `Layout.Dscan.SliceG.partitions_checked` — 0.000081 s.
- `Layout.Dscan.SliceG.structural_checked` — 0.000182 s.
- `Layout.Dscan.SliceG.proof` — 0.000061 s.
- `Layout.Dscan.SliceG.lexer_layout_refines` — 0.000036 s.
- `Layout.Dscan.lexer_layout_dscan_refines` — 0.000011 s.

[inferred] Top-30 families: Partition/permutation, Local blocks.

### dscan: top 30 and critical path

[observed] All declaration rows inherit this control run: 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present. RSS is the maximum process sample during that declaration’s flushed begin/end interval; it includes retained allocations. Missing samples are —. Family labels are inferred.

| Declaration | Kernel s | Sampled process GB | Family [inferred] | Source invocation | Uptime; catch-up state |
|---|---:|---:|---|---|---|
| `SDscan.Split.Quote.Dead.checked_last._proof_1` | 68.740140 | 25.390 | Quote deadness/liveness | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.Split.Quote.source_checked_7._proof_1` | 63.661427 | 27.001 | Quote source certificates | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.static._proof_1` | 61.535386 | 25.398 | Dscan image/static metadata | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.Split.Quote.Dead.checked_first._proof_1` | 54.237589 | 20.801 | Quote deadness/liveness | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.Split.Quote.source_checked_6._proof_1` | 53.985640 | 27.001 | Quote source certificates | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.Split.Quote.source_checked_5._proof_1` | 44.846975 | 25.399 | Quote source certificates | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.Split.Quote.source_checked_4._proof_1` | 39.100186 | 25.399 | Quote source certificates | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.Split.Quote.source_checked_8._proof_1` | 34.492420 | 25.399 | Quote source certificates | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.order_positions._proof_1` | 33.431924 | 20.396 | Partition/permutation | dscan-rest-kernel-profile | 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| `Layout.Dscan.SliceG.positions_order._proof_1` | 33.345911 | 20.396 | Partition/permutation | dscan-rest-kernel-profile | 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| `SDscan.Split.Quote.source_checked_3._proof_1` | 33.285138 | 27.001 | Quote source certificates | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.Split.Quote.ScanAgree.more` | 29.212455 | 20.744 | Quote.LocalLoop | dscan-rest-kernel-profile | 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| `SDscan.Split.Quote.ScanRelation.more` | 28.893790 | 27.058 | Quote.CommonLoop | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.Split.Quote.ready_chunks._proof_1` | 28.011781 | 17.972 | Quote.ReadyChecks | dscan-rest-kernel-profile | 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| `SDscan.Split.Quote.source_checked_2._proof_1` | 27.555435 | 25.399 | Quote source certificates | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.Split.HelperIdent.unchanged_chunks._proof_1` | 24.997488 | 14.964 | HelperIdent.LocalImage | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.Split.Quote.FramePointer.checked_last._proof_1` | 19.848744 | 27.002 | Quote.FramePointer.Check1 | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.WordTransport.checked._proof_1` | 18.206635 | 27.195 | Word transport | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.Split.Quote.source_checked_1._proof_1` | 17.129330 | 25.399 | Quote source certificates | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.Split.Quote.RootEnd.callbacks_checked._proof_1` | 16.637347 | 27.031 | Quote.RootEnd.PublicScope | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.Split.Quote.MemoryPremises.callbacks_checked._proof_1` | 16.443116 | 27.004 | Quote.MemoryPremises.Data | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `Layout.Dscan.SliceG.new_chain._proof_1` | 16.356845 | 20.396 | Partition/permutation | dscan-rest-kernel-profile | 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| `Layout.Dscan.SliceG.blocks_positive._proof_1` | 15.818321 | 20.396 | Partition/permutation | dscan-rest-kernel-profile | 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| `SDscan.Split.Quote.limit_chunks._proof_1` | 15.769886 | 27.009 | Quote.LimitChecks | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.Split.Quote.ReadSites.edges_checked._proof_1` | 15.141196 | 27.004 | Quote.ReadSites.Data | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.Split.Quote.RootGuard.edges_checked._proof_1` | 13.908159 | 27.031 | Quote.RootGuard.Data | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.Split.Quote.FramePointer.checked_first._proof_1` | 13.601172 | 27.002 | Quote.FramePointer.Check0 | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.Split.Quote.Trim.entries_checked._proof_1` | 12.717533 | 27.011 | Quote frame/trim certificates | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.Split.Quote.link_chunks._proof_1` | 12.645857 | 27.003 | Quote.LinkChecks | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |
| `SDscan.Split.Quote.source_home_chunks._proof_1` | 12.539575 | 27.004 | Quote.SourceHomeChecks | dscan-kernel-profile | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent |

[observed] Family totals from the same control data; grouping names are inferred. Each row inherits the invocation context above.

| Family [inferred] | Units | Kernel s | Share | Uptime; catch-up state |
|---|---:|---:|---:|---|
| Other quote checks and bridges | 2,105 | 508.677 | 19.71% | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| Layout local blocks and assembly | 1,913 | 415.474 | 16.10% | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| Quote source certificates | 21 | 323.462 | 12.53% | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| Line root metadata | 157 | 258.452 | 10.01% | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| Other dscan/layout | 1,636 | 184.459 | 7.15% | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| Layout typing chunks | 84 | 167.590 | 6.49% | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| Line demand certificates | 157 | 144.194 | 5.59% | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| Quote deadness/liveness | 15 | 122.987 | 4.77% | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| Layout partition/permutation | 15 | 99.046 | 3.84% | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| Layout SliceR word/read facts | 143 | 84.169 | 3.26% | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| Helper identity certificates | 1,531 | 81.768 | 3.17% | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| Dscan image/static metadata | 15 | 62.296 | 2.41% | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| Other line certificates | 1,197 | 56.905 | 2.20% | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| Inline identity certificates | 1,075 | 29.929 | 1.16% | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| Word transport | 6 | 18.208 | 0.71% | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| Layout words/getters | 32 | 12.217 | 0.47% | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| Layout suffix | 57 | 10.780 | 0.42% | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |
| Integration literal pins | 16 | 0.432 | 0.02% | 15:58  8 users, load averages: 5.24 5.36 5.26; 23:10:33 start validator-s6final; fresh files absent → continuation 16:34  8 users, load averages: 2.15 3.57 4.41; 00:17:44 start s6final-fresh; fresh files present |

[observed] Critical path 68.947688 s, in dependency order:

- `SDscan.Split.Quote.Dead.model` — 0.001797 s.
- `SDscan.Split.Quote.Dead.code` — 0.000076 s.
- `SDscan.Split.Quote.Dead.next` — 0.000087 s.
- `SDscan.Split.Quote.Dead.check` — 0.000099 s.
- `SDscan.Split.Quote.Dead.chunk` — 0.000033 s.
- `SDscan.Split.Quote.Dead.checked_last._proof_1` — 68.740140 s.
- `SDscan.Split.Quote.Dead.checked_last` — 0.000087 s.
- `SDscan.Split.Quote.Dead.checked` — 0.000229 s.
- `SDscan.Split.Quote.dead_point_checked` — 0.000322 s.
- `SDscan.Split.Quote.callee_lr_step` — 0.167367 s.
- `SDscan.Split.Quote.source_callee_lr` — 0.000480 s.
- `SDscan.Split.Quote.saved_quote_step` — 0.003412 s.
- `SDscan.Split.Quote.source_saved_quote_return` — 0.000148 s.
- `SDscan.Split.Quote.source_quote_saved` — 0.000312 s.
- `SDscan.Split.Quote.source_entry_of_limit` — 0.000225 s.
- `SDscan.Split.Bridge.quote_source_facts` — 0.000127 s.
- `Layout.Dscan.SlicePR.QuoteReads.completed_path` — 0.000829 s.
- `Layout.Dscan.SlicePR.QuoteReads.prefix_reads` — 0.000423 s.
- `Layout.Dscan.SlicePR.LineReads.source_guard` — 0.000462 s.
- `Layout.Dscan.SlicePR.LineReads.ordinary_guard` — 0.000365 s.
- `Layout.Dscan.SlicePR.LineReads.replay_bounded` — 0.002786 s.
- `Layout.Dscan.SlicePR.LineReads.completed_path` — 0.000572 s.
- `Layout.Dscan.SlicePR.old_completed_policy` — 0.018373 s.
- `Layout.Dscan.SlicePR.prefix_joint_guard` — 0.000479 s.
- `Layout.Dscan.SlicePR.prefix_invariants` — 0.002265 s.
- `Layout.Dscan.SlicePR.proof` — 0.006149 s.
- `Layout.Dscan.slices_proved` — 0.000035 s.
- `Layout.Dscan.lexer_layout_dscan_refines` — 0.000009 s.

[inferred] Top-30 families: Quote deadness/liveness, Quote source certificates, Dscan image/static metadata, Partition/permutation, Quote.LocalLoop, Quote.CommonLoop, Quote.ReadyChecks, HelperIdent.LocalImage, Quote.FramePointer.Check1, Word transport, Quote.RootEnd.PublicScope, Quote.MemoryPremises.Data, Quote.LimitChecks, Quote.ReadSites.Data, Quote.RootGuard.Data, Quote.FramePointer.Check0, Quote frame/trim certificates, Quote.LinkChecks, Quote.SourceHomeChecks.

[observed] `InspectTerms.lean` inspected the actual layout-control top three in `layout-profile-top3.log`, with command exit 0. `positions_order._proof_1` and `order_positions._proof_1` each have a `List.all (List.range 940)` Boolean equality type, involving the two literal arrays, `Option.bind`, optional array lookup and Nat equality. Their stored values apply `of_decide_eq_true` and end in `Eq.refl Bool true`. `new_chain._proof_1` has type `chain Block.newStart Block.newWords 0 (map.physical) 4266 = true`, with the same decide/reflexivity proof shape.

[inferred] Conversion checking forces those concrete inverse-map and physical-chain computations. The term sketches and references establish the work being demanded; they do not assign time to individual array, Nat, or list reductions. Those operation counts remain stage 1k's diagnosis. Sampled process RSS can retain earlier allocations and does not establish an isolated heap requirement for every subsequent declaration.

[observed] `InspectTerms.lean` inspected the actual composite dscan top three in `dscan-profile-top3.log`, command exit 0. `SDscan.Split.Quote.Dead.checked_last._proof_1` has a finite universal type over `Fin 34`, requiring a range of `Dead.chunk` checks to equal true. `source_checked_7._proof_1` quantifies `Fin 8` and requires the corresponding `sourceCheck` facts. `SDscan.static._proof_1` quantifies all five image stages and proves `Static stage`. Each stored value applies `of_decide_eq_true` through `Nat.decidableForallFin` and ends in `Eq.refl Bool true`.

[observed] `SDscan/Image.lean` defines `Static` as compatible-image checking, bitmap-prefix agreement, code/word bounds, pool bounds and placement-law checking. The two quote predicates and their finite chunking are visible in `SDscan/Split/Quote/Dead.lean` and `SourceCheckDefs.lean`.

[inferred] Kernel conversion forces those finite concrete checks. The observed syntax establishes that these are decide/reflexivity computations rather than large stored proof terms; primitive reduction and allocation shares remain unmeasured. In particular, the inspection does not establish that String operations, array lookup or any other single representation is the dominant cost.

[inferred] Under these control costs, re-layout at N=4 has at least 147.737 s of kernel work per worker. Even removing every partition/permutation unit leaves (590.949 − 108.053)/4 = 120.724 s. Local block and assembly checks account for 79.26% of the re-layout kernel sum; word/getter and integration-pin costs together are below one second. A partition-only or flattening-only lever would therefore leave most work in this control. New-dscan’s 68.948 s path already exceeds T1’s 60 s bar before cache overhead; scheduling alone cannot meet that bar if these costs persist. The active catch-up and modeled fixed-cache boundary prevent treating these as idle-machine gate results. Stage 1k should measure primitive reductions before choosing stage 1L’s representation or proof lever.

<!-- END CONTROLS -->

## Declaration graph

[observed] The finalized selection structures are
`raw/cc0w/layout-structure.graph.json` (2,061 units, 7,025 selected edges) and
`raw/cc0w/dscan-layout-structure.graph.json` (10,175 units, 37,901 selected
edges). The structural files retain `null` costs; completed controls provide weighted companion graphs.
The graph schema preserves 1d's `members`, `deps`, `key`, `hit` fields and
adds `kernel_seconds`; reduced graphs separate unchanged boundary edges into
`fixed_deps`. The full imported graph is retained in the population directory.

[inferred] A transformed-graph projection must preserve dependencies, charge
new bridging nodes and use measured costs for untouched declarations. The completed controls supply per-unit kernel costs and named paths in
`layout-PROFILE.full-graph.json` and the corresponding selection graph.
Full control graphs retain every original dependency and 1d's schema; their
`hit` fields explicitly model unchanged fixed units at zero cost. They do not
assert authenticated cache acceptance. The original population graph retains
actual lookup-hit flags. `graph-validation.json` independently reconciles all
selection-file members, selected edges, full-graph boundaries, serial sums and
critical-path costs, with graph SHA-256 hashes. Gate projections must name this control cost source
until the authenticated warm matrix is available.

## Commands

[observed] `raw/cc0w/run-cache.py` loads the unchanged 1e driver with `runpy`, relocates raw output, records catch-up snapshots and adds the lane memory monitor. It changes no checking, keys, audit or acceptance writing. The measured sources are archived byte-for-byte with SHA-256 hashes. Profiling and inspection use the existing repository tools and write only under `raw/cc0w/`.

[observed] Executed population argv (Python prefix shown; all use the same signed cache):

```sh
python3 raw/cc0w/run-cache.py layout-populate validator-layout Layout.Dscan.Integration.Axioms -j 3 --mode process --cache raw/cc0w/cache --memory-budget-gb 75 --deadline 2026-11-03T01:08:00+00:00
python3 /Users/ccheever/projects/laser-lanes/sc-cc0-build/raw/cc0w/run-cache.py layout-populate-resume validator-layout Layout.Dscan.Integration.Axioms -j 4 --mode process --cache /Users/ccheever/projects/laser-lanes/sc-cc0-build/raw/cc0w/cache --memory-budget-gb 75 --deadline 2026-11-03T01:08:00+00:00
python3 /Users/ccheever/projects/laser-lanes/sc-cc0-build/raw/cc0w/run-cache.py layout-populate-resume2 validator-layout Layout.Dscan.Integration.Axioms -j 2 --mode process --cache /Users/ccheever/projects/laser-lanes/sc-cc0-build/raw/cc0w/cache --memory-budget-gb 75 --deadline 2026-11-03T01:08:00+00:00
python3 /Users/ccheever/projects/laser-lanes/sc-cc0-build/raw/cc0w/run-cache.py layout-populate-resume3 validator-layout Layout.Dscan.Integration.Axioms -j 4 --mode process --cache /Users/ccheever/projects/laser-lanes/sc-cc0-build/raw/cc0w/cache --memory-budget-gb 75 --deadline 2026-11-03T01:08:00+00:00
```

[observed] Executed control, selection, inspection and analysis commands:

```sh
python3 raw/cc0w/make-selections.py
python3 raw/cc0w/profile-selection.py layout
python3 raw/cc0w/profile-selection.py dscan
python3 raw/cc0w/profile-remainder.py
python3 raw/cc0w/analyze-profiles.py layout
python3 raw/cc0w/analyze-dscan-composite.py
python3 raw/cc0w/inspect-top.py layout-control
python3 raw/cc0w/inspect-top.py dscan-control
python3 raw/cc0w/build-costs.py
python3 raw/cc0w/refine-dscan-families.py
python3 raw/cc0w/control-resources.py
python3 raw/cc0w/command-ledger.py
python3 raw/cc0w/validate-graphs.py
python3 raw/cc0w/validate-final.py
python3 raw/cc0w/render-controls.py
python3 raw/cc0w/finalize-report.py
```

[observed] Each control’s `<tag>.json` records its exact guarded argv, package cwd, timeout, exit and resource results; `<tag>-load.json` records uptime and catch-up state. Population controller argv appear in `<population>/meta.json`; worker guarded argv are reconstructed from the pinned `Worker` constructor in `command-ledger.json` (not claimed as captured process argv). The measurement deadline is `2026-11-03T01:08:00+00:00`, before the lane’s 01:14:09 UTC hard stop.

[inferred] To complete the missing measurements, first continue the same authenticated population to success. Then run the following per-process matrix; these commands were **not executed** in this lane:

```sh
python3 raw/cc0w/run-cache.py layout-populate-next validator-layout Layout.Dscan.Integration.Axioms -j 4 --mode process --cache raw/cc0w/cache --memory-budget-gb 75
# Only after population passes, for N=1 and N=4 respectively:
python3 raw/cc0w/run-cache.py layout-wN validator-layout Layout.Dscan.Integration.Axioms -j N --mode process --cache raw/cc0w/cache --memory-budget-gb 75 --invalidate showcase/checking/layout-image.selection
python3 raw/cc0w/run-cache.py dscan-wN validator-layout Layout.Dscan.Integration.Axioms -j N --mode process --cache raw/cc0w/cache --memory-budget-gb 75 --invalidate showcase/checking/dscan-layout-image.selection
```

[observed] The archived wrapper has an unused N=1 overlap branch inherited from the intended queue; use new tags and an explicit future deadline for continuation. N=4 rows should run sequentially under the 80 GB lane cap. No warm timing should be quoted until the authenticated rows actually pass.

[observed] Final byte validation: 9,130 tracked validator files unchanged; 14,195 imported olean parts unchanged; all four measured checking sources and the Lean executable unchanged. Validator Git status is empty. `source-final-validation.json` retains the comparison. No source file was created under a validator directory.

[observed] Measurement stopped at 2026-11-03T01:08:00.055618+00:00 with `TimeoutError('lane deadline reached')`. The driver finished all owned worker shutdowns before writing final metadata. The sampled combined lane peak was 75.021 GB including the control monitor’s 300 MB controller allowance; no sample reached the 80 GB cap. Final machine snapshot: 17:08  8 users, load averages: 5.14 5.77 5.20; 00:17:44 start s6final-fresh; s6final-fresh.log:0B, s6final-fresh.out:0B. The orchestrator’s catch-up was left alone.

[observed] Final `npm run check` passed (exit 0, 5.01 s; v26.11.1, Python 3.9.6). It used CACHE.md’s temporary-index/object-directory method, including all checking deliverables and the existing 1e changes; the real index remains untouched. Caps, 22/22 regression tests, issue formatting and LLP validation passed. `check-final.json` and `check-final.log` retain exact argv/environment and output. No commit was made.

```sh
GIT_INDEX_FILE="$PWD/raw/cc0w/check.index" \
GIT_OBJECT_DIRECTORY="$PWD/raw/cc0w/check-objects" \
GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects \
npm run check
```

[observed] Handoff prepared 2026-11-03T01:08:15.840823+00:00, before the 01:14:09 UTC hard stop. The warm matrix and authenticated build-to-accept remain outstanding; the selection files, control graphs/costs, top-30 tables, term inspections and partial authenticated cache are ready for the orchestrator.
