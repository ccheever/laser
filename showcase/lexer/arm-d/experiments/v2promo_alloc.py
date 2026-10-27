#!/usr/bin/env python3
"""Unproved function-local scalar-home allocation after machine inlining.

@ref LLP 0002.003#118-s4-the-route — price shared placement and call preservation.
Unlike promote.py, this can reuse formerly register-assigned caller-save homes
and inlined formal/result homes. Incoming values get explicit initial loads;
address-taken cells and all remaining callees' footprints stay in memory.
"""
import collections
import re

import image
import optimize
import promote

VIRTUAL = 100000


def taken_slots(code):
    taken = set()
    for pc, text in code.items():
        m = re.fullmatch(r'mov x(\d+), #(0x[0-9a-f]+|\d+)', text)
        if m and code.get(pc+4) == f'add x{m[1]}, x6, x{m[1]}':
            taken.add(int(m[2], 0))
        m = re.fullmatch(r'add x\d+, x6, #(0x[0-9a-f]+|\d+)', text)
        if m:
            taken.add(int(m[1], 0))
    return taken


def allocate(code, fs, frames):
    scalar = {h['offset'] for f in frames.values() for h in f['homes'] if not h['indirect']}
    scalar |= {p for f in frames.values() for p in f['temporaries']}
    # Inlined results are local values, but a function's own results must still
    # be materialized for its remaining external callers.
    scalar |= {p for f in frames.values() for p in f['results']}
    scalar -= taken_slots(code)
    by_start = {f['start']: f for f in fs}
    touched, calls = {}, {}
    for f in fs:
        name = f['name']
        touched[name] = {pm[2] for p in range(f['start'], f['end'], 4)
                         for pm in [image.private_memory(code[p])] if pm}
        calls[name] = {by_start[image.target(p, code[p])]['name']
                       for p in range(f['start'], f['end'], 4) if image.mnemonic(code[p]) == 'bl'}
    changed = True
    while changed:
        changed = False
        for name in touched:
            new = touched[name] | set().union(*(touched[n] for n in calls[name]))
            if new != touched[name]:
                touched[name] = new
                changed = True
    changes = {p: [t] if t else [] for p, t in code.items()}
    stats = {}
    for f in fs:
        pcs = list(range(f['start'], f['end'], 4))
        slots = scalar-set(frames[f['name']]['results'])
        slots -= set().union(*(touched[n] for n in calls[f['name']]))
        eff, succ, weight = {}, {}, collections.Counter()
        for pc in pcs:
            uses, defs = optimize.effects(code[pc])
            pm = image.private_memory(code[pc])
            if pm and pm[2] in slots and pm[3] == 8:
                v = VIRTUAL+pm[2]
                (uses if pm[0] else defs).add(v)
                weight[v] += 1
            eff[pc] = uses, defs
            succ[pc] = [q for q in optimize.successors(pc, code[pc], code) if q in eff or q in pcs]
        live = {p: set() for p in pcs}
        exit_live = {0, 1, 2, 6, 30} | set(range(19, 29)) if f['name'] == 'lex_spans' else {6, 30}
        changed = True
        while changed:
            changed = False
            for pc in reversed(pcs):
                out = set().union(*(live[q] for q in succ[pc])) if succ[pc] else exit_live
                uses, defs = eff[pc]
                before = uses | (out-defs)
                if before != live[pc]:
                    live[pc] = before
                    changed = True
        graph = collections.defaultdict(set)
        def interfere(d, others):
            for v in others-{d}:
                graph[d].add(v)
                graph[v].add(d)
        incoming = {v for v in live[pcs[0]] if v >= VIRTUAL}
        # Entries only read their original incoming scalar homes. A new read of
        # an uninitialized cloned local is a construction error, not a speedup.
        own_homes = {h['offset'] for h in frames[f['name']]['homes'] if not h['indirect']}
        assert {v-VIRTUAL for v in incoming} <= own_homes, (f['name'], incoming)
        for v in incoming:
            interfere(v, live[pcs[0]])
        for pc in pcs:
            out = set().union(*(live[q] for q in succ[pc])) if succ[pc] else exit_live
            for d in eff[pc][1]:
                interfere(d, {v for v in out if v < VIRTUAL} if image.mnemonic(code[pc]) == 'bl' else out)
        assignments = {}
        pending = set(weight)
        while pending:
            v = max(pending, key=lambda v: (len({assignments[n] for n in graph[v] if n in assignments}
                                               | {n for n in graph[v] if n < VIRTUAL}), weight[v], -v))
            forbidden = {n for n in graph[v] if n < VIRTUAL} | {assignments[n] for n in graph[v] if n in assignments}
            available = [r for r in promote.COLORS if r not in forbidden]
            if available:
                assignments[v] = available[0]
            pending.remove(v)
        replaced = spills = 0
        for pc in pcs:
            pm = image.private_memory(code[pc])
            if pm and VIRTUAL+pm[2] in assignments and pm[3] == 8:
                load, reg, off, _ = pm
                other = assignments[VIRTUAL+off]
                dst, src = (reg, other) if load else (other, reg)
                changes[pc] = [] if dst == src else [f'mov x{dst}, x{src}']
                replaced += 1
            if image.mnemonic(code[pc]) == 'bl':
                out = set().union(*(live[q] for q in succ[pc]))
                crossing = sorted(out & live[pc] & assignments.keys())
                changes[pc] = [f'str x{assignments[v]}, [x6, #{v-VIRTUAL}]' for v in crossing]+[code[pc]]+[
                    f'ldr x{assignments[v]}, [x6, #{v-VIRTUAL}]' for v in crossing]
                spills += 2*len(crossing)
        initial = [f'ldr x{assignments[v]}, [x6, #{v-VIRTUAL}]' for v in sorted(incoming & assignments.keys())]
        changes[pcs[0]] = initial+changes[pcs[0]]
        stats[f['name']] = dict(promotedSlots=len(assignments), replacedAccesses=replaced,
            callSpillWords=spills, entryLoads=len(initial),
            allocation={str(v-VIRTUAL): r for v, r in sorted(assignments.items())})
    return changes, stats

