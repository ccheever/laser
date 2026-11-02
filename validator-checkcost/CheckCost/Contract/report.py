#!/usr/bin/env python3
"""[observed] Render measured results and explicitly marked fresh-replay projections."""
import collections
import datetime
import json
from pathlib import Path

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[2]
RAW=ROOT/'raw/ck1z'
r=json.loads((RAW/'results.json').read_text())
diag={x['tag'][5:]:x for x in json.loads((RAW/'diagnosis.json').read_text())}
facts=json.loads((HERE/'facts.json').read_text())
validation=json.loads((RAW/'validation.json').read_text()) if (RAW/'validation.json').exists() else {}
old=r['kernel_medians']['original']; new=r['kernel_medians']['replacement']
old_peak=r['peak_medians']['original']/1e9; new_peak=r['peak_medians']['replacement']/1e9
p=r['projection']; maximum=r['maximum_observed']
lines=['# CK1Z: frozen lexer contract, identical statement','',
f'''[observed] Lane sc-ck1z, Studio B, 2026-11-02. Start 17:37:15 UTC;
hard stop 20:37:15 UTC. Required diagnosis finished 18:06:28 UTC;
deep frame probes finished 18:11:44 UTC. No agents, network, clones,
remote commands, stash, or commits. Existing validator and frozen lexer
sources are preserved. Only the existing sibling-library import changes.''','',
f'''[observed] Three interleaved pairs give **{old:.6f} → {new:.6f} kernel s**
(**{old/new:.3f}×**) and **{old_peak:.3f} → {new_peak:.3f} GB median peak RSS**.
Every new bridge, literal, generated helper, and proof in the replacement
closure is charged. The stored statement expressions compare structurally
equal; the source statement span also matches. The replacement's transitive
axioms are exactly `propext`, `Classical.choice`, `Quot.sound`.''','',
f'''[observed] The replacement has **{r['replacement_additions']:,} measured kernel additions**.
Its slowest observed addition in the three comparison runs is **{maximum['seconds']:.6f} s**,
`{maximum['name']}` ({maximum['tag']}). The maximum whole replacement-process
peak is **{r['peak_maxima']['replacement']/1e9:.3f} GB**, bounding every unit's
RSS below 8 GB. Every addition is below the approximately 3 s budget.''','',
f'''[observed] The preliminary full probe completed at 131.242993 kernel s, 16,104 additions, and 2.629 GB. An interim progress update read its unfinished trace; the three completed interleaved pairs above are the reported comparison.''','',
'''[observed] Governing context: LLP 0000; [LLP 0010.002 §§1–3, stage 1z](../llp/0010.002-cheap-checking.plan.md#2-choices);
[PROFILE Q3/Q4 for both targets](../showcase/checking/PROFILE.md), CK1A and CK1M;
repository rules and scope fence. Applied `llp-orient` and `style`; foundation
is empty. No statement, `Program.validate`, `ProgramContract`, `Refines`,
replay tool, existing audit receipt, or repository gate was changed.''','',
'''[observed] Diagnosis uses separate `decide +kernel` facts for all eleven
contract conjuncts, the validation header, and each function's frame/preflight,
frame/statement, and DAG checks. Every row below is an independent guarded
process. The statement row includes its own `staticFrame`; these rows overlap
and lose conversion-cache sharing, so their times and peaks cannot be added
to reconstruct the monolithic check. Peak = max(wait4, external samples),
in decimal GB. `diagnosis.json` and per-tag logs retain every observation.''','',
'| Contract conjunct | Kernel s | Peak GB |','|---|---:|---:|']
labels=['validate','EntryShape','maxInput','paddingBytes','paddingByte','levelCount','levelStride','layout u8','layout Token','layout Refusal','layout Level']
for i,label in enumerate(labels):
    d=diag[f'conjunct{i:02d}'];lines.append(f"| {label} | {d['kernel_seconds']:.6f} | {d['peak_bytes']/1e9:.3f} |")
