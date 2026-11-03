#!/usr/bin/env python3
"""[observed] Render completed measurements without extrapolating unfinished rows."""
import json
from pathlib import Path

PACKAGE = Path(__file__).resolve().parent
RAW = PACKAGE.parent/'raw/ck1l'


def state(row):
    p = row['start']['processes']
    fresh = p.get('s6final-fresh',{})
    cache = [(n,v) for n,v in p.items() if n.startswith('cache-lean-')]
    cache_states = ', '.join(f"{v['pid']}:{v['state']}" for _,v in cache)
    return f"F {fresh.get('pid')}:{fresh.get('state')}; C {cache_states or 'no Lean descendants observed'}"


def main():
    result = json.loads((RAW/'results.json').read_text())
    validation = json.loads((RAW/'validation.json').read_text())
    local = result['families']['local']
    partition = result['families']['partition']
    sub = result['substitution']
    baseline = result['baseline']
    paired = result['paired_weight_projection']
    largest = result['largest_replacement']
    out = ['''# CK1L: built re-layout levers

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
''']
    out.append('\n| [observed] Lever, median of three | Original kernel s / peak GB | Replacement kernel s / peak GB | Factor | Largest replacement unit s |\n|---|---:|---:|---:|---:|\n')
    for label,v in [('Frozen inventory, all blocks/assembly',local),('Indexed partition tables',partition)]:
        a,b = v['original'],v['replacement']
        out.append(f"| {label} | {a['kernel_s']:.6f} / {a['peak_gb']:.3f} | {b['kernel_s']:.6f} / {b['peak_gb']:.3f} | {v['factor']:.2f}× | {b['largest_unit']['kernel_s']:.6f} |\n")
    out.append(f'''
[observed] Shared helpers are included in those totals. Their median costs
are **{local['replacement']['helper_s']:.6f} s** for the frozen inventory and
parameterized checker, and **{partition['replacement']['helper_s']:.6f} s**
for the indexed-table definitions, validity/flattening/lookup correspondences
and partition bridges. Family totals add; their helper sets are disjoint.

[observed] Largest replacement addition across all three family repetitions
and substitution: `{largest['name']}`, **{largest['kernel_s']:.6f} s**,
in `{largest['run']}`. Maximum complete replacement-family/substitution sampled RSS:
**{max(local['replacement']['max_peak_gb'],partition['replacement']['max_peak_gb'],sub['peak_gb']):.3f} GB**.
The measured proof-shape budget (about 3 s / 8 GB per declaration)
{'passes' if result['proof_shape_pass'] else 'does not pass'}.
RSS is a process-tree measurement including imported state and retained
allocations, not a declaration-local heap census; 0.1-second sampling can miss
short peaks. Whole-run replacement peaks bound the observed unit peaks.

[observed] The partition family's largest addition is
`{partition['replacement']['largest_unit']['name']}`,
{partition['replacement']['largest_unit']['kernel_s']:.6f} s.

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
''')
    ordered = sorted(result['rows'].items(),key=lambda p:p[1]['start']['utc'])
    for tag,row in ordered:
        out.append(f"| `{tag}` | {row['kernel_s']:.6f} | {row['wall_s']:.3f} | {row['peak_gb']:.3f} | {row['start']['uptime']} | {state(row)} |\n")
    out.append(f'''
**Substitution replay and dependency graph**

[observed] The substitution checks all 134 untouched selected units and
every new safe kernel-addition unit; all 1,927 replaced originals are inserted
unchecked. The original 2,061-unit selection is covered exactly. This follows
CK1Z: the same-statement replacements are checked independently while
unchanged consumers still import the original proof names. It is not
`leanchecker --fresh` on a ported tree.

[observed] Substitution: **{sub['units']:,} checked units,
{sub['serial_s']:.6f} serial kernel s**, **{sub['wall_s']:.3f} command s**,
**{sub['peak_gb']:.3f} GB** peak. Start: {sub['start']['utc']};
uptime `{sub['start']['uptime']}`; {state(sub)}.
The largest unit in the complete selection is
`{sub['largest_unit']['name']}` at {sub['largest_unit']['kernel_s']:.6f} s.

[observed] **Concurrent load changed for substitution:** the cache population
reported `passed` at **03:21:32.488 UTC**, during substitution startup.
Three cache Lean workers are present in the start snapshot and absent at the
end; the S6 checker remains present. `cache-completion.json` pins that ledger
evidence. Substitution's local/partition costs are
{result['substitution_family_s']['local']:.6f}/{result['substitution_family_s']['partition']:.6f} s,
below the paired medians. This faster whole-selection pass is retained as the
measurement it is, without attributing the whole difference to the levers.

[inferred] To price the actual port's graph, `analyze.py` redirects consumers
of the replaced names to their structurally identical replacements, includes
every measured helper node and its stored dependencies, and coalesces Table's
constructor/recursor members into its inductive kernel unit. It independently
checks all untouched selected edges against 0b's graph. The measured weights
give **{sub['cp_s']:.6f} s critical path** and
**{sub['max_cp_sum_over_4_s']:.6f} s max(CP, sum/4) at N=4**.
This is a kernel-work lower bound, excluding import, cache hashing,
scheduling, auditing and build costs; it is not measured four-worker wall time.

| Basis | Serial kernel s | CP s | max(CP, sum/4), s |
|---|---:|---:|---:|
| [observed weights / inferred bound] 0b-warm selection control | {baseline['serial_s']:.3f} | {baseline['cp_s']:.3f} | {baseline['max_cp_sum_over_4_s']:.3f} |
| [inferred] 1k two-lever point projection | 188.1 | 2.42 | 47.0 |
| [observed weights / inferred bound] CK1L substitution | {sub['serial_s']:.3f} | {sub['cp_s']:.3f} | {sub['max_cp_sum_over_4_s']:.3f} |
| [inferred] CK1L paired-weight projection | {paired['serial_s']:.3f} | {paired['cp_s']:.3f} | {paired['max_cp_sum_over_4_s']:.3f} |

[inferred] The paired-weight row substitutes the three-run median for every
new declaration in the same DAG and keeps the 134 untouched declarations at
their substitution-run weights. It is a mixed-load projection, not another
measured replay; it distinguishes the stable paired-family evidence from the
faster substitution pass. `paired-weight-graph.json` records every weight.

[inferred] Relative to 1k's point, the measured-weight N=4 bound differs by
{sub['max_cp_sum_over_4_s']-47.0:+.3f} s; its stated sensitivity was 35.6–70.4 s.
The 0b comparison spans different concurrent load conditions. The three
within-lane pairs provide the controlled family factors; the historical
graph comparison is not an idle-machine speedup. This lane does not establish
T1's end-to-end 60-second gate or an actual changed-image cache transition.

[inferred] Critical chain (all other graph nodes and fixed boundary edges
are retained in `substitution-graph.json`):

| Declaration | Kernel s |
|---|---:|
''')
    for node in sub['path']:
        out.append(f"| `{node['name']}` | {node['kernel_s']:.6f} |\n")
    out.append('''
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
LAKE_JOBS=1 LEAN_NUM_THREADS=1 LEAN_GUARD_GB=40 LEAN_GUARD_JOBS=1 \\
python3 /Users/ccheever/projects/laser-lanes/_orch/lean-guard.py \\
  ../raw/ck1l/local-original-1.log \\
  lake env lean --run ../showcase/checking/ReplayProfile.lean CheckCostLayout \\
  select:../raw/ck1l/local-original.selection ../raw/ck1l/local-original-1.tsv
```

[observed] Selection files, all per-addition TSVs, module inventory, dependency
export, statement-pair mapping, graph, result JSON, input hashes and start/end
process snapshots are under ignored `raw/ck1l/`. Failed compile trials are
excluded from timings. An early `physical_eq` simplifier trial's build tag
was reused before overwrite protection; its terminal diagnostic is described
in `worklog.md`, not presented as a preserved raw log.
''')
    out.append(f'''
[observed] Preservation checks: {validation['protected_sources']:,} source
hashes and {validation['protected_olean_parts']:,} existing olean size/mtime
records unchanged; deterministic generation; {validation['byte_identical_public_source_spans']}
byte-identical public source statement spans; all {validation['structural_statement_pairs']}
structural statement pairs pass; no forbidden Lean source constructs.
Largest delivered file: {validation['maximum_file_lines'][0]} lines at validation.
Python source syntax checks pass. `validation.json` pins delivered sources,
selection and the unchanged profiler.
''')
    check = RAW/'check-final.json'
    if check.exists():
        c=json.loads(check.read_text())
        out.append(f"\n[observed] Final `npm run check`: exit {c['rc']}, {c['wall_s']:.3f} s. "
                   "The temporary index/object store includes every deliverable; "
                   "the real index is unchanged. Full output is `check-final.log`.\n")
        out.append('''
```sh
GIT_INDEX_FILE="$PWD/raw/ck1l/check.index" \\
GIT_OBJECT_DIRECTORY="$PWD/raw/ck1l/check-objects" \\
GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects \\
npm run check
```
''')
    handoff = RAW/'handoff.json'
    if handoff.exists():
        h=json.loads(handoff.read_text())
        out.append(f"\n[observed] Handoff {h['utc']}, before the hard stop. "
                   f"Maximum sampled own tree RSS across guarded commands: {h['max_peak_gb']:.3f} GB. "
                   "All recorded commands have exited; no own Lean process remains. "
                   "The real Git index is unchanged. No commit was made.\n")
    (PACKAGE/'CK1L.md').write_text(''.join(out))


if __name__ == '__main__':
    main()
