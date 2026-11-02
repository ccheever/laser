#!/usr/bin/env python3
"""[observed] Analyze selected additions; projections are explicitly labeled in CK1M.md."""
import hashlib
import json
from pathlib import Path
import statistics

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
RAW = ROOT / 'raw/ck1m'
facts = json.loads((HERE / 'facts.json').read_text())

def events(path):
    if not path.exists():
        return []
    return [l.split('\t') for l in path.read_text().splitlines() if l.startswith('end\t')]

def completed(tag):
    path = RAW / (tag+'.json')
    return path.exists() and json.loads(path.read_text()).get('command_rc') == 0

def category(row):
    return 'replacement' if row[2].startswith('CheckCost.Mirror') else 'original'

def median(xs):
    return statistics.median(xs) if xs else None

runs = []
for variant in ['original', 'replacement', 'paired']:
    for rep in [1, 2, 3]:
        tag = f'{variant}-{rep}'
        if not completed(tag):
            continue
        rows = events(RAW/(tag+'.tsv'))
        meta = json.loads((RAW/(tag+'.json')).read_text())
        expected = {f['original'] for f in facts} if variant == 'original' else {f['replacement'] for f in facts}
        if variant == 'paired':
            expected |= {f['original'] for f in facts}
        actual = {r[3] for r in rows}
        assert expected <= actual, (tag, expected - actual)
        old = sum(int(r[5])/1e9 for r in rows if category(r) == 'original')
        new = sum(int(r[5])/1e9 for r in rows if category(r) == 'replacement')
        assert variant != 'original' or new == 0
        assert variant != 'replacement' or old == 0
        transitions = sum(category(a) != category(b) for a, b in zip(rows, rows[1:]))
        runs.append({'tag': tag, 'variant': variant, 'rep': rep, 'checked_additions': len(rows),
                     'original_kernel_seconds': old, 'replacement_kernel_seconds': new,
                     'kernel_seconds': old+new, 'transitions': transitions,
                     'utc': meta['utc'], 'uptime': meta['uptime'], 'uptime_end': meta['uptime_end'],
                     'command_seconds': meta['command_seconds'],
                     'peak_gb': meta['sampled_peak_bytes']/1e9})

old_totals = [r['kernel_seconds'] for r in runs if r['variant'] == 'original']
new_totals = [r['kernel_seconds'] for r in runs if r['variant'] == 'replacement']
old_median, new_median = median(old_totals), median(new_totals)
new_runs = [events(RAW/(r['tag']+'.tsv')) for r in runs if r['variant'] == 'replacement']
old_runs = [events(RAW/(r['tag']+'.tsv')) for r in runs if r['variant'] == 'original']
new_names = {row[3] for rows in new_runs for row in rows}
new_decl_medians = {n: median([sum(int(r[5])/1e9 for r in rows if r[3] == n) for rows in new_runs]) for n in new_names}
new_projection_cost = sum(new_decl_medians.values()) if new_decl_medians else None
modules = sorted({r[2] for rows in new_runs for r in rows})
module_totals = {m: median([sum(int(r[5])/1e9 for r in rows if r[2] == m) for rows in new_runs]) for m in modules}
bridge = median([sum(int(r[5])/1e9 for r in rows if r[2] != 'CheckCost.Mirror.Snapshots') for rows in new_runs])
per_function = []
for f in facts:
    def cost(rows, name):
        return sum(int(r[5])/1e9 for r in rows if r[3] == name or r[3].startswith(name+'.'))
    old = median([cost(rows, f['original']) for rows in old_runs])
    new = median([cost(rows, f['replacement']) for rows in new_runs])
    per_function.append({**f, 'original_seconds': old, 'replacement_proof_seconds': new})

stage_project = events(RAW/'s3-project-stage0.tsv')
stage_marginal = events(RAW/'s3-marginal-stage0.tsv')
def is_old(row):
    return row[2].startswith('Validator.Lower.FragmentV1.CertificateLexerParts.F')
old_stage = sum(int(r[5])/1e9 for r in stage_project if is_old(r))
old_marginal_stage = sum(int(r[5])/1e9 for r in stage_marginal if is_old(r))
projected = None
if new_projection_cost is not None and stage_project:
    image_stage = 1722.8033102200002
    fresh_wall = 2951.7126739170003
    marginal_kernel = sum(int(r[5])/1e9 for r in stage_marginal)
    saving = old_stage - new_projection_cost
    projected = {'replacement_sum_of_declaration_medians_seconds': new_projection_cost,
                 'stage0_removed_seconds': old_stage,
                 'serial_fresh_saving_seconds': saving,
                 'serial_fresh_baseline_wall_seconds': fresh_wall,
                 'serial_fresh_projected_wall_seconds': fresh_wall-saving,
                 'serial_fresh_factor': fresh_wall/(fresh_wall-saving),
                 'image_stage0_kernel_seconds': image_stage,
                 'new_lowered_image_projected_kernel_seconds': image_stage-saving,
                 'new_lowered_image_factor': image_stage/(image_stage-saving),
                 'direct_marginal_baseline_kernel_seconds': marginal_kernel,
                 'direct_marginal_removed_seconds': old_marginal_stage,
                 'direct_marginal_projected_kernel_seconds': marginal_kernel-old_marginal_stage+new_projection_cost,
                 'layout_dscan_T1_cached_mirror_saving_seconds': 0}

