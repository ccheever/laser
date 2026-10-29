#!/usr/bin/env python3
"""[inferred] Propose demand at actual interprocedural and whole-region boundaries."""
# @ref LLP 0002.003#34-producers — Lean rechecks every dependency and edge.
import json
from pathlib import Path


def main():
    package = Path(__file__).resolve().parents[3]
    shape = json.loads((package / 'raw/shape/certificate.json').read_text())
    tune = json.loads((package.parent / 'validator-tune/raw/tune/certificate.json').read_text())
    texts = [line.split(' ', 1)[1] for line in (package / 'raw/shape/tuned.dis').read_text().splitlines()]
    physical = {r['point']: r for r in tune['rows'] if r['kept']}
    calls = [i + 1 for i, text in enumerate(texts) if text.startswith('bl ')]
    macros = {m['start']: m for m in shape['macros']}
    interior = {i for m in macros.values() for i in range(m['start'] + 1, m['stop'])} | set(range(77, 91))
    rows = []
    for i, text in enumerate(texts):
        uses = set(physical[i]['targetUses']) - {30}
        defs = set(physical[i]['targetDefs']) - {30}
        edges = shape['rows'][i]['successors']
        if text.startswith('bl '):
            uses, defs = set(), set()
            edges = [int(text.split()[1], 16) // 4]
        elif text == 'ret':
            uses, defs, edges = set(), set(), calls
        if i in macros:
            m = macros[i]
            uses = {m['src']}
            defs = {0, 17, 32} if m['dst'] == 0 else {5, 7, 17, 32}
            edges = [m['stop']]
        elif i == 76:
            uses, defs, edges = {6, 9, 13}, {0, 1, 3, 13, 32}, [76, 91]
        elif i in interior:
            uses, defs, edges = set(), set(), []
        rows.append(dict(index=i, uses=sorted(uses), defs=sorted(defs), next=edges, live=[]))
    live = [set() for _ in rows]
    for iteration in range(10000):
        changed = False
        for r in reversed(rows):
            wanted = set(r['uses']) | (set().union(*(live[j] for j in r['next'])) - set(r['defs']))
            if wanted != live[r['index']]:
                live[r['index']] = wanted
                changed = True
        if not changed:
            break
    else:
        raise RuntimeError('demand did not converge')
    for r, values in zip(rows, live):
        r['live'] = sorted(values)
    raw = package / 'raw/memory'
    raw.mkdir(exist_ok=True)
    (raw / 'demand.json').write_text(json.dumps(dict(rows=rows, calls=calls)) + '\n')
    print('actual boundary demand:', len(rows), 'sites;', iteration, 'iterations;', len(calls), 'call continuations')
    for i in [76, 91] + list(macros) + [m['stop'] for m in macros.values()]:
        print(i, rows[i]['live'])


if __name__ == '__main__':
    main()
