#!/usr/bin/env python3
"""[observed] Validate coverage and price the measured, redirected declaration DAG."""
import collections
import hashlib
import json
import statistics
from pathlib import Path

PACKAGE = Path(__file__).resolve().parent
ROOT = PACKAGE.parent
RAW = ROOT/'raw/ck1l'


def events(tag):
    rows = {}
    for line in (RAW/(tag+'.tsv')).read_text().splitlines():
        cols = line.split('\t')
        if cols[0] != 'end':
            continue
        _, finish, module, name, kind, nanos = cols
        assert name not in rows, (tag, name)
        rows[name] = {'module': module, 'kind': kind, 'kernel_seconds': int(nanos)/1e9}
    return rows


def price(graph):
    degrees = {n: len(v['deps']) for n,v in graph.items()}
    consumers = collections.defaultdict(list)
    for n,v in graph.items():
        for d in v['deps']:
            assert d in graph, (n,d)
            consumers[d].append(n)
    ready = collections.deque(n for n,d in degrees.items() if not d)
    cp, previous = {}, {}
    while ready:
        n = ready.popleft()
        p = max(graph[n]['deps'], key=cp.get, default=None)
        previous[n] = p
        cp[n] = graph[n]['kernel_seconds'] + (cp[p] if p else 0)
        for c in consumers[n]:
            degrees[c] -= 1
            if not degrees[c]:
                ready.append(c)
    assert len(cp) == len(graph), 'dependency cycle'
    n = max(cp, key=cp.get)
    critical = cp[n]
    path = []
    while n is not None:
        path.append({'name':n, 'kernel_s':graph[n]['kernel_seconds']})
        n = previous[n]
    serial = sum(v['kernel_seconds'] for v in graph.values())
    return {'units':len(graph),'serial_s':serial,'cp_s':critical,
            'max_cp_sum_over_4_s':max(critical,serial/4),'path':list(reversed(path))}