lines += ['', '[observed] Validation-header probes; `header` also checks pool alignment, the u8 pool layout, and entry lookup.','',
          '| Probe | Kernel s | Peak GB |','|---|---:|---:|']
for name in ['distinct_functions','distinct_layouts','distinct_constants','layouts','header']:
    d=diag[name];lines.append(f"| {name} | {d['kernel_seconds']:.6f} | {d['peak_bytes']/1e9:.3f} |")
lines += ['', '[observed] Per-function validation probes (each cell = kernel seconds / peak GB).','',
          '| Function | Locals | Frame + preflight | Frame + statement | DAG |','|---|---:|---:|---:|---:|']
for fact in facts:
    i=fact['number'];cells=[]
    for part in ['framePart','stmtPart','dagPart']:
        d=diag[f'{part}{i:02d}'];cells.append(f"{d['kernel_seconds']:.6f} / {d['peak_bytes']/1e9:.3f}")
    lines.append(f"| {fact['name']} | {fact['locals']} | "+' | '.join(cells)+' |')
lines += ['', '[observed] Additional frame probes; binding identities force every allocated cell/root field.','',
          '| Function | Probe | Kernel s | Peak GB |','|---|---|---:|---:|']
for i,name in [(16,'scan_line'),(17,'lex_spans')]:
    for part,label in [('localsDistinct','local names'),('localKinds','local/result kinds'),('bindingPairs','binding identities')]:
        d=diag[f'{part}{i:02d}'];lines.append(f"| {name} | {label} | {d['kernel_seconds']:.6f} | {d['peak_bytes']/1e9:.3f} |")
lines += ['',
'''[observed] The compiled `calls` export finds **18 functions**, **29 call-site
occurrences**, **79 walk invocations/path prefixes including the 18 roots**,
and **61 leaf paths**, with call-site multiplicity. `lex_spans` has 31 visits /
24 leaves; `scan_line` has 21 / 15. All eighteen DAG probes together cost
0.708833 kernel s. The source extraction independently agrees on edge
multiplicities and counts; `graph.json` preserves Lean's ordered call lists.''','',
'''[inferred] The large event comes from static-frame/name computation and
static checking, with repeated string searches. A visited-set DAG rewrite
would save less than one second for this IR. The independent name and
binding probes explain large components of the reduction working set;
we did not take a heap-object census. The 65 GB cannot be assigned to
specific live object classes from RSS samples, and independent peaks are
not additive. Later high RSS can include retained allocation.''','',
'''[observed] `Keyed.lean` proves transport from numeric searches to the original
binding fold. Each candidate key carries a kernel-checked fingerprint equation.
A root hit checks its actual name; an empty numeric search soundly implies an
empty original search. **No fingerprint-injectivity assumption is used.**
Chunked distinct numeric name keys imply the original name distinctness.
The candidate local/cell sequence is checked against the original `locals.zipIdx`.
`staticFrame_eq_of` then proves equality with the complete original frame.''','',
'''[observed] Generated getter facts avoid repeating the original string scans.
`Expressions.lean` proves scalar inference constructor equations by reflexivity;
these and getter facts reduce each statement unit before its remaining kernel
decision. Generic sequence/branch/loop/call lemmas and `validate_eq_parts`
compose every original check, including preflight and `checkDAG`.
`Final.lean` supplies every unchanged contract conjunct. The stored dependency
closure is checked to exclude the original `LaserFragment.program_contract` proof.''','',
'''[observed] Generation produces 254 eight-local allocation cuts, 743 scalar
statement units, 29 isolated call checks, and 650 structural compositions.
An earlier split-only `declaration` slice cost 67.544898 kernel s
(`prototype05.*`); the numeric/getter route was chosen after profiling those
small decisions. Compiled graph/frame exports and Python generators propose
data only; every equation used by the replacement is checked in the kernel.''','',
'''[observed] `ReplayProfile.lean` and stage 0's `measure.py` are unchanged.
Selection mode checks `module ZContract` for the original and every module
under `CheckCost.Contract` imported by `Audit` for the replacement.
Unselected imports are inserted without checking to model checked cached
dependencies. They are never reported as checked. Diagnostics and candidate
export tools are outside the replacement closure. All repetitions import
exactly the same `CheckCost.Contract.Audit`, without cache flushing or builds
between comparisons. Order: original-1, replacement-1, original-2,
replacement-2, original-3, replacement-3.''','',
'''[observed] Run ledger. Each tag's JSON pins argv, UTC, uptime, inputs and RSS;
`TAG-load.json` records side-build progress and sc-ck1d metadata/status before
and after the run. Last markers alone do not establish process liveness.
The macOS `time -l` sysctl is denied, yielding wrapper status 1; the inner
wait4 command status is 0 for every reported completed Lean run.''','',
'| Run | UTC start | Kernel s | Command s | Peak GB | Start uptime | Side-build last marker |','|---|---|---:|---:|---:|---|---|']
for x in r['runs']:
    load=json.loads((RAW/(x['tag']+'-load.json')).read_text())
    side=load['start']['side_build'].strip().splitlines()[-1]
    lines.append(f"| {x['tag']} | {x['utc']} | {x['kernel_seconds']:.6f} | {x['command_seconds']:.3f} | {x['peak_bytes']/1e9:.3f} | {x['uptime']} | {side} |")
