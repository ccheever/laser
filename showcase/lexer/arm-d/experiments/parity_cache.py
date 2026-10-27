#!/usr/bin/env python3
"""Unproved write-through state and descriptor register caches for hot functions.

@ref LLP 0002.003#118-s4-the-route — measure alias-aware state reuse before a proof.
Stores remain visible; calls reload live cached values from their backing slots.
"""
import collections
import json
import re

import image
import instrument
import optimize
import parity
import parity_recipes as recipes

VIRTUAL = 100000
COLORS = [5, 7, 8, 2, 16, 17, 3, 4, 0, 1] + list(range(9, 16)) + list(range(19, 29))


def state_addresses(code, fs, frames):
    root = {h['name'].split('.')[-1]: h['offset'] for h in frames['lex_spans']['homes']
            if h['name'].startswith('s@')}
    root['bad_col'] = next(h['offset'] for h in frames['lex_spans']['homes']
                           if h['name'].startswith('bad_col@'))
    scanner = {h['offset']: root[h['name'].split('.')[-1]]
               for h in frames['scan_line']['homes'] if h['indirect'] and '.' in h['name']}
    scanner.update({h['offset']: root['bad_col'] for h in frames['scan_line']['homes']
                    if h['name'].startswith('bad_col@')})
    n = 0
    for start, end in image.blocks(code, fs):
        if not any(f['name'] == 'scan_line' and f['start'] <= start < f['end'] for f in fs):
            continue
        pointers = {}
        for pc in range(start, end, 4):
            text = code[pc]
            pm = image.private_memory(text)
            indirect = re.fullmatch(r'(ldr[b h]?|str[b h]?) ([wx]\d+), \[x(\d+)\]', text)
            address = pointers.get(int(indirect[3])) if indirect else None
            if address is not None:
                # These are the eight-byte, canonically zero-extended homes
                # already selected by all-postopt's widehomes experiment.
                # A scaled W offset cannot reach the high root frame.
                reg = indirect[2].replace('w', 'x')
                code[pc] = f'{indirect[1]} {reg}, [x6, #{address}]'
                n += 1
            for reg in optimize.effects(text)[1] - {32}:
                pointers.pop(reg, None)
            if pm and pm[0] and pm[2] in scanner:
                pointers[pm[1]] = scanner[pm[2]]
            move = re.fullmatch(r'mov x(\d+), x(\d+)', text)
            if move and int(move[2]) in pointers:
                pointers[int(move[1])] = pointers[int(move[2])]
    return n, set(root.values())


