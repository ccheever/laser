#!/usr/bin/env python3
"""[observed] Summarize repeated kernel timings and substitute measured replacements.
[inferred] The dependency DAG schedule excludes import and worker overhead.
"""
import collections
import functools
import hashlib
import heapq
import json
from pathlib import Path
import statistics

PKG = Path(__file__).resolve().parent
ROOT = PKG.parent
RAW = ROOT / 'raw/ck1a'
STAGE0 = ROOT / 'raw/cc0'
FACTS = json.loads((PKG / 'facts.json').read_text())


def profile(tag):
    rows = {}
    for line in (RAW / (tag + '.tsv')).read_text().splitlines():
        c = line.split('\t')
        if c[0] == 'end':
            assert c[3] not in rows, (tag, c[3])
            rows[c[3]] = dict(module=c[2], kind=c[4], seconds=int(c[5]) / 1e9)
    meta = json.loads((RAW / (tag + '.json')).read_text())
    assert meta['command_rc'] == 0, tag
    return rows


def dependencies(path):
    result = {}
    for line in path.read_text().splitlines():
        name, module, safe, *refs = line.split('\t')
        result[name] = refs
    return result


def scheduling(weights, references):
    graph = {n: set(references.get(n, [])) & weights.keys() - {n} for n in weights}
    successors = collections.defaultdict(list)
    for n, refs in graph.items():
        for ref in refs:
            successors[ref].append(n)
    active = set()

    @functools.lru_cache(None)
    def critical(n):
        assert n not in active, ('cycle', n)
        active.add(n)
        best = max((critical(d) for d in graph[n]), default=(0, []), key=lambda x: x[0])
        active.remove(n)
        return best[0] + weights[n], best[1] + [n]

    @functools.lru_cache(None)
    def downstream(n):
        return weights[n] + max((downstream(d) for d in successors[n]), default=0)

    def schedule(workers):
        remaining = {n: len(refs) for n, refs in graph.items()}
        ready = [(-downstream(n), n) for n, count in remaining.items() if count == 0]
        heapq.heapify(ready)
        running = []
        now = 0
        done = set()
        while ready or running:
            while ready and len(running) < workers:
                _, n = heapq.heappop(ready)
                heapq.heappush(running, (now + weights[n], n))
            now = running[0][0]
            completed = []
            while running and running[0][0] <= now:
                completed.append(heapq.heappop(running)[1])
            for n in completed:
                done.add(n)
                for nxt in successors[n]:
                    remaining[nxt] -= 1
                    if remaining[nxt] == 0:
                        heapq.heappush(ready, (-downstream(nxt), nxt))
        assert len(done) == len(weights)
        return now

    longest, chain = max((critical(n) for n in graph), key=lambda x: x[0])
    return dict(total_kernel_seconds=sum(weights.values()), critical_path_seconds=longest,
                critical_path=[dict(name=n, seconds=weights[n]) for n in chain],
                edges=sum(map(len, graph.values())),
                ideal_schedule_seconds={str(w): schedule(w) for w in [1, 2, 4, 8]})


