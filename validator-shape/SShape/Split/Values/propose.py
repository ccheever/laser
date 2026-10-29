#!/usr/bin/env python3
"""Propose hardware demands; the Lean checker validates all consumed facts.

@ref LLP 0002.003#34-producers — raw proposals have no proof authority.
"""
import json
import struct
from pathlib import Path


def main():
    package = Path(__file__).resolve().parents[3]
    tune = package.parent / 'validator-tune'
    old = json.loads((tune / 'raw/tune/certificate.json').read_text())
    shape = json.loads((package / 'raw/shape/certificate.json').read_text())
    data = (package / 'raw/shape/tuned.bin').read_bytes()
    words = struct.unpack('<' + 'I' * (len(data) // 4), data)[:4419]
    rows = [None] * 4419
    for item in old['rows']:
        if item['kept']:
            rows[item['point']] = item
    calls = {}
    for i, w in enumerate(words):
        if w & 0xfc000000 == 0x94000000:
            delta = w & 0x3ffffff
            if delta >= 1 << 25:
                delta -= 1 << 26
            calls[i] = i + delta
    functions = [(old['points'][f['start']], old['points'][f['stop']]) for f in old['functions']]
    nexts = []
    usesdefs = []
    for i, (w, row) in enumerate(zip(words, rows)):
        if i in calls:
            successors = [calls[i]]
            uses, defs = [], [30]
        elif w == 0xd65f03c0:
            owner = next(start for start, stop in functions if start <= i < stop)
            successors = [call + 1 for call, callee in calls.items() if callee == owner]
            uses, defs = [30], []
        else:
            successors = shape['rows'][i]['successors']
            uses, defs = row['targetUses'], row['targetDefs']
        nexts.append(successors)
        usesdefs.append((uses, defs))
    live = [set() for _ in words]
    exit_live = {0, 1, 2, 6, *range(19, 29), 30}
    changed = True
    iterations = 0
    while changed:
        changed = False
        iterations += 1
        for i in reversed(range(4419)):
            uses, defs = usesdefs[i]
            outgoing = set().union(*(live[n] for n in nexts[i]))
            if not nexts[i]:
                outgoing |= exit_live
            incoming = set(uses) | (outgoing - set(defs))
            if incoming != live[i]:
                live[i] = incoming
                changed = True
    result = [dict(live=sorted(live[i]), next=nexts[i], uses=usesdefs[i][0], defs=usesdefs[i][1]) for i in range(4419)]
    raw = package / 'raw/values'
    raw.mkdir(exist_ok=True)
    (raw / 'demand.json').write_text(json.dumps(result, separators=(',', ':')) + '\n')
    print('iterations', iterations, 'sites', len(result), 'live entries', sum(map(len, live)))
    for m in shape['macros']:
        print('macro', m['start'], 'entry', sorted(live[m['start']]), 'exit', sorted(live[m['stop']]))
    print('newline exit', sorted(live[91]))


if __name__ == '__main__':
    main()
