#!/usr/bin/env python3
"""Unproved whole-function register webs, copy coalescing and scalar scheduling.

@ref LLP 0002.003#118-s4-the-route — bound allocation gains before a verified allocator.
The existing memory call protocol, root ABI, x6 frame and x30 link are retained.
"""
import collections
import json
import re

import image
import instrument
import optimize
import parity
import parity_recipes as recipes

FIXED = {6, 18, 29, 30, 32}
COLORS = [0, 1, 2, 3, 4, 5, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17] + list(range(19, 29))


class Union:
    def __init__(self):
        self.parent = {}

    def find(self, value):
        parent = self.parent.get(value, value)
        if parent != value:
            parent = self.find(parent)
            self.parent[value] = parent
        return parent

    def join(self, a, b):
        a, b = self.find(a), self.find(b)
        if a != b:
            self.parent[max(a, b)] = min(a, b)


def webs(code, f):
    pcs = set(range(f['start'], f['end'], 4))
    leaders = {f['start']}
    for pc, text in code.items():
        op = image.mnemonic(text)
        target = image.target(pc, text)
        if op != 'adr' and target in pcs:
            leaders.add(target)
        if (op in ('bl', 'b', 'ret', 'cbz', 'cbnz', 'tbz', 'tbnz') or op.startswith('b.')) and pc+4 in pcs:
            leaders.add(pc+4)
    leaders = sorted(leaders)
    blocks = [(s, leaders[i+1] if i+1 < len(leaders) else f['end']) for i, s in enumerate(leaders)]
    owner = {p: s for s, e in blocks for p in range(s, e, 4)}
    pred = {s: [] for s, _ in blocks}
    for s, e in blocks:
        for q in optimize.successors(e-4, code[e-4], code):
            if q in owner:
                pred[owner[q]].append(s)
    effects = {pc: optimize.effects(code[pc]) for pc in pcs}
    if f['name'] == 'lex_spans':
        for pc in pcs:
            if image.mnemonic(code[pc]) == 'ret':
                effects[pc] = effects[pc][0] | {0, 1, 2} | set(range(19, 29)), effects[pc][1]
    initial = {r: {(-1, r)} for r in range(31) if r not in FIXED}
    outputs = {s: None for s, _ in blocks}
    def inputs(s):
        incoming = [outputs[p] for p in pred[s] if outputs[p] is not None]
        if s == f['start']:
            incoming.append(initial)
        return {r: set().union(*(p.get(r, set()) for p in incoming)) for r in initial}
    changed = True
    while changed:
        changed = False
        for s, e in blocks:
            state = inputs(s)
            for pc in range(s, e, 4):
                for r in effects[pc][1]-FIXED:
                    state[r] = {(pc, r)}
            if outputs[s] != state:
                outputs[s] = state
                changed = True
    union = Union()
    uses, definitions = {}, {}
    for s, e in blocks:
        state = inputs(s)
        for pc in range(s, e, 4):
            uses[pc] = {}
            definitions[pc] = {}
            for r in effects[pc][0]-FIXED:
                reaching = sorted(state[r])
                assert reaching, (f['name'], pc, r)
                for v in reaching[1:]:
                    union.join(reaching[0], v)
                uses[pc][r] = reaching[0]
            for r in effects[pc][1]-FIXED:
                definitions[pc][r] = (pc, r)
                state[r] = {(pc, r)}
            if image.mnemonic(code[pc]) == 'movk':
                r = next(iter(definitions[pc]))
                union.join(uses[pc][r], definitions[pc][r])
    uses = {pc: {r: union.find(v) for r, v in rs.items()} for pc, rs in uses.items()}
    definitions = {pc: {r: union.find(v) for r, v in rs.items()} for pc, rs in definitions.items()}
    precolored = {}
    for rs in uses.values():
        for r, v in rs.items():
            if v[0] == -1:
                assert v not in precolored or precolored[v] == r
                precolored[v] = r
    if f['name'] == 'lex_spans':
        for pc in pcs:
            if image.mnemonic(code[pc]) == 'ret':
                for r, v in uses[pc].items():
                    assert v not in precolored or precolored[v] == r
                    precolored[v] = r
    succ = {p: [q for q in optimize.successors(p, code[p], code) if q in pcs] for p in pcs}
    live = {p: set() for p in pcs}
    changed = True
    while changed:
        changed = False
        for pc in sorted(pcs, reverse=True):
            out = set().union(*(live[q] for q in succ[pc]))
            new = set(uses[pc].values()) | (out-set(definitions[pc].values()))
            if live[pc] != new:
                live[pc] = new
                changed = True
    graph = collections.defaultdict(set)
    for pc in pcs:
        out = set().union(*(live[q] for q in succ[pc]))
        move = re.fullmatch(r'mov x(\d+), x(\d+)', code[pc])
        # The copy's operands contain the same full-width value. Their
        # overlapping lifetimes alone do not require different registers.
        if move and int(move[2]) in uses[pc]:
            out.discard(uses[pc][int(move[2])])
        for d in definitions[pc].values():
            graph[d].update(out-{d})
            for v in out-{d}:
                graph[v].add(d)
        for v in uses[pc].values():
            graph[v]
    # Incoming ABI values coexist before the first actual definition.
    for v in live[f['start']]:
        graph[v].update(live[f['start']]-{v})
    return uses, definitions, precolored, graph