def main():
    originals = {r['original'] for r in FACTS}
    families = collections.defaultdict(set)
    for r in FACTS:
        families[r['family']].add(r['original'])
    runs = {v: [profile(f'{v}-{i}') for i in [1, 2, 3]] for v in ['original', 'array', 'tree']}
    assert all(set(r) == originals for r in runs['original'])
    for variant in ['array', 'tree']:
        assert all(set(r) == set(runs[variant][0]) for r in runs[variant])
    stage0 = json.loads((STAGE0 / 'derived.json').read_text())['profiles']['lz4-project']['declarations']
    affected = set(json.loads((STAGE0 / 'lz4-dependence.json').read_text())['affected'])
    before = {r['name']: r['seconds'] for r in stage0 if r['name'] in affected}
    assert originals <= before.keys()
    baseline_refs = dependencies(STAGE0 / 'lz4-deps.tsv.deps.tsv')
    new_refs = dependencies(RAW / 'deps.tsv.deps.tsv')
    result = dict(method='median of three interleaved repetitions; declaration medians for projection',
                  original_count=len(originals), original_covered_stage0_seconds=sum(before[n] for n in originals),
                  unchanged_stage0_seconds=sum(t for n, t in before.items() if n not in originals),
                  stage0_image_kernel_seconds=sum(before.values()),
                  baseline_scheduling=scheduling(before, baseline_refs), variants={})
    for variant in ['array', 'tree']:
        key = 'ArrayFacts' if variant == 'array' else 'TreeFacts'
        chosen = [r for r in FACTS if r['variant'] == key or r['family'] in ['Image', 'Static', 'Footprint', 'ABI']]
        mapping = {r['original']: r['new'] for r in chosen}
        assert set(mapping) == originals
        median = {n: statistics.median(r[n]['seconds'] for r in runs[variant]) for n in runs[variant][0]}
        bridges = {n for n, r in runs[variant][0].items() if r['module'] in ['CheckCost.Lz4.Table', 'CheckCost.Lz4.Tree']}
        bridge_runs = [sum(r[n]['seconds'] for n in bridges) for r in runs[variant]]
        table = []
        for family, old_names in families.items():
            modules = {'CheckCost.Lz4.' + r['variant'] + r['family'] for r in chosen if r['family'] == family}
            new_names = {n for n, r in runs[variant][0].items() if r['module'] in modules}
            old_times = [sum(r[n]['seconds'] for n in old_names) for r in runs['original']]
            payload_times = [sum(r[n]['seconds'] for n in new_names) for r in runs[variant]]
            inclusive = [p + b for p, b in zip(payload_times, bridge_runs)]
            old = statistics.median(old_times)
            new = statistics.median(inclusive)
            table.append(dict(family=family, count=len(old_names), original_runs=old_times,
                              payload_runs=payload_times, inclusive_runs=inclusive,
                              original_kernel_seconds=old, payload_kernel_seconds=statistics.median(payload_times),
                              new_kernel_seconds_including_bridge=new, factor=old / new))
        weights = {n: t for n, t in before.items() if n not in originals}
        weights.update(median)
        refs = {}
        for n in weights:
            deps = new_refs[n] if n in median else baseline_refs.get(n, [])
            refs[n] = {mapping.get(d, d) for d in deps}
        totals = [sum(r[n]['seconds'] for n in r) for r in runs[variant]]
        original_totals = [sum(r[n]['seconds'] for n in r) for r in runs['original']]
        result['variants'][variant] = dict(
            family_table=table, bridge_declarations=sorted(bridges), bridge_runs=bridge_runs,
            bridge_median_seconds=statistics.median(bridge_runs),
            original_total_runs=original_totals, new_total_runs=totals,
            original_total_median_seconds=statistics.median(original_totals),
            new_total_median_seconds=statistics.median(totals),
            combined_factor=statistics.median(original_totals) / statistics.median(totals),
            declaration_median_seconds=median,
            new_total_declaration_medians_seconds=sum(median.values()),
            projected_scheduling=scheduling(weights, refs))
        (RAW / (variant + '-replacement.tsv')).write_text('original\tstage0_seconds\tnew\tnew_median_seconds\n' + ''.join(
            f'{old}\t{before[old]:.9f}\t{new}\t{median[new]:.9f}\n' for old, new in sorted(mapping.items())))
    if all((RAW / f'paired-{i}.inner.json').exists() for i in [1, 2, 3]):
        paired = []
        expected = set().union(*(set(runs[v][0]) for v in runs))
        for i in [1, 2, 3]:
            tag = f'paired-{i}'
            prof = profile(tag)
            assert set(prof) == expected
            order = []
            for line in (RAW / (tag + '.tsv')).read_text().splitlines():
                c = line.split('\t')
                if c[0] == 'end':
                    order.append('original' if c[3] in originals else 'new')
            paired.append(dict(tag=tag, declarations=len(prof),
                               original_new_transitions=sum(a != b for a, b in zip(order, order[1:])),
                               kernel_seconds={v: sum(prof[n]['seconds'] for n in runs[v][0])
                                               for v in runs}))
        result['same_process_interleaved'] = paired
    (RAW / 'results.json').write_text(json.dumps(result, indent=2) + '\n')
    lines = ['[observed] Median kernel seconds over three interleaved repetitions. Each family',
             'standalone total includes the full shared bridge; these rows do not add.',
             'The combined total pays for that bridge once. Factors use the standalone totals.', '']
    for variant, data in result['variants'].items():
        lines += [f'[observed] {variant}: bridge {data["bridge_median_seconds"]:.6f} s.', '',
                  '| Family | Facts | Original s | New s, bridge included | Factor |',
                  '|---|---:|---:|---:|---:|']
        for row in data['family_table']:
            lines.append(f'| {row["family"]} | {row["count"]} | {row["original_kernel_seconds"]:.6f} | '
                         f'{row["new_kernel_seconds_including_bridge"]:.6f} | {row["factor"]:.2f}× |')
        lines += [f'| Combined, bridge once | {len(originals)} | {data["original_total_median_seconds"]:.6f} | '
                  f'{data["new_total_median_seconds"]:.6f} | {data["combined_factor"]:.2f}× |', '',
                  f'[inferred] Projected image kernel total: {data["projected_scheduling"]["total_kernel_seconds"]:.6f} s; '
                  f'declaration critical path {data["projected_scheduling"]["critical_path_seconds"]:.6f} s.', '']
    (RAW / 'tables.md').write_text('\n'.join(lines))
    print('\n'.join(lines))


if __name__ == '__main__':
    main()