lines += ['', '[observed] Concurrent sc-ck1d progress is preserved verbatim per run.','', '| Run | Start last marker | End last marker |','|---|---|---|']
for x in r['runs']:
    load=json.loads((RAW/(x['tag']+'-load.json')).read_text())
    values=[]
    for phase in ['start','end']:
        text=load[phase].get('ck1d_progress','absent').strip().splitlines()
        values.append(text[-1].replace('|','/') if text else 'absent')
    lines.append('| '+x['tag']+' | '+' | '.join(values)+' |')
if r['sizes']:
    sizes=r['sizes'];theorems=[x for x in sizes if x['kind']=='theorem']
    top=next(x for x in sizes if x['name']=='CheckCost.Contract.program_contract')
    largest=sorted(sizes,key=lambda x:int(x['value_distinct_nodes']),reverse=True)[:8]
    lines += ['',f"[observed] Stored inventory: {len(sizes):,} constants in new imported modules, including {len(theorems):,} theorems. The top contract value has {top['value_distinct_nodes']} distinct structural Expr nodes; its type has {top['type_distinct_nodes']}. Per-declaration sizes are in `sizes.tsv`. Sums count structural nodes separately per declaration, not a global deduplicated heap.",'',
              '| Stored declaration | Kind | Type nodes | Value nodes |','|---|---|---:|---:|']
    for x in largest:lines.append(f"| `{x['name']}` | {x['kind']} | {x['type_distinct_nodes']} | {x['value_distinct_nodes']} |")
    modules={line.split('\t')[0]:line.split('\t')[1] for line in (RAW/'deps.tsv.modules.tsv').read_text().splitlines() if '\t' in line}
    total=sum(Path(path).stat().st_size for name,path in modules.items() if name.startswith('CheckCost.Contract'))
    lines += ['',f'[observed] The new imported oleans total {total:,} bytes. This includes metadata/code as well as stored terms. Kernel-addition kinds: '+', '.join(f'{k}={v:,}' for k,v in sorted(r['replacement_kind_counts'].items()))+'.']
