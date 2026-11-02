# CK1A: LZ4 decode once

[observed] Lane sc-ck1a, Studio B, 2026-11-02. Start 16:18:16 UTC;
hard stop 19:18:16 UTC. Revision `65650fad29ef198a6f3b6a8fb052c73bf93be313`.
All work is local and serial, with no agents, commits, stash or network use.
Existing validator package sources are preserved.

[observed] **134 original declarations** have byte-identical statement expressions
in the replacement package. The median covered-original kernel time is
**114.370948 s**. Array takes **4.160114 s
(27.49×)**; the balanced Nat tree takes **3.752947 s
(30.47×)**, including every one-time bridge and new helper.

[inferred] Substituting only those measured declarations in stage 0 projects
**51.854105 LZ4 new-image kernel seconds** for tree,
versus 156.828594 s originally (3.02× overall).
Array projects 52.266907 s.
This is a kernel-time projection; end-to-end new-image replay remains unmeasured.

[observed] Governing context: [LLP 0010.002 §3](../llp/0010.002-cheap-checking.plan.md#3-stages),
[PROFILE Q3/Q5/Q6](../showcase/checking/PROFILE.md#q3-per-declaration-profile),
LLP 0002.003.003 §2, LLP 0000, rules/RULES.md and rules/NOT-DOING.md.
The `llp-orient` and `style` skills were applied; foundation is empty.
No existing proof, replay tool, audit receipt or repository gate was changed.

[observed] `Table.lean` contains an `Array Arm64.Instr` literal with 250 entries.
Its `decoded_eq` checks `Image.words.map decode = table.toList.map some` once,
using kernel `decide`. `table_eq` derives `table.toList = Image.instructions`
by applying `List.filterMap id`, using generic list lemmas. `array_lookup_eq`
then transports each original lookup to `table[n]?`. The replacement proofs
rewrite that equality and use reflexivity, or a finite literal check.

[observed] `Tree.lean` contains the same instruction literals under balanced
Nat comparisons: at most eight branch comparisons after a bounds check.
`tree_array` proves agreement with the Array at every `Fin 250` index;
`lookup_eq` supplies the unbounded Nat theorem, including out-of-range indices.
The tree family uses `lookup n`, without traversing the decoded list per lookup.
The five whole-image facts use the common literal list in both variants.

[observed] The export in `Export.lean` supplies candidate literals only. The
kernel bridge independently checks those candidates. `tables.py` and
`generate.py` regenerate the current tables and theorem sources byte for byte.
The generator copies each original statement span without changing binders or
referenced constants. `Audit.lean` compares the elaborated Lean expressions
using structural equality, and passes all **263** pairs: two variants of 129
facts plus five shared whole-image facts.

[observed] The covered families include all 39 E lookups; 44 L literals;
five O listed-path certificates; P's private aggregate certificate; seven R
lookups; 26 S literal facts; the five specified whole-image facts; and the
Refusal, RFinal, TMachine, WMachine and XTrace lookup families. Generic
`instr_spec`, `word_of_decode`, other simulation helpers and every other
unmeasured declaration retain their stage-0 costs. The covered subset is
108.731541 stage-0 seconds; unchanged work is
48.097053 seconds.

[observed] Every replacement and every named bridge has a successful
`#print axioms` record. Their transitive axiom sets contain only `propext` and
`Quot.sound`; `tree_array` uses only `propext`. The final audit output is
`raw/ck1a/build-CheckCost.Lz4.Audit.log`. Early failed elaboration attempts are
preserved in the console logs; all final modules compile successfully.

[observed] All Lean/Lake commands ran inside `validator-checkcost/`, with
`LAKE_JOBS=1 LEAN_NUM_THREADS=1`, beneath the required external guard.
`build.py` invokes `lake env lean -o ...` for this package only. It never asks
Lake to build a dependency. The measurement wrapper loads the unchanged
`showcase/checking/measure.py` and changes its output directory in memory to
`raw/ck1a/`. The unchanged `ReplayProfile.lean` runs in selection mode.
All selected additions, including generated helpers and table definitions,
are charged. Unselected imported declarations use the profiler's unchecked
cached-insertion model; they are never reported as checked.

[observed] Repetition order is original-1, array-1, tree-1, original-2, tree-2,
array-2, original-3, array-3, tree-3. Every run imports exactly `CheckCost`,
with no cache flushing or dependency builds between comparisons. Three
additional paired runs select both original and new declarations in the same
Lean process. Exact coverage is asserted from the resulting TSVs.

[observed] Median kernel seconds over three interleaved repetitions. Each family
standalone total includes the full shared bridge; these rows do not add.
The combined total pays for that bridge once. Factors use the standalone totals.

[observed] array: bridge 2.679527 s.

| Family | Facts | Original s | New s, bridge included | Factor |
|---|---:|---:|---:|---:|
| EWords | 39 | 33.588798 | 2.835450 | 11.85× |
| LWords | 44 | 9.544855 | 2.878593 | 3.32× |
| OWords | 5 | 7.093284 | 2.767728 | 2.56× |
| PWords | 1 | 2.653162 | 3.080826 | 0.86× |
| RWords | 7 | 15.304174 | 2.732049 | 5.60× |
| SInstructions | 26 | 18.150009 | 2.773919 | 6.54× |
| Refusal | 2 | 4.186489 | 2.693863 | 1.55× |
| RFinal | 2 | 4.461915 | 2.694009 | 1.66× |
| TMachine | 1 | 2.560307 | 2.934476 | 0.87× |
| WMachine | 1 | 2.149856 | 2.738035 | 0.79× |
| XTrace | 1 | 1.545813 | 2.728790 | 0.57× |
| Image | 2 | 5.152097 | 2.682161 | 1.92× |
| Static | 1 | 2.591402 | 2.730556 | 0.95× |
| Footprint | 1 | 2.497755 | 2.691846 | 0.93× |
| ABI | 1 | 2.535500 | 2.711197 | 0.94× |
| Combined, bridge once | 134 | 114.370948 | 4.160114 | 27.49× |

[inferred] Projected image kernel total: 52.266907 s; declaration critical path 5.483948 s.

[observed] tree: bridge 3.457602 s.

| Family | Facts | Original s | New s, bridge included | Factor |
|---|---:|---:|---:|---:|
| EWords | 39 | 33.588798 | 3.471190 | 9.68× |
| LWords | 44 | 9.544855 | 3.475995 | 2.75× |
| OWords | 5 | 7.093284 | 3.475162 | 2.04× |
| PWords | 1 | 2.653162 | 3.529492 | 0.75× |
| RWords | 7 | 15.304174 | 3.460099 | 4.42× |
| SInstructions | 26 | 18.150009 | 3.468012 | 5.23× |
| Refusal | 2 | 4.186489 | 3.458262 | 1.21× |
| RFinal | 2 | 4.461915 | 3.458332 | 1.29× |
| TMachine | 1 | 2.560307 | 3.493500 | 0.73× |
| WMachine | 1 | 2.149856 | 3.464991 | 0.62× |
| XTrace | 1 | 1.545813 | 3.466145 | 0.45× |
| Image | 2 | 5.152097 | 3.460480 | 1.49× |
| Static | 1 | 2.591402 | 3.515154 | 0.74× |
| Footprint | 1 | 2.497755 | 3.471864 | 0.72× |
| ABI | 1 | 2.535500 | 3.490694 | 0.73× |
| Combined, bridge once | 134 | 114.370948 | 3.752947 | 30.47× |

[inferred] Projected image kernel total: 51.854105 s; declaration critical path 5.523465 s.


[observed] The bridge medians above include literal definitions and all
supporting declarations: 2.679527 s for Array and
3.457602 s for tree. Array's smaller bridge wins for
E alone; tree has the lower total for the full covered set. Standalone family
factors can be below one when a small family pays for the entire bridge.
Their proof-only costs and all three samples are in `raw/ck1a/results.json`.

[inferred] Projection uses declaration medians, not the median combined run:
`156.828593578 - 108.731541004 +
3.757052881 = 51.854105455`.
Each original name is removed once; all selected new declarations, including
bridges and generated auxiliaries, are added once. Every other stage-0 weight
is unchanged. `tree-replacement.tsv` and `array-replacement.tsv` contain the
name-by-name substitutions. Stage-0 inputs and the unchanged profiler are
pinned in `inputs-sha256.json`.

[inferred] The declaration DAG uses stage-0 stored constant references plus
`deps.tsv.deps.tsv` for the new proofs. Consumers' references to replaced
facts are redirected to their byte-identical replacements. Cached constants
have zero cost. Baseline declaration critical path is
5.351918 s; new tree path is
**5.523465 s**. The bridge introduces shared
work before the remaining L-path proofs, so this path grows slightly while
total work falls. This differs from PROFILE's module-level critical path.
The modeled ideal four-worker declaration schedule is
12.963534 s; no parallel execution was measured.

[inferred] New tree critical chain, with measured declaration weights:

| Declaration | Kernel s |
|---|---:|
| `CheckCost.Lz4.table` | 0.000293708 |
| `CheckCost.Lz4.decoded_eq` | 2.694512209 |
| `CheckCost.Lz4.table_eq` | 0.022865750 |
| `CheckCost.Lz4.ArrayFacts.Image.size_instructions` | 0.002982625 |
| `Lz4W.Paths.L.word_at` | 0.275129583 |
| `Lz4W.Paths.L.follows_segment` | 0.000183583 |
| `Lz4W.Paths.L.literal_depart_segment` | 1.277154875 |
| `Lz4W.Paths.L.literal_exact_depart` | 1.247265042 |
| `Lz4W.Paths.L.literalTailCopy` | 0.003042459 |
| `Lz4W.slices` | 0.000030042 |
| `Lz4W.headline` | 0.000005459 |

[observed] Same-process cross-checks (the shared bridge is charged once per variant):

| Run | Original s | Array s | Tree s | Old/new transitions |
|---|---:|---:|---:|---:|
| paired-1 | 116.979436 | 4.166953 | 3.671070 | 169 |
| paired-2 | 119.780710 | 4.266099 | 3.792124 | 169 |
| paired-3 | 120.115599 | 4.420995 | 3.984533 | 169 |

[observed] Each paired process checks 417 additions; its trace interleaves old and new declarations.

[observed] Native floor: `NativeFloor.lean` performs three batches of 1,000
compiled Boolean decode-and-equality checks, reading the input through IO on
each iteration. All batches pass. Per-pass times are 3.380154, 3.357742, 3.356014 ms
(median 3.357742 ms). This diagnostic constructs no theorem
and is excluded from kernel totals.

[observed] Exact reproduction commands, from the worktree root. Every nested
Lean/Lake command is guarded, serial and run with package cwd:

```sh
python3 validator-checkcost/build.py CheckCost.Lz4.Export
python3 validator-checkcost/tables.py
python3 validator-checkcost/generate.py
python3 validator-checkcost/build.py
python3 validator-checkcost/replay.py
python3 validator-checkcost/replay.py --deps
python3 validator-checkcost/replay.py --paired
python3 validator-checkcost/measure.py native-floor validator-checkcost -- lake env lean CheckCost/Lz4/NativeFloor.lean
python3 validator-checkcost/analyze.py
python3 validator-checkcost/report.py
python3 validator-checkcost/validate.py
python3 validator-checkcost/report.py
```

[observed] Each replay expands to the following guarded form inside the
package; `measure.py` additionally wraps `/usr/bin/time -l` and a wait4 recorder:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 /Users/ccheever/projects/laser-lanes/_orch/lean-guard.py ../raw/ck1a/TAG.log lake env lean --run ../showcase/checking/ReplayProfile.lean CheckCost select:../raw/ck1a/VARIANT.selection ../raw/ck1a/TAG.tsv
```

[observed] `TAG.json` records exact expanded argv, selection/profiler hashes,
UTC, start/end uptime, exit status and RSS. Every final measurement in the
ledger returns zero.
The macOS `time -l` resource-statistics sysctl is denied in this sandbox, so
that outer wrapper returns one; the inner wait4 status is the actual result.
`TAG-load.json` records the side-build progress file before and after each run.
Its latest marker remains `14:31:04 start validator-clean`; the file alone
does not establish whether the build is still active. No side-build process
was started or stopped by this lane.

[observed] Run ledger (GB = 10⁹ bytes):

| Tag | UTC start | Kernel s | Command s | Peak GB | Start uptime |
|---|---|---:|---:|---:|---|
| original-1 | 16:24:30 | 115.981227 | 126.020 | 2.376 | 8:24  8 users, load averages: 2.37 2.51 2.57 |
| array-1 | 16:26:37 | 4.247834 | 13.955 | 2.334 | 8:26  8 users, load averages: 4.62 3.16 2.80 |
| tree-1 | 16:26:51 | 3.752947 | 13.145 | 2.335 | 8:26  8 users, load averages: 4.69 3.25 2.84 |
| original-2 | 16:27:04 | 114.370948 | 123.908 | 2.382 | 8:27  8 users, load averages: 4.46 3.27 2.85 |
| tree-2 | 16:29:09 | 3.733011 | 13.115 | 2.337 | 8:29  8 users, load averages: 3.64 3.42 2.97 |
| array-2 | 16:29:22 | 4.126359 | 13.372 | 2.330 | 8:29  8 users, load averages: 4.14 3.53 3.02 |
| original-3 | 16:29:36 | 113.744563 | 123.146 | 2.382 | 8:29  8 users, load averages: 4.48 3.65 3.07 |
| array-3 | 16:31:39 | 4.160114 | 13.385 | 2.335 | 8:31  8 users, load averages: 2.89 3.33 3.02 |
| tree-3 | 16:31:53 | 3.808525 | 13.303 | 2.330 | 8:31  8 users, load averages: 2.90 3.32 3.02 |
| deps | 16:32:13 | 0.000000 | 5.735 | 1.581 | 8:32  8 users, load averages: 2.80 3.27 3.01 |
| paired-1 | 16:32:43 | 122.067256 | 131.758 | 2.376 | 8:32  8 users, load averages: 3.06 3.29 3.02 |
| paired-2 | 16:34:55 | 125.002329 | 134.783 | 2.377 | 8:34  8 users, load averages: 4.29 3.66 3.20 |
| paired-3 | 16:37:10 | 125.538279 | 135.267 | 2.383 | 8:37  8 users, load averages: 5.82 4.17 3.45 |
| native-floor | 16:40:42 | 0.000000 | 10.353 | 0.426 | 8:40  8 users, load averages: 8.77 5.30 4.02 |

[observed] Final validation: all 8984 tracked validator files
match their starting SHA-256s; no existing validator source was added or
changed. All delivered files are below 1,500 lines; Python source syntax and
`git diff --check` pass. `npm run check` returns 0 with all new
package files visible through a temporary index. Exact environment and output
are in `caps.json` / `caps.log`. Real-index staging returns 128:
the sandbox denies the external worktree `index.lock`. The orchestrator must
stage the package in its writable Git context. Raw logs remain under the
repository's ignored `raw/ck1a/` directory. No commit is made.

[observed] Exact repository-gate command, from the worktree root:

```sh
GIT_INDEX_FILE=/Users/ccheever/projects/laser-lanes/sc-cc0/raw/ck1a/check.index GIT_OBJECT_DIRECTORY=/Users/ccheever/projects/laser-lanes/sc-cc0/raw/ck1a/check-objects GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects npm run check
```

[observed] Handoff recorded 2026-11-02T16:41:14.466750+00:00; all lane Lean/Lake processes have exited.
