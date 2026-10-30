#!/usr/bin/env python3
"""[inferred] Paired-round attribution and order sensitivity, not hardware shares."""
import sys
sys.dont_write_bytecode = True
import itertools
import json
from pathlib import Path
import random
import statistics as st
from attribution import RAW, VARIANTS, C_VARIANTS, sha, B, ROOT

PORT = {
    (): 'rust-frozen', ('V',): 'rust-vector', ('F',): 'rust-fused', ('S',): 'rust-state',
    ('F', 'V'): 'rust-vector-fused', ('S', 'V'): 'rust-state-vector',
    ('F', 'S'): 'rust-state-fused', ('F', 'S', 'V'): 'rust-state-vector-fused',
}
DIRECT = dict(PORT)
DIRECT.update({(): 'rust-direct-scalar', ('F',): 'rust-direct-scalar-fused',
               ('S',): 'rust-direct-scalar-state', ('F', 'S'): 'rust-direct-scalar-state-fused'})
HAND = {
    (): 'b-scalar-no-fused-snapshot', ('V',): 'b-no-shape-snapshot',
    ('F',): 'b-scalar-snapshot', ('S',): 'b-scalar-no-fused',
    ('F', 'V'): 'b-snapshot', ('S', 'V'): 'b-no-shape',
    ('F', 'S'): 'b-scalar', ('F', 'S', 'V'): 'b',
}

def attribution(times, cube):
    marginals = {k: [] for k in 'VFS'}
    for order in itertools.permutations('VFS'):
        active = []
        for feature in order:
            before = cube[tuple(sorted(active))]
            active.append(feature)
            after = cube[tuple(sorted(active))]
            marginals[feature].append(times[before] - times[after])
    return {f: dict(shapley_ms=st.mean(ds), order_min_ms=min(ds), order_max_ms=max(ds))
            for f, ds in marginals.items()}

def components(times):
    parts = attribution(times, DIRECT)
    return {
        '1 vector': parts['V']['shapley_ms'],
        '2 fusion': parts['F']['shapley_ms'],
        '2 padded scan/control': times['rust-frozen'] - times['rust-direct-scalar'],
        '2 prefix/pair': times['rust-state-vector-fused'] - times['rust-all'],
        '3 state': parts['S']['shapley_ms'],
        '4 representation': 0,
        '5 source/compiler': times['c'] - times['rust-frozen'],
        'unassigned endpoint': times['rust-all'] - times['b'],
    }

def main():
    sessions = []
    table = []
    for session in [4, 5]:
        path = RAW / f'session-{session}.jsonl'
        data = [json.loads(s) for s in path.read_text().splitlines()]
        assert len(data) == 11 * (len(VARIANTS) + len(C_VARIANTS) + 1)
        assert all(r['bytes_consumed'] == r['bytes'] == 1451061 and r['tokens'] == 259741
                   and r['refusals'] == 0 and r['iters'] == 101 for r in data)
        by_round = {}
        for row in data:
            by_round.setdefault(row['round'], {})[Path(row['binary']).name] = row['ns_median'] / 1e6
        names = list(by_round[1])
        times = {name: st.median(r[name] for r in by_round.values()) for name in names}
        rng = random.Random(1234 + session)
        samples = []
        rounds = list(by_round.values())
        for _ in range(4000):
            resampled = rng.choices(rounds, k=len(rounds))
            samples.append(components({name: st.median(r[name] for r in resampled) for name in names}))
        estimates = components(times)
        intervals = {}
        for name in estimates:
            ordered = sorted(r[name] for r in samples)
            intervals[name] = [ordered[99], ordered[3899]]
        info = dict(session=session, times_ms=times, port=attribution(times, PORT),
                    direct=attribution(times, DIRECT),
                    hand=attribution(times, HAND), components_ms=estimates,
                    paired_bootstrap_95_ms=intervals,
                    start=data[0]['timestamp_utc'], end=data[-1]['timestamp_utc'],
                    load_1=[min(r['load_avg'][0] for r in data), max(r['load_avg'][0] for r in data)])
        sessions.append(info)
        for name in ['b', 'c', *[n for n in VARIANTS if n != 'b'], *C_VARIANTS]:
            values = [r[name] for r in rounds]
            table.append(dict(session=session, name=name, ms=times[name], lo=min(values), hi=max(values),
                              b=times[name]/times['b'], c=times[name]/times['c']))
    (RAW / 'analysis.json').write_text(json.dumps(sessions, indent=2) + '\n')
    (RAW / 'table.json').write_text(json.dumps(table, indent=2) + '\n')
    for s in sessions:
        print(json.dumps({k:v for k,v in s.items() if k != 'times_ms'}, indent=2))
    print('| Variant | A ms [min–max] | /b | /c | B ms [min–max] | /b | /c |')
    print('|---|---:|---:|---:|---:|---:|---:|')
    for row in [r for r in table if r['session'] == 4]:
        other = next(r for r in table if r['session'] == 5 and r['name'] == row['name'])
        def cell(r):
            return f'{r["ms"]:.3f} [{r["lo"]:.3f}–{r["hi"]:.3f}] | {r["b"]:.3f} | {r["c"]:.3f}'
        print(f'| `{row["name"]}` | {cell(row)} | {cell(other)} |')
    sources = [B / 'Cargo.toml', *sorted((B / 'src').glob('*.rs')),
               *sorted((B.parent / 'arm-c/laser').glob('*')),
               *sorted(p for p in Path(__file__).parent.iterdir() if p.is_file())]
    receipt = {str(p.relative_to(ROOT)): sha(p) for p in sources if p.is_file()}
    (RAW / 'source-hashes.json').write_text(json.dumps(receipt, indent=2) + '\n')

if __name__ == '__main__': main()
