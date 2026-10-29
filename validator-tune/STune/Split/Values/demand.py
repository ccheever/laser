#!/usr/bin/env python3
"""Propose hardware liveness; Lean independently checks the resulting rows.

@ref LLP 0002.003#34-producers — Python proposes and the kernel checks.
"""
import json
from pathlib import Path
import struct


def main():
    here = Path(__file__).resolve().parent
    package = here.parents[2]
    certificate = json.loads((package / 'raw/tune/certificate.json').read_text())
    data = (package / 'raw/tune/clean.bin').read_bytes()
    words = struct.unpack('<' + 'I' * (len(data) // 4), data)[:6027]
    calls = {}
    for index, word in enumerate(words):
        if word & 0xfc000000 == 0x94000000:
            immediate = word & 0x3ffffff
            if immediate >= 1 << 25:
                immediate -= 1 << 26
            calls[index] = index + immediate
    returns = [i for i, w in enumerate(words) if w == 0xd65f03c0]
    continuations = [i + 1 for i in calls]
    successors = []
    for index, row in enumerate(certificate['rows']):
        if index in calls:
            nexts = [calls[index]]
        elif index in returns:
            owner = next(f for f in certificate['functions'] if f['start'] <= index < f['stop'])
            nexts = [call + 1 for call, callee in calls.items() if callee == owner['start']]
        else:
            nexts = row['sourceNext']
        successors.append(nexts)
    flags = set()
    result = {}
    for side in ['source', 'target']:
        live = [set() for _ in words]
        changed = True
        iterations = 0
        while changed:
            changed = False
            iterations += 1
            for index in reversed(range(6027)):
                row = certificate['rows'][index]
                uses = set(row[side + 'Uses'])
                defs = set(row[side + 'Defs'])
                if index in calls:
                    uses, defs = set(), {30}
                outgoing = set().union(*(live[n] for n in successors[index]))
                if not successors[index] and index < 1251:
                    outgoing.update([0, 1, 2, 6, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 30])
                incoming = uses | (outgoing - defs)
                if index in flags:
                    incoming.add(32)
                if incoming != live[index]:
                    live[index] = incoming
                    changed = True
        result[side] = [sorted(s) for s in live]
        print(side, 'iterations', iterations, 'total live', sum(map(len, live)))
    result['successors'] = successors
    raw = here / 'raw'
    raw.mkdir(exist_ok=True)
    (raw / 'demand.json').write_text(json.dumps(result, separators=(',', ':')) + '\n')


if __name__ == '__main__':
    main()