result = {'runs': runs, 'original_samples': old_totals, 'replacement_samples': new_totals,
          'original_median_seconds': old_median, 'replacement_median_seconds': new_median,
          'family_factor': old_median/new_median if old_median and new_median else None,
          'bridge_median_seconds': bridge, 'new_module_medians': module_totals,
          'new_declaration_medians': new_decl_medians, 'per_function': per_function,
          'projection': projected}
(RAW/'results.json').write_text(json.dumps(result, indent=2)+'\n')
print(json.dumps({k:v for k,v in result.items() if k not in ['new_declaration_medians','per_function']},indent=2))

terms = RAW / 'terms.tsv'
if terms.exists():
    rows = [l.split('\t') for l in terms.read_text().splitlines()[1:]]
    top = next(row for row in rows if row[0] == 'CheckCost.Mirror.lowerFunctionState_eq')
    bridge_terms = [row for row in rows if row[2] == 'theorem' and row[1] != 'CheckCost.Mirror.Snapshots']
    def olean_bytes(module):
        return (ROOT/'validator-checkcost/.lake/build/lib/lean'/(module.replace('.', '/')+'.olean')).stat().st_size
    bridge_modules = [m for m in modules if m not in ['CheckCost.Mirror.Snapshots', 'CheckCost.Mirror.Audit']]
    sizes = {'top_theorem_value_distinct_nodes': int(top[4]),
             'top_theorem_type_distinct_nodes': int(top[3]),
             'bridge_theorems': len(bridge_terms),
             'bridge_theorem_value_nodes_sum': sum(int(row[4]) for row in bridge_terms),
             'bridge_olean_bytes': sum(olean_bytes(m) for m in bridge_modules),
             'function_olean_bytes': olean_bytes('CheckCost.Mirror.Function'),
             'snapshots_olean_bytes': olean_bytes('CheckCost.Mirror.Snapshots'),
             'original_mirror_olean_bytes': sum((ROOT/'validator/.lake/build/lib/lean/Validator/Lower/FragmentV1/CertificateLexerParts'/f'F{i:02d}.olean').stat().st_size for i in range(18)),
             'modules': {m: olean_bytes(m) for m in bridge_modules}}
    (RAW/'size.json').write_text(json.dumps(sizes, indent=2)+'\n')

# [observed] Exact cost coverage and proof dependencies, independent of pretty printing.
dep_file = RAW/'deps.tsv.deps.tsv'
if dep_file.exists():
    deps = [line.split('\t') for line in dep_file.read_text().splitlines()]
    graph = {row[0]: row[3:] for row in deps}
    selected_new = {row[0] for row in deps if row[1].startswith('CheckCost.Mirror') and row[2]=='safe'}
    expected_old = {row[3] for row in stage_project if is_old(row)}
    for run in runs:
        actual = {row[3] for row in events(RAW/(run['tag']+'.tsv'))}
        expected = set(expected_old if run['variant']=='original' else selected_new)
        if run['variant']=='paired':
            expected |= expected_old
        assert actual == expected, (run['tag'], expected-actual, actual-expected)
    def references(seeds):
        todo, reached = list(seeds), set()
        while todo:
            name = todo.pop()
            if name in reached:
                continue
            reached.add(name)
            todo.extend(graph.get(name, []))
        return reached
    replacements_reached = references(f['replacement'] for f in facts)
    assert not (expected_old & replacements_reached)
    generic_reached = references(['CheckCost.Mirror.lowerFunctionState_eq'])
    concrete = sorted(n for n in generic_reached if n.startswith('LaserFragment.') or
                      n.startswith('Validator.Lower.FragmentV1Alloc.lexer'))
    assert not concrete, concrete
    coverage = {'new_checked_additions':len(selected_new), 'old_checked_additions':len(expected_old),
                'accepted_runs':len(runs), 'exact_sets_match':True,
                'replacement_references_to_old_mirror_family':[],
                'generic_references_to_lexer_literals':concrete}
    (RAW/'coverage.json').write_text(json.dumps(coverage,indent=2)+'\n')