def cache_function(code, f, slots):
    """Color cached memory values against the existing physical live ranges.

    Unlike ordinary promotion this retains each original store. The local
    function's incoming cache values are loaded at entry, and calls invalidate
    and reload the live cache. Thus caller writes and callee state changes are
    observed, rather than silently allocating parameter slots across calls.
    """
    pcs = list(range(f['start'], f['end'], 4))
    uses_defs, successors = {}, {}
    weights = collections.Counter()
    for pc in pcs:
        text = code[pc]
        uses, defs = optimize.effects(text)
        pm = image.private_memory(text)
        if pm and pm[2] in slots:
            (uses if pm[0] else defs).add(VIRTUAL+pm[2])
            weights[VIRTUAL+pm[2]] += 1
        uses_defs[pc] = uses, defs
        successors[pc] = [q for q in optimize.successors(pc, text, code) if q in pcs]
    live = {pc: set() for pc in pcs}
    exit_live = ({0, 1, 2, 6, 30} | set(range(19, 29))) if f['name'] == 'lex_spans' else {6, 30}
    changed = True
    while changed:
        changed = False
        for pc in reversed(pcs):
            out = set().union(*(live[q] for q in successors[pc])) if successors[pc] else exit_live
            uses, defs = uses_defs[pc]
            before = uses | (out-defs)
            if before != live[pc]:
                live[pc] = before
                changed = True
    graph = collections.defaultdict(set)
    def interfere(a, others):
        for b in others-{a}:
            graph[a].add(b)
            graph[b].add(a)
    # Entry definitions include the cached input values, which ordinary
    # private-slot promotion deliberately excludes.
    for v in live[pcs[0]]:
        if v >= VIRTUAL:
            interfere(v, live[pcs[0]])
    for pc in pcs:
        uses, defs = uses_defs[pc]
        out = set().union(*(live[q] for q in successors[pc])) if successors[pc] else exit_live
        for d in defs:
            if image.mnemonic(code[pc]) == 'bl':
                interfere(d, {v for v in out if v < VIRTUAL})
            else:
                interfere(d, out)
        # A retained store also writes the assigned cache register after
        # reading its source; this must not destroy another live value.
        pm = image.private_memory(code[pc])
        if pm and not pm[0] and pm[2] in slots:
            interfere(VIRTUAL+pm[2], out)
    allocation = {}
    pending = set(weights)
    while pending:
        v = max(pending, key=lambda v: (weights[v], len(graph[v])))
        forbidden = {q for q in graph[v] if q < VIRTUAL} | {
            allocation[q] for q in graph[v] if q in allocation}
        allowed = [r for r in COLORS if r not in forbidden]
        if allowed:
            allocation[v] = allowed[0]
        pending.remove(v)
    rewritten = {pc: [code[pc]] if code[pc] else [] for pc in pcs}
    for pc in pcs:
        pm = image.private_memory(code[pc])
        if pm and VIRTUAL+pm[2] in allocation:
            load, reg, off, size = pm
            cached = allocation[VIRTUAL+off]
            if size in (4, 8):
                width = 'w' if size == 4 else 'x'
                move = [] if reg == cached else [f'mov {width}{reg if load else cached}, {width}{cached if load else reg}']
            else:
                assert not load, (pc, pm)
                move = [f'ubfx x{cached}, x{reg}, #0, #{8*size}']
            rewritten[pc] = move if load else rewritten[pc]+move
        if image.mnemonic(code[pc]) == 'bl':
            out = set().union(*(live[q] for q in successors[pc]))
            for v in sorted(out & allocation.keys()):
                rewritten[pc].append(f'ldr x{allocation[v]}, [x6, #{v-VIRTUAL}]')
    initial = [f'ldr x{allocation[v]}, [x6, #{v-VIRTUAL}]'
               for v in sorted(live[pcs[0]] & allocation.keys())]
    rewritten[pcs[0]] = initial+rewritten[pcs[0]]
    return rewritten, {str(v-VIRTUAL): r for v, r in allocation.items()}


def build(source='addresses', name='state', resolve=True, frames=None,
          functions=('scan_line', 'lex_spans')):
    with parity.raw_at(parity.RAW):
        m, original, fs = instrument.load_generated('gap-'+source)
    code = dict(original)
    if frames is None:
        frames = {f['name']: f for f in json.loads((parity.OLD / 'shape-all-base.json').read_text())['frames']}
    if resolve:
        count, state = state_addresses(code, fs, frames)
    else:
        count = 0
        state = {h['offset'] for h in frames['lex_spans']['homes'] if h['name'].startswith('s@')}
        state |= {h['offset'] for h in frames['lex_spans']['homes'] if h['name'].startswith('bad_col@')}
    print('resolved scanner state accesses', count)
    recipes.cleanup(code, fs, True)
    changes = {pc: [text] if text else [] for pc, text in code.items()}
    allocations = {}
    for f in fs:
        if f['name'] not in functions:
            continue
        data = frames[f['name']]
        # @ref LLP 0002.003.001#7-the-unproved-parity-screen — V2 retains void emit/frame callees.
        descriptors = set(range(data['frame']+8*len(data['homes']),
                               min(data['results'] or data['temporaries']), 8))
        slots = descriptors | state
        # Pointer homes can still be used as actual arguments; these are
        # immutable addresses within the scanner invocation.
        slots |= {h['offset'] for h in data['homes'] if h['indirect']}
        rewritten, allocation = cache_function(code, f, slots)
        changes.update(rewritten)
        allocations[f['name']] = allocation
    with parity.raw_at(parity.RAW):
        image.emit(m, original, fs, name+'-cache-source', changes)
        m2, code2, fs2 = instrument.load_generated(name+'-cache-source')
    old2 = dict(code2)
    recipes.cleanup(code2, fs2, True)
    recipes.emit(name, code2, old2, m2, fs2)
    (parity.RAW / (name+'-allocation.json')).write_text(json.dumps(allocations, indent=2)+'\n')
    print(allocations)


if __name__ == '__main__':
    build()