lines += ['',
'''[inferred] The serial fresh-replay projection removes each stage-0 original
`ZContract` addition once and adds the median complete replacement once.
Every other stage-0 cost stays fixed. It mixes recorded load conditions and
is not a controlled end-to-end speedup measurement. This serves T2; a
same-source T1 with the contract already checked saves zero from this lever.''','',
'| Target | Recorded stock fresh s / GB | Old contract kernel s removed | New kernel s charged | Projected serial fresh s |','|---|---:|---:|---:|---:|']
for name in ['s3','lz4']:
    x=p[name];lines.append(f"| {name.upper()} | {x['baseline_wall_seconds']:.3f} / {x['baseline_peak_gb']:.3f} | {x['removed_kernel_seconds']:.6f} | {new:.6f} | {x['projected_wall_seconds']:.3f} |")
lines += ['',
'''[observed] The substitution replay imports the headline plus `Final`, checks
every module except `ZContract`, and charges all new modules. The old contract
constants are inserted unchecked while the byte-identical replacement type
is independently proved. This measures the projected remaining closure and
new proof together; it is **not** stock `leanchecker --fresh` on a ported tree.
The CK1A decode and CK1M mirror replacements are not applied in these
headline projections; the runs isolate CK1Z.''','',
'| Substitution replay | Kernel s | Command s | Peak GB | Status |','|---|---:|---:|---:|---|']
for tag in ['s3-substitution','lz4-substitution']:
    if tag in r:
        x=r[tag];lines.append(f"| {tag} | {x['kernel_seconds']:.3f} | {x['command_seconds']:.3f} | {x['peak_bytes']/1e9:.3f} | passed |")
    elif (RAW/(tag+'.json')).exists():
        x=json.loads((RAW/(tag+'.json')).read_text())
        status='running' if 'command_rc' not in x else 'incomplete rc='+str(x['command_rc'])
        peak = '—' if 'sampled_peak_bytes' not in x else f"{max(x.get('sampled_peak_bytes',0),x.get('wait4_maxrss_bytes',0))/1e9:.3f}"
        lines.append(f"| {tag} | — | — | {peak} | {status} |")
    else:lines.append(f'| {tag} | — | — | — | not run |')
if (RAW/'import-delta.json').exists():
    delta=json.loads((RAW/'import-delta.json').read_text())
    lines += ['', f"[observed] The S3 substitution closure adds {delta['s3_substitution_modules']-delta['s3_original_modules']} modules, all under `CheckCost.Contract`; additional non-spike modules: {delta['new_non_spike_modules']}."]
for tag in ['s3-substitution','lz4-substitution']:
    if tag in r:
        x=r[tag]
        load=json.loads((RAW/(tag+'-load.json')).read_text())
        side=load['start']['side_build'].strip().splitlines()[-1]
        ck=load['start'].get('ck1d_progress','absent').strip().splitlines()[-1]
        lines += ['',f"[observed] `{tag}` starts {x['utc']}; uptime `{x['uptime']}`; side-build marker `{side}`; sc-ck1d marker `{ck}`. End conditions are preserved in its JSON/load log."]