def color(graph, precolored, moves, weights, coalesce):
    union = Union()
    graph = {v: set(ns) for v, ns in graph.items()}
    original_graph = {v: set(ns) for v, ns in graph.items()}
    fixed = dict(precolored)
    if coalesce:
        for a, b, weight in sorted(moves, key=lambda x: -x[2]):
            a, b = union.find(a), union.find(b)
            if a == b or b in graph[a]:
                continue
            if a in fixed and b in fixed and fixed[a] != fixed[b]:
                continue
            neighbors = (graph[a] | graph[b])-{a, b}
            if sum(n in fixed or len(graph[n]) >= len(COLORS) for n in neighbors) >= len(COLORS):
                continue
            c = fixed.get(a, fixed.get(b))
            if c is not None and any(fixed.get(n) == c for n in neighbors):
                continue
            union.join(a, b)
            merged, removed = union.find(a), max(a, b)
            for n in neighbors:
                graph[n].discard(a)
                graph[n].discard(b)
                graph[n].add(merged)
            graph[merged] = neighbors
            del graph[removed]
            fixed.pop(a, None)
            fixed.pop(b, None)
            if c is not None:
                fixed[merged] = c
    preferred = collections.defaultdict(collections.Counter)
    for a, b, weight in moves:
        a, b = union.find(a), union.find(b)
        preferred[a][b] += weight
        preferred[b][a] += weight
    remaining = set(graph)-fixed.keys()
    stack = []
    while remaining:
        low = [v for v in remaining if len(graph[v] & (remaining | fixed.keys())) < len(COLORS)]
        v = min(low or remaining, key=lambda v: (weights.get(v, 0)/(1+len(graph[v])), v))
        stack.append(v)
        remaining.remove(v)
    allocation = dict(fixed)
    for v in reversed(stack):
        forbidden = {allocation[n] for n in graph[v] if n in allocation}
        available = set(COLORS)-forbidden
        if not available:
            if coalesce:
                return color(original_graph, precolored, moves, weights, False)
            # The original coloring is a constructive no-spill fallback.
            allocation = {n: n[1] for n in graph}
            break
        preference = collections.Counter()
        for n, w in preferred[v].items():
            if n in allocation:
                preference[allocation[n]] += w
        allocation[v] = max(available, key=lambda r: (preference[r], r == v[1], -COLORS.index(r)))
    result = {v: allocation[union.find(v)] for v in original_graph}
    assert all(result[v] != result[n] for v, ns in original_graph.items() for n in ns)
    assert all(result[v] == r for v, r in precolored.items())
    return result


def allocate(code, f, dynamic):
    # image.blocks must see just this function's instructions, since branch
    # targets in the other functions are outside its interval.
    local = {p: code[p] for p in range(f['start'], f['end'], 4)}
    uses, defs, fixed, graph = webs(local, f)
    weights = collections.Counter()
    moves = []
    for pc, text in local.items():
        weight = dynamic.get(pc, 1)
        for v in set(uses[pc].values()) | set(defs[pc].values()):
            weights[v] += weight
        move = re.fullmatch(r'mov x(\d+), x(\d+)', text)
        if move and int(move[1]) in defs[pc] and int(move[2]) in uses[pc]:
            moves.append((defs[pc][int(move[1])], uses[pc][int(move[2])], weight))
    allocation = color(graph, fixed, moves, weights, True)
    rewritten = {}
    for pc, text in local.items():
        first = re.match(r'\S+ [wx](\d+)', text)
        first_end = first.end() if first and int(first[1]) in defs[pc] else -1
        def replace(match):
            r = int(match[2])
            if r in FIXED:
                return match[0]
            value = defs[pc][r] if match.end() == first_end else uses[pc][r]
            return match[1]+str(allocation[value])
        rewritten[pc] = re.sub(r'\b([wx])(\d+)\b', replace, text)
        move = re.fullmatch(r'mov x(\d+), x(\d+)', rewritten[pc])
        if move and move[1] == move[2]:
            rewritten[pc] = ''
    removed = sum(bool(local[p]) and not rewritten[p] for p in local)
    return rewritten, dict(webs=len(graph), move_sites=len(moves), removed_copies=removed,
                           removed_dynamic=sum(dynamic.get(p, 0) for p in local if local[p] and not rewritten[p]))


def build(source='immediates', name='global'):
    with parity.raw_at(parity.RAW):
        m, original, fs = instrument.load_generated('gap-'+source)
    blocks = json.loads((parity.RAW / f'gap-{source}-blocks.json').read_text())
    counts = dict(map(lambda line: map(int, line.split()),
                      (parity.RAW / f'gap-{source}-counts.txt').read_text().splitlines()))
    dynamic = {}
    pc = 0
    for b in blocks:
        for _ in b['instructions']:
            dynamic[pc] = counts[b['id']]
            pc += 4
    assert len(dynamic) == len(original)
    code = dict(original)
    stats = {}
    for f in fs:
        rewritten, stats[f['name']] = allocate(code, f, dynamic)
        code.update(rewritten)
    recipes.cleanup(code, fs, True)
    recipes.emit(name, code, original, m, fs)
    (parity.RAW / (name+'-allocation.json')).write_text(json.dumps(stats, indent=2)+'\n')
    print(stats)


if __name__ == '__main__':
    build()