def main():
    coverage = json.loads((RAW/'coverage.json').read_text())
    result = {'families':{},'rows':{}}
    new_names = set()
    paired_weights = {}
    for family in ['local','partition']:
        values = {}
        for variant in ['original','replacement']:
            runs = []
            sets = []
            samples = collections.defaultdict(list)
            for repetition in range(1,4):
                tag = f'{family}-{variant}-{repetition}'
                meta = json.loads((RAW/(tag+'.json')).read_text())
                assert meta['rc'] == 0
                rows = events(tag)
                for n,v in rows.items():
                    samples[n].append(v['kernel_seconds'])
                sets.append(set(rows))
                expected = set(coverage['original_'+family]) if variant == 'original' else None
                if expected is not None:
                    assert set(rows) == expected, tag
                else:
                    assert all(row['module'] in coverage['replacement_'+family+'_modules']
                               for row in rows.values()), tag
                    new_names.update(rows)
                total = sum(r['kernel_seconds'] for r in rows.values())
                assert abs(total-meta['kernel_s']) < 1e-8
                helper_modules = {'CheckCostLayout.FrozenForms', 'CheckCostLayout.Parameterized'} \
                    if family == 'local' else set(coverage['replacement_partition_modules']) - \
                    {'CheckCostLayout.PartitionProofs','CheckCostLayout.Partitions'}
                helper = sum(v['kernel_seconds'] for v in rows.values() if v['module'] in helper_modules)
                row = {'kernel_s':total,'peak_gb':meta['peak_tree_gb'],'units':len(rows),
                       'helper_s':helper,'largest_unit':meta['largest_unit'],
                       'wall_s':meta['wall_s'],'start':meta['start'],'end':meta['end']}
                runs.append(row)
                result['rows'][tag] = row
            assert sets[0] == sets[1] == sets[2]
            if variant == 'replacement':
                paired_weights.update({n:statistics.median(v) for n,v in samples.items()})
            values[variant] = {'kernel_s':statistics.median(r['kernel_s'] for r in runs),
                'peak_gb':statistics.median(r['peak_gb'] for r in runs),
                'max_peak_gb':max(r['peak_gb'] for r in runs),
                'helper_s':statistics.median(r['helper_s'] for r in runs),
                'largest_unit':max((r['largest_unit'] for r in runs),key=lambda r:r['kernel_s']),
                'units':runs[0]['units']}
        values['factor'] = values['original']['kernel_s']/values['replacement']['kernel_s']
        result['families'][family] = values
    pairs = dict(line.split('\t') for line in (RAW/'statement-pairs.tsv').read_text().splitlines())
    assert set(pairs.values()) <= new_names
    baseline_path = ROOT/'raw/cc0w/layout-PROFILE.selection-graph.json'
    baseline = json.loads(baseline_path.read_text())
    result['baseline'] = price(baseline)
    result['baseline_sha256'] = hashlib.sha256(baseline_path.read_bytes()).hexdigest()
    deps = {}
    for line in (RAW/'deps.tsv.deps.tsv').read_text().splitlines():
        name,module,safety,*refs = line.split('\t')
        deps[name] = refs
    meta = json.loads((RAW/'substitution.json').read_text())
    assert meta['rc'] == 0
    rows = events('substitution')
    assert set(rows) == set(coverage['untouched']) | new_names
    assert set(rows).isdisjoint(pairs)
    # [observed] These are the constructor/recursor members validated with Table.
    table = 'CheckCostLayout.Indexed.Table'
    aliases = {table+'.'+suffix:table for suffix in ['leaf','node','rec']}
    graph = {}
    for name,row in rows.items():
        references = {aliases.get(pairs.get(d,d),pairs.get(d,d)) for d in deps[name]}
        graph[name] = {**row,'deps':sorted((references & rows.keys())-{name}),
                      'fixed_deps':sorted(references-rows.keys())}
    # [observed] Cross-check unchanged selected edges against the independent 0b graph.
    for name in coverage['untouched']:
        expected = {pairs.get(d,d) for d in baseline[name]['deps']}
        assert set(graph[name]['deps']) == expected, name
    result['substitution'] = {**price(graph),'peak_gb':meta['peak_tree_gb'],
                            'wall_s':meta['wall_s'],'start':meta['start'],'end':meta['end']}
    paired_graph = {n:{**v,'kernel_seconds':paired_weights.get(n,v['kernel_seconds'])}
                    for n,v in graph.items()}
    result['paired_weight_projection'] = price(paired_graph)
    result['substitution_family_s'] = {
        family:sum(v['kernel_seconds'] for v in graph.values()
                   if v['module'] in coverage['replacement_'+family+'_modules'])
        for family in ['local','partition']}
    result['largest_replacement'] = max(
        [dict(row['largest_unit'],run=tag) for tag,row in result['rows'].items()
         if '-replacement-' in tag] +
        [{'name':n,'kernel_s':r['kernel_seconds'],'run':'substitution'}
         for n,r in rows.items() if n in new_names], key=lambda r:r['kernel_s'])
    result['substitution']['largest_unit'] = max(
        [{'name':n,'kernel_s':r['kernel_seconds']} for n,r in rows.items()],key=lambda r:r['kernel_s'])
    result['proof_shape_pass'] = result['largest_replacement']['kernel_s'] <= 3 and \
        max([result['families'][f]['replacement']['max_peak_gb'] for f in ['local','partition']]
            + [meta['peak_tree_gb']]) <= 8
    (RAW/'substitution-graph.json').write_text(json.dumps(graph,separators=(',',':'))+'\n')
    (RAW/'paired-weight-graph.json').write_text(json.dumps(paired_graph,separators=(',',':'))+'\n')
    (RAW/'results.json').write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps({k:v for k,v in result.items() if k not in ['rows']},indent=2))


if __name__ == '__main__':
    main()
