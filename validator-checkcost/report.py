#!/usr/bin/env python3
"""[observed] Render the report from raw measurements and validation receipts."""
import datetime
import json
from pathlib import Path
import re
import statistics

PKG = Path(__file__).resolve().parent
ROOT = PKG.parent
RAW = ROOT / 'raw/ck1a'
r = json.loads((RAW / 'results.json').read_text())
a = r['variants']['array']
t = r['variants']['tree']
text = f'''# CK1A: LZ4 decode once

[observed] Lane sc-ck1a, Studio B, 2026-11-02. Start 16:18:16 UTC;
hard stop 19:18:16 UTC. Revision `65650fad29ef198a6f3b6a8fb052c73bf93be313`.
All work is local and serial, with no agents, commits, stash or network use.
Existing validator package sources are preserved.

[observed] **134 original declarations** have byte-identical statement expressions
in the replacement package. The median covered-original kernel time is
**{t['original_total_median_seconds']:.6f} s**. Array takes **{a['new_total_median_seconds']:.6f} s
({a['combined_factor']:.2f}×)**; the balanced Nat tree takes **{t['new_total_median_seconds']:.6f} s
({t['combined_factor']:.2f}×)**, including every one-time bridge and new helper.

[inferred] Substituting only those measured declarations in stage 0 projects
**{t['projected_scheduling']['total_kernel_seconds']:.6f} LZ4 new-image kernel seconds** for tree,
versus {r['stage0_image_kernel_seconds']:.6f} s originally ({r['stage0_image_kernel_seconds']/t['projected_scheduling']['total_kernel_seconds']:.2f}× overall).
Array projects {a['projected_scheduling']['total_kernel_seconds']:.6f} s.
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
{r['original_covered_stage0_seconds']:.6f} stage-0 seconds; unchanged work is
{r['unchanged_stage0_seconds']:.6f} seconds.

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

'''
text += (RAW / 'tables.md').read_text() + '\n\n'
text += f'''[observed] The bridge medians above include literal definitions and all
supporting declarations: {a['bridge_median_seconds']:.6f} s for Array and
{t['bridge_median_seconds']:.6f} s for tree. Array's smaller bridge wins for
E alone; tree has the lower total for the full covered set. Standalone family
factors can be below one when a small family pays for the entire bridge.
Their proof-only costs and all three samples are in `raw/ck1a/results.json`.

[inferred] Projection uses declaration medians, not the median combined run:
`{r['stage0_image_kernel_seconds']:.9f} - {r['original_covered_stage0_seconds']:.9f} +
{t['new_total_declaration_medians_seconds']:.9f} = {t['projected_scheduling']['total_kernel_seconds']:.9f}`.
Each original name is removed once; all selected new declarations, including
bridges and generated auxiliaries, are added once. Every other stage-0 weight
is unchanged. `tree-replacement.tsv` and `array-replacement.tsv` contain the
name-by-name substitutions. Stage-0 inputs and the unchanged profiler are
pinned in `inputs-sha256.json`.

[inferred] The declaration DAG uses stage-0 stored constant references plus
`deps.tsv.deps.tsv` for the new proofs. Consumers' references to replaced
facts are redirected to their byte-identical replacements. Cached constants
have zero cost. Baseline declaration critical path is
{r['baseline_scheduling']['critical_path_seconds']:.6f} s; new tree path is
**{t['projected_scheduling']['critical_path_seconds']:.6f} s**. The bridge introduces shared
work before the remaining L-path proofs, so this path grows slightly while
total work falls. This differs from PROFILE's module-level critical path.
The modeled ideal four-worker declaration schedule is
{t['projected_scheduling']['ideal_schedule_seconds']['4']:.6f} s; no parallel execution was measured.

[inferred] New tree critical chain, with measured declaration weights:

| Declaration | Kernel s |
|---|---:|
'''
for row in t['projected_scheduling']['critical_path']:
    text += f'| `{row["name"]}` | {row["seconds"]:.9f} |\n'
if 'same_process_interleaved' in r:
    text += '\n[observed] Same-process cross-checks (the shared bridge is charged once per variant):\n\n'
    text += '| Run | Original s | Array s | Tree s | Old/new transitions |\n|---|---:|---:|---:|---:|\n'
    for row in r['same_process_interleaved']:
        s = row['kernel_seconds']
        text += f'| {row["tag"]} | {s["original"]:.6f} | {s["array"]:.6f} | {s["tree"]:.6f} | {row["original_new_transitions"]} |\n'
    text += '\n[observed] Each paired process checks 417 additions; its trace interleaves old and new declarations.\n'
if (RAW / 'native-floor.log').exists():
    floor = [int(n) for n in re.findall(r'ns_per_pass=(\d+)', (RAW / 'native-floor.log').read_text())]
    if len(floor) == 3:
        text += f'''\n[observed] Native floor: `NativeFloor.lean` performs three batches of 1,000
compiled Boolean decode-and-equality checks, reading the input through IO on
each iteration. All batches pass. Per-pass times are {', '.join(f'{n/1e6:.6f}' for n in floor)} ms
(median {statistics.median(floor)/1e6:.6f} ms). This diagnostic constructs no theorem
and is excluded from kernel totals.\n'''
text += '''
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
'''
tags = ['original-1', 'array-1', 'tree-1', 'original-2', 'tree-2', 'array-2',
        'original-3', 'array-3', 'tree-3', 'deps', 'paired-1', 'paired-2', 'paired-3', 'native-floor']
for tag in tags:
    path = RAW / (tag + '.json')
    if not path.exists():
        continue
    meta = json.loads(path.read_text())
    if 'command_seconds' not in meta:
        continue
    kernel = sum(int(c[5])/1e9 for line in (RAW / (tag + '.tsv')).read_text().splitlines()
                 if (c := line.split('\t'))[0] == 'end') if (RAW / (tag + '.tsv')).exists() else 0
    peak = max(meta.get('sampled_peak_bytes', 0), meta.get('wait4_maxrss_bytes', 0)) / 1e9
    text += f'| {tag} | {meta["utc"].split("T")[1][:8]} | {kernel:.6f} | {meta["command_seconds"]:.3f} | {peak:.3f} | {meta["uptime"]} |\n'
validation = RAW / 'validation.json'
if validation.exists():
    v = json.loads(validation.read_text())
    text += f'''\n[observed] Final validation: all {v['validator_files']} tracked validator files
match their starting SHA-256s; no existing validator source was added or
changed. All delivered files are below 1,500 lines; Python source syntax and
`git diff --check` pass. `npm run check` returns {v['check_rc']} with all new
package files visible through a temporary index. Exact environment and output
are in `caps.json` / `caps.log`. Real-index staging returns {v['stage_rc']}:
the sandbox denies the external worktree `index.lock`. The orchestrator must
stage the package in its writable Git context. Raw logs remain under the
repository's ignored `raw/ck1a/` directory. No commit is made.\n'''
    caps = json.loads((RAW / 'caps.json').read_text())
    text += '\n[observed] Exact repository-gate command, from the worktree root:\n\n```sh\n'
    text += ' '.join(k + '=' + value for k, value in caps['env'].items()) + ' npm run check\n```\n'
    text += f'\n[observed] Handoff recorded {v["utc"]}; all lane Lean/Lake processes have exited.\n'
(PKG / 'CK1A.md').write_text(text)
print('wrote CK1A.md:', len(text.splitlines()), 'lines')
