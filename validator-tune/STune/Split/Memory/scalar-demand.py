#!/usr/bin/env python3
"""Propose ordinary-register demand over actual calls and returns.

@ref LLP 0002.003#34-producers — proposal data is rechecked against typed instructions.
"""
import json
from collections import defaultdict
from pathlib import Path


def main():
    directory = Path(__file__).resolve().parent
    package = directory.parents[2]
    (directory / 'raw').mkdir(exist_ok=True)
    cert = json.loads((package / 'raw/tune/certificate.json').read_text())
    mapping = json.loads((package / 'raw/tune/tuned-map.json').read_text())['rows']
    callers = defaultdict(list)
    for row in mapping:
        if row['source'].startswith('bl '):
            callers[int(row['source'].split()[1], 16)//4].append(row['index']+1)
    owners = [next(f['start'] for f in cert['functions'] if f['start'] <= i < f['stop']) for i in range(6027)]
    for mode in ['all', 'function']:
        nexts = []
        for row, text, owner in zip(cert['rows'], mapping, owners):
            if text['source'].startswith('bl '):
                nexts.append([int(text['source'].split()[1], 16)//4])
            elif text['source'] == 'ret':
                nexts.append(sorted(q for group in callers.values() for q in group) if mode == 'all' else callers[owner])
            else:
                nexts.append(row['sourceNext'])
        result = {'next': nexts}
        for side in ['source', 'target']:
            live = [set() for _ in mapping]
            for iteration in range(10000):
                changed = False
                for index in reversed(range(6027)):
                    row = cert['rows'][index]
                    uses = set(row[side+'Uses']) - {30}
                    definitions = set(row[side+'Defs']) - {30}
                    if mapping[index][side].startswith('bl ') or mapping[index][side] == 'ret':
                        uses, definitions = set(), set()
                    out = set().union(*(live[q] for q in nexts[index]))
                    wanted = uses | (out-definitions)
                    if wanted != live[index]:
                        live[index] = wanted
                        changed = True
                if not changed:
                    break
            result[side] = [sorted(x) for x in live]
            print(mode, side, iteration, 'total', sum(map(len,live)))
        (directory / 'raw' / ('scalar-demand-'+mode+'.json')).write_text(json.dumps(result)+'\n')


if __name__ == '__main__':
    main()
