#!/usr/bin/env python3
"""Export proposed checker data from the unchanged allocator's actual locals.

@ref LLP 0002.003#118-s4-the-route — allocator evaluation proposes data, never a proof.
No alternative allocator or dataflow analysis is introduced. Lean must check
the quoted facts against decoded source instructions and actual target bytes.
"""
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import screen


def export():
    _, code, functions = screen.common.load('inline')
    captured = {}

    def returned(frame, event, _argument):
        if event == 'return' and frame.f_code is screen.common.promote.allocate.__code__:
            for key in ('live', 'eff', 'succ', 'assignments', 'owners'):
                captured[key] = frame.f_locals[key]

    sys.setprofile(returned)
    try:
        changes, stats = screen.common.promote.allocate(code, functions)
    finally:
        sys.setprofile(None)
    assert stats == screen.common.metadata('allocation')
    live, effects, successors, assignment = [captured[k] for k in ('live', 'eff', 'succ', 'assignments')]

    def placed(variable):
        return assignment.get(variable, variable)

    nodes, calls, failures = [], [], []
    for pc, text in code.items():
        uses, definitions = effects[pc]
        # Keep the allocator's exact function-specific return boundary.
        if successors[pc]:
            out = set().union(*(live.get(s, set()) for s in successors[pc]))
        else:
            out = ({0, 1, 2, 6, 30} | set(range(19, 29))) if captured['owners'][pc] == 'lex_spans' else {6, 30}
        call = screen.common.image.mnemonic(text) == 'bl'
        if call:
            crossing = sorted(v for v in out & live[pc] if v in assignment)
            calls.append(dict(pc=pc, crossing=crossing,
                saves=[[v, placed(v)] for v in crossing], restores=[[placed(v), v] for v in crossing]))
        conflicts = [(d, q) for d in definitions for q in out if d != q and placed(d) == placed(q)
                     and not (call and q >= 100000)]
        if not (uses <= live[pc] and out-definitions <= live[pc]) or conflicts:
            failures.append(dict(pc=pc, text=text, conflicts=conflicts))
        nodes.append(dict(pc=pc, text=text, live=sorted(live[pc]), uses=sorted(uses),
            definitions=sorted(definitions), successors=successors[pc], out=sorted(out), call=call))
    certificate = dict(sourceSha256=screen.PIN, allocation=stats['allocation'],
        nodes=nodes, calls=calls, functions=functions, failures=failures)
    screen.common.write('certificate.json', certificate)
    summary = dict(nodes=len(nodes), noncallNodes=sum(not n['call'] for n in nodes),
        calls=len(calls), crossingValues=sum(len(c['crossing']) for c in calls),
        maxLive=max(len(n['live']) for n in nodes), liveEntries=sum(len(n['live']) for n in nodes),
        localCheckFailures=len(failures))
    screen.common.write('certificate-summary.json', summary)
    print(json.dumps(summary))
    if failures:
        raise SystemExit(1)


if __name__ == '__main__':
    export()
