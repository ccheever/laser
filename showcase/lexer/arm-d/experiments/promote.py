#!/usr/bin/env python3
"""Interference-based promotion of private slots into reusable scalar registers.

Unverified prototype: excludes address-taken slots, parameters and indirect homes;
spills only promoted values live across a call. Existing fixed-register protocol
is retained, because changing a callee's clobbers invalidates its reduced form.
@ref LLP 0002.003#115-for-ccheever — price allocator reuse before extending its proof.
"""
import collections
import json
import re

import image
import optimize

COLORS = [3, 4, 5, 7, 8] + list(range(9, 16)) + list(range(19, 29))


def candidate_slots(code, fs):
    # Any materialized frame address may escape through an inout argument.
    taken = set()
    for pc, text in code.items():
        m = re.fullmatch(r'mov x(\d+), #(0x[0-9a-f]+|\d+)', text)
        if m and code.get(pc+4) == f'add x{m[1]}, x6, x{m[1]}':
            taken.add(int(m[2], 0))
    slots = set()
    for f in fs:
        for h in f['homes']:
            if not h['indirect'] and h['reg'] is None:
                slots.add(h['offset'])
        if 'temporaries' in f:
            slots.update(f['temporaries'])
        else:
            source = next(p for p in (image.ALLOC / 'Frames').glob('F*.lean')
                          if f'function := "{f["name"]}"' in p.read_text()).read_text()
            temps = [int(x) for x in re.search(r'temporaries := \[(.*?)\]', source, re.S)[1].split(',')]
            slots.update(f['frame']+off for off in temps)
    return slots-taken


def allocate(code, fs):
    slots = candidate_slots(code, fs)
    # IDs >= 100000 denote virtual scalar slots, the others physical registers.
    eff, succ = {}, {}
    for pc, text in code.items():
        uses, defs = optimize.effects(text)
        pm = image.private_memory(text)
        if pm and pm[2] in slots and pm[3] == 8:
            (uses if pm[0] else defs).add(100000+pm[2])
        eff[pc] = uses, defs
        succ[pc] = optimize.successors(pc, text, code)
    live = {pc: set() for pc in code}
    owners = {pc: f['name'] for f in fs for pc in range(f['start'], f['end'], 4)}
    def return_live(pc):
        return ({0, 1, 2, 6, 30} | set(range(19, 29))) if owners[pc] == 'lex_spans' else {6, 30}
    changed = True
    while changed:
        changed = False
        for pc in reversed(code):
            out = set().union(*(live.get(s, set()) for s in succ[pc])) if succ[pc] else return_live(pc)
            uses, defs = eff[pc]
            before = uses | (out-defs)
            if before != live[pc]:
                live[pc] = before
                changed = True
    graph = collections.defaultdict(set)
    weight = collections.Counter()
    for pc, (uses, defs) in eff.items():
        out = set().union(*(live.get(s, set()) for s in succ[pc])) if succ[pc] else return_live(pc)
        for v in uses | defs:
            if v >= 100000:
                weight[v] += 1
        for d in defs:
            for other in out-{d}:
                if image.mnemonic(code[pc]) == 'bl' and other >= 100000:
                    continue  # explicit saves/reloads below preserve this live interval
                graph[d].add(other)
                graph[other].add(d)
    assignments = {}
    remaining = set(weight)
    while remaining:
        v = max(remaining, key=lambda x: (len({assignments[n] for n in graph[x] if n in assignments}
                                            | {n for n in graph[x] if n < 100000}), weight[x], -x))
        forbidden = {n for n in graph[v] if n < 100000} | {assignments[n] for n in graph[v] if n in assignments}
        available = [c for c in COLORS if c not in forbidden]
        if available:
            assignments[v] = available[0]
        remaining.remove(v)
    rewritten = dict(code)
    accesses = spills = 0
    for pc, text in code.items():
        pm = image.private_memory(text)
        if pm and 100000+pm[2] in assignments and pm[3] == 8:
            load, reg, off, _ = pm
            allocated = assignments[100000+off]
            dst, src = (reg, allocated) if load else (allocated, reg)
            rewritten[pc] = '' if dst == src else f'mov x{dst}, x{src}'
            accesses += 1
    changes = {pc: ([text] if text else []) for pc, text in rewritten.items()}
    for pc, text in code.items():
        if image.mnemonic(text) != 'bl':
            continue
        out = set().union(*(live.get(s, set()) for s in succ[pc]))
        crossing = sorted(v for v in out & live[pc] if v in assignments)
        before = [f'str x{assignments[v]}, [x6, #{v-100000}]' for v in crossing]
        after = [f'ldr x{assignments[v]}, [x6, #{v-100000}]' for v in crossing]
        changes[pc] = before + [text] + after
        spills += 2*len(crossing)
    return changes, dict(promoted_slots=len(assignments), virtual_slots=len(weight),
        replaced_accesses=accesses, call_spill_words=spills,
        allocation={str(v-100000): r for v, r in sorted(assignments.items())})


def build(mode):
    m, original, fs = image.load_image()
    changes = {}
    image.widehomes(original, fs, changes)
    image.nozero(original, fs, changes)
    code = {pc: (changes[pc][0] if changes[pc] else '') if pc in changes else text
            for pc, text in original.items()}
    if mode == 'promote-cache':
        for _ in range(6):
            optimize.forward(code, fs)
            optimize.dead(code)
            optimize.branch_layout(code)
    promoted, stats = allocate(code, fs)
    (image.RAW / f'{mode}-static.json').write_text(json.dumps(stats, indent=2)+'\n')
    print(image.emit(m, original, fs, mode, promoted))


if __name__ == '__main__':
    import argparse
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=['promote', 'promote-cache'])
    build(parser.parse_args().mode)