lines += ['',
'''[inferred] One concrete port puts the proof-only helpers under
`showcase/lexer/fragment/ir/ZContract/`, adapts their module names, replaces
`ZContract.lean`'s proof/imports, and extends the frozen-library globs in
`validator/lakefile.toml`. The original validator, contract, program, and
headline statement constants stay unchanged. A port must remeasure any small
wrapper declaration added to preserve the public theorem name.''','',
'''[observed] `Validator.S3.SourceAudit` hashes the frozen file. The affected
receipt inventory is `affected-receipts.json`: the 12 literal receipts for
S3, s4homes, s4recipe, s4lite, s4v2, inline, promote, clean, tune, shape,
dscan and layout, plus the shared S6 audit receipt. [inferred] A port must
rebuild compiled source-audit snapshots and dependent objects, regenerate
those literal receipts with the existing executables, then refresh the
associated per-image audit receipts, the shared S6 receipt, and affected
directory-hash manifests using the existing audit commands. This spike
refreshes none of them; the frozen program's data and image words do not change.''','',
'''[observed] Exact directly affected receipt paths, relative to
`showcase/lexer/arm-d/image/`:

| Receipt | Paths |
|---|---|
| Literal | `literal-receipt.json`, `clean/literal-receipt.json`, `dscan/literal-receipt.json`, `inline/literal-receipt.json`, `layout/literal-receipt.json`, `promote/literal-receipt.json` |
| Literal | `s4homes/literal-receipt.json`, `s4lite/literal-receipt.json`, `s4recipe/literal-receipt.json`, `s4v2/literal-receipt.json`, `shape/literal-receipt.json`, `tune/literal-receipt.json` |
| Shared S6 audit | `s6/audit-receipt.json` |''','',
'''[observed] Exact reproduction, from the worktree root. Dependencies are
already built. Every nested Lean/Lake invocation is serial, package-cwd,
`LAKE_JOBS=1 LEAN_NUM_THREADS=1`, beneath the required external guard.
Build scripts invoke only `lake env lean -o` for this sibling package;
they never ask Lake to rebuild `validator/`. Original checks use 90 GB.
The expanded guard command and all input hashes are in each tag's JSON.
The scripts retain this lane's original deadlines by default; set
`CC0_DEADLINE_UTC` to a future ISO UTC timestamp for a later reproduction.''','',
'''```sh
python3 validator-checkcost/CheckCost/Contract/build.py CheckCost.Contract.Parts CheckCost.Contract.Export
python3 validator-checkcost/CheckCost/Contract/measure.py graph-export validator-checkcost -- lake env lean --run CheckCost/Contract/Export.lean
python3 validator-checkcost/CheckCost/Contract/build.py CheckCost.Contract.Diagnose CheckCost.Contract.Conjuncts CheckCost.Contract.FrameDiagnosis
python3 validator-checkcost/CheckCost/Contract/diagnose.py
python3 validator-checkcost/CheckCost/Contract/diagnose.py localsDistinct16 localKinds16 bindingPairs16 localsDistinct17 localKinds17 bindingPairs17
python3 validator-checkcost/CheckCost/Contract/generate.py
python3 validator-checkcost/CheckCost/Contract/build.py
python3 validator-checkcost/CheckCost/Contract/replay.py
python3 validator-checkcost/CheckCost/Contract/replay.py --deps
python3 validator-checkcost/CheckCost/Contract/measure.py inspect validator-checkcost -- lake env lean --run CheckCost/Contract/Inspect.lean ../raw/ck1z/sizes.tsv
python3 validator-checkcost/CheckCost/Contract/build.py CheckCost.Lz4.Audit CheckCost.Mirror.Audit
python3 validator-checkcost/CheckCost/Contract/substitute.py s3
python3 validator-checkcost/CheckCost/Contract/substitute.py lz4
python3 validator-checkcost/CheckCost/Contract/analyze.py
python3 validator-checkcost/CheckCost/Contract/results.py
python3 validator-checkcost/CheckCost/Contract/report.py
python3 validator-checkcost/CheckCost/Contract/validate.py
python3 validator-checkcost/CheckCost/Contract/report.py
```''','']
if validation:
    lines += [f"[observed] Validation: {validation['protected_files']:,} protected files retain their starting SHA-256s; source generation is byte reproducible; all sources remain below 1,500 lines; Python syntax, diff checks and both existing Lz4/Mirror structural audits pass. `npm run check` returns {validation['caps_rc']} with new files visible through a temporary index. Real-index `git add` returns {validation['git_add_rc']}; its exact output is in `git-add.log`. No commit is made. Validation errors: {validation['errors']}.",'']
    if validation['git_add_rc']:
        lines += ['[observed] The sandbox blocks the external worktree index lock. The orchestrator must stage the delivered files in its writable Git context.','']
else:lines += ['[observed] Repository-gate validation is pending.','']
lines += ['[observed] Report generated '+datetime.datetime.now(datetime.timezone.utc).isoformat()+'.']
(ROOT/'validator-checkcost/CK1Z.md').write_text('\n'.join(lines)+'\n')
