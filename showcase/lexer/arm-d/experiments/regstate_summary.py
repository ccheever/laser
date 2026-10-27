#!/usr/bin/env python3
"""Reconcile regstate timings, independent software counts and process cycles.

@ref LLP 0002.003#36-benchmark-discipline — bind every observation to checked words.
"""
import json

import regstate
import parity

NAMES = ['arm-c', 'loop-global', 'parity-ranges', 'tables-state-fixed', 'ranges-state-fixed',
         'tables-locals', 'ranges-locals', 'tables-buffers', 'ranges-buffers',
         'tables-chains', 'ranges-chains', 'tables-flex', 'ranges-flex',
         'tables-scavenge', 'ranges-scavenge', 'tables-addresses', 'ranges-addresses',
         'ranges-predicates', 'ranges-casefold', 'tables-schedule', 'ranges-schedule']


def write(name, value):
    (regstate.RAW / (name+'.json')).write_text(json.dumps(value, indent=2)+'\n')


def summarize(names=NAMES, label='final', cycles=True):
    regstate.configure()
    import parity_summary as prior
    prior.P = regstate.RAW
    counts = {}
    for name in names:
        row = json.loads((regstate.RAW / f'gap-{name}-dynamic.json').read_text())
        assert row['instructions'] == sum(row['functions'].values())
        assert not any(row['external'].values())
        assert row['executableSha256'] == parity.digest(parity.checked(name+'-count'))
        counts[name] = row
    table = prior.timings(label)
    lines = ['| Binary | Core instructions | Insns/byte | Session 1 ms [range] | /c | /loop-global | Session 2 ms [range] | /c | /loop-global |',
             '|---|---:|---:|---:|---:|---:|---:|---:|---:|']
    for name in names:
        row = counts[name]
        cells = []
        for session in ('1', '2'):
            t = table[session][name]
            cells += [f'{t["ms"]:.3f} [{t["minimum"]:.3f}–{t["maximum"]:.3f}]',
                      f'{t["ratio"]:.3f}×', f'{t["ms"]/table[session]["loop-global"]["ms"]:.3f}×']
        lines.append(f'| {name} | {row["instructions"]:,} | {row["per_byte"]:.4f} | '+' | '.join(cells)+' |')
    (regstate.RAW / (label+'.md')).write_text('\n'.join(lines)+'\n')
    result = dict(counts=counts, timing=table,
                  earlierTiming={s: prior.timings(s) for s in ['m1', 'table', 'extra']})
    if cycles:
        result['cycles'] = prior.cycles(counts)
        lines = ['| Binary | Session 1 M cycles / IPC | Session 2 M cycles / IPC |', '|---|---:|---:|']
        for name in names:
            cells = [f'{result["cycles"][s][name]["cycles"]/1e6:.3f} / {result["cycles"][s][name]["ipc"]:.3f}' for s in ('1', '2')]
            lines.append(f'| {name} | '+' | '.join(cells)+' |')
        (regstate.RAW / 'cycles.md').write_text('\n'.join(lines)+'\n')
    for name in names:
        parity.attribution(name)
    result['attribution'] = {n: json.loads((regstate.RAW / (n+'-attribution.json')).read_text()) for n in names}
    result['privateRoles'] = {n: prior.private_roles(n) for n in names if n != 'arm-c'}
    write('results', result)
    print((regstate.RAW / (label+'.md')).read_text())
    if cycles: print((regstate.RAW / 'cycles.md').read_text())
    print('All counts, executable bindings, timing rotations and cycle rows reconcile.')


if __name__ == '__main__':
    summarize()
