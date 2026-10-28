#!/usr/bin/env python3
"""Propose value-demand certificates for the fixed source and allocation.

@ref LLP 0002.003#118-s4-the-route — dead private spills must not force equality of undefined source locals.
Proof analysis only: no allocator, executable rewrite, layout pass or search.
"""
import collections
import json
from pathlib import Path
import re
import sys

PACKAGE = Path(__file__).resolve().parent
RAW = PACKAGE / 'raw/promote'
sys.path.insert(0, str(PACKAGE))
import screen


def export():
    certificate = json.loads((RAW / 'certificate.json').read_text())
    facts = json.loads((RAW / 'definedness.json').read_text())['rows']
    code = {node['pc']: node['text'] for node in certificate['nodes']}
    source = {node['pc']: node for node in certificate['nodes']}
    functions = certificate['functions']
    owners = {pc: f for f in functions for pc in range(f['start'], f['end'], 4)}
    allocation = {100000+int(offset): reg for offset, reg in certificate['allocation'].items()}
    link_slots = {f['link'] for f in functions}
    # Observe the existing address-taken extractor, without replacing it.
    captured = {}

    def returned(frame, event, _argument):
        if event == 'return' and frame.f_code is screen.common.promote.candidate_slots.__code__:
            captured['taken'] = sorted(frame.f_locals['taken'])

    sys.setprofile(returned)
    try:
        screen.common.promote.candidate_slots(code, functions)
    finally:
        sys.setprofile(None)
    taken = {100000+offset for offset in captured['taken']}
    call_targets = {node['pc']: screen.common.image.target(node['pc'], node['text'])
        for node in certificate['nodes'] if node['call']}
    returns_to = collections.defaultdict(list)
    for pc, target in call_targets.items():
        returns_to[target].append(pc+4)
    nodes = {}
    for pc, text in code.items():
        original = source[pc]
        uses = {v for v in original['uses'] if v < 100000 and v != 30}
        definitions = {v for v in original['definitions'] if v < 100000 and v != 30}
        successors = list(original['successors'])
        private = screen.common.image.private_memory(text)
        mode = 'pure'
        extra = set()
        if original['call']:
            uses, definitions = {6}, set()
            successors = [call_targets[pc]]
            mode = 'call'
        elif screen.common.image.mnemonic(text) == 'ret':
            uses, definitions = {6}, set()
            successors = returns_to[owners[pc]['start']]
            mode = 'return'
        elif private and private[3] == 8:
            load, register, offset, _ = private
            if offset in link_slots:
                uses, definitions = {6}, set()
                mode = 'link'
            elif load:
                uses, definitions = {6,100000+offset}, {register}
                mode = 'private-load'
            else:
                uses, definitions = {6,register}, {100000+offset}
                mode = 'private-store'
        elif screen.common.image.mnemonic(text).startswith(('ldr', 'str')):
            mode = 'load' if screen.common.image.mnemonic(text).startswith('ldr') else 'store'
            # A wide indirect home access may touch any address-taken scalar.
            # Public accesses have a separate outside-frame footprint witness.
            if mode == 'load' and text.startswith('ldr x'):
                extra = taken
        elif not definitions:
            mode = 'control'
        constants = dict(facts[pc//4]['constants'])
        branch = re.fullmatch(r'(cbz|cbnz) ([xw])(\d+), (0x[0-9a-f]+)', text)
        if branch and int(branch[3]) in constants:
            value = constants[int(branch[3])] & ((1 << (64 if branch[2] == 'x' else 32))-1)
            taken_branch = (value == 0) == (branch[1] == 'cbz')
            successors = [int(branch[4], 0) if taken_branch else pc+4]
        nodes[pc] = dict(pc=pc, mode=mode, uses=uses, definitions=definitions,
            successors=successors, extra=extra)

    live = {pc: set() for pc in nodes}
    iterations = 0
    changed = True
    while changed:
        changed = False
        iterations += 1
        for pc in reversed(nodes):
            node = nodes[pc]
            out = set().union(*(live[next] for next in node['successors'])) if node['successors'] else set()
            if node['mode'] == 'return' and owners[pc]['start'] == 0:
                out |= {0,1,2,6,*range(19,29)}
            demand = bool(out & node['definitions'])
            if node['mode'] == 'private-load':
                uses = {6} | (node['uses']-{6} if demand else set())
            elif node['mode'] == 'private-store':
                uses = {6} | (node['uses']-{6} if demand else set())
            elif node['mode'] == 'load':
                uses = node['uses'] | (node['extra'] if demand else set())
            elif node['mode'] == 'pure':
                uses = node['uses'] if demand else set()
            else:
                uses = node['uses']
            before = uses | (out-node['definitions'])
            if before != live[pc]:
                live[pc] = before
                changed = True
            node['out'] = out
            node['neededUses'] = uses

    def place(location, function):
        if location not in allocation:
            return location
        offset = location-100000
        if function['frame'] <= offset < function['frame']+function['bytes']:
            return allocation[location]
        return location

    failures, changes = [], []
    for pc, node in nodes.items():
        function = owners[pc]
        # Non-call/return boundaries have one active source frame.
        if node['mode'] not in ('call','return','link'):
            for destination in node['definitions']:
                for other in node['out']-{destination}:
                    if place(destination,function) == place(other,function):
                        failures.append(dict(pc=pc, destination=destination, other=other))
        original = source[pc]
        changes.append(dict(index=pc//4, mode=node['mode'], live=sorted(live[pc]),
            out=sorted(node['out']), definitions=sorted(node['definitions']),
            uses=sorted(node['neededUses']), successors=[next//4 for next in node['successors']]))
    result = dict(rows=changes, taken=captured['taken'], functions=functions, iterations=iterations, failures=failures)
    (RAW / 'refined.json').write_text(json.dumps(result, indent=2)+'\n')
    entries = []
    for function in functions:
        values = live[function['start']]
        entries.append(dict(name=function['name'], physical=sorted(v for v in values if v<100000),
            activePromoted=sorted(v for v in values if v in allocation and place(v,function)<100000)))
    summary = dict(iterations=iterations, maximumLive=max(map(len,live.values())),
        rootPromoted=[v for v in live[0] if v in allocation], entries=entries,
        interferenceFailures=len(failures))
    (RAW / 'refined-summary.json').write_text(json.dumps(summary, indent=2)+'\n')
    print(json.dumps(summary, indent=2))
    if failures and '--allow-failures' not in sys.argv:
        print(json.dumps(failures[:10], indent=2))
        raise SystemExit(1)


if __name__ == '__main__':
    export()
