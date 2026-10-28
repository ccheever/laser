#!/usr/bin/env python3
"""Propose proof-only definedness and constant facts for the fixed source CFG.

@ref LLP 0002.003#118-s4-the-route — undefined live homes need successful-read obligations, including at repeated function entries.
This produces certificates, never another allocation or executable variant.
All facts are untrusted until checked against the actual typed instructions.
"""
import collections
import json
from pathlib import Path
import re

RAW = Path(__file__).resolve().parent / 'raw/promote'


def export():
    data = json.loads((RAW / 'certificate.json').read_text())
    nodes = {node['pc']: node for node in data['nodes']}
    allocated = {100000+int(offset) for offset in data['allocation']}
    states = {pc: None for pc in nodes}
    work = collections.deque()

    def merge(pc, incoming):
        assert pc in nodes
        previous = states[pc]
        if previous is None:
            combined = incoming
        else:
            definitions, constants = incoming
            combined = previous[0] & definitions, {r: v for r, v in previous[1].items()
                if constants.get(r) == v}
        if combined != previous:
            states[pc] = combined
            work.append(pc)

    for function in data['functions']:
        merge(function['start'], (set(), {}))
    iterations = 0
    while work:
        pc = work.popleft()
        iterations += 1
        node = nodes[pc]
        defined, constants = states[pc]
        out_defined = defined | (set(node['definitions']) & allocated)
        out_constants = {r: v for r, v in constants.items() if r not in node['definitions']}
        move = re.fullmatch(r'mov ([xw])(\d+), (?:[xw](\d+)|#(-?0x[0-9a-f]+|-?\d+))', node['text'])
        if move:
            width, destination, source, immediate = move.groups()
            value = int(immediate, 0) if immediate is not None else constants.get(int(source))
            if value is not None:
                out_constants[int(destination)] = value & ((1 << (64 if width == 'x' else 32))-1)
        successors = node['successors']
        branch = re.fullmatch(r'(cbz|cbnz) ([xw])(\d+), (0x[0-9a-f]+)', node['text'])
        if branch and int(branch[3]) in constants:
            value = constants[int(branch[3])] & ((1 << (64 if branch[2] == 'x' else 32))-1)
            taken = (value == 0) == (branch[1] == 'cbz')
            successors = [int(branch[4], 0) if taken else pc+4]
        for successor in successors:
            merge(successor, (out_defined, out_constants))

    rows, failures = [], []
    for pc, node in nodes.items():
        state = states[pc]
        if state is None:
            rows.append(dict(index=pc//4, reachable=False, defined=0, constants=[]))
            continue
        defined, constants = state
        missing = (set(node['uses']) & allocated)-defined
        if missing:
            failures.append(dict(pc=pc, text=node['text'], missing=sorted(missing)))
        mask = sum(1 << ((location-100000)//8) for location in defined)
        rows.append(dict(index=pc//4, reachable=True, defined=mask,
            constants=sorted([r, v] for r, v in constants.items())))
    result = dict(rows=rows, entries=[f['start']//4 for f in data['functions']],
        iterations=iterations, failures=failures)
    (RAW / 'definedness.json').write_text(json.dumps(result, indent=2)+'\n')
    summary = dict(rows=len(rows), reachable=sum(row['reachable'] for row in rows),
        unreachable=sum(not row['reachable'] for row in rows), worklistIterations=iterations,
        maximumDefined=max(row['defined'].bit_length() for row in rows), missingReads=len(failures))
    (RAW / 'definedness-summary.json').write_text(json.dumps(summary, indent=2)+'\n')
    print(json.dumps(summary))
    if failures:
        print(json.dumps(failures[:12], indent=2))
        raise SystemExit(1)


if __name__ == '__main__':
    export()
