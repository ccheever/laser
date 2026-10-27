#!/usr/bin/env python3
"""Unproved scalar replacement, memory webs, spills and exact-body inlining.

@ref LLP 0002.003#118-s4-the-route — retain frozen IR and the private-frame boundary.
These are experimental machine rewrites, never accepted compiler output.
"""
import collections
from contextlib import contextmanager
import json
import re

import image
import instrument
import optimize
import parity
import parity_alloc as pa
import parity_recipes as recipes
import v2promo_alloc

VIRTUAL = 100000
STATE_REGS = list(range(19, 28))
SCRATCH = [8, 16, 17]
FIXED = {6, 18, 29, 30, 32}
FRAMES = {f['name']: f for f in json.loads((parity.OLD / 'shape-all-base.json').read_text())['frames']}
STATE = {h['offset']: r for h, r in zip(
    [h for h in FRAMES['lex_spans']['homes'] if h['name'].startswith(('s@', 'bad_col@'))], STATE_REGS)}


def load(name):
    with parity.raw_at(parity.RAW):
        return instrument.load_generated('gap-'+name)


def write(name, value):
    (parity.RAW / (name+'.json')).write_text(json.dumps(value, indent=2)+'\n')


@contextmanager
def call_effects(code, fs, state_live=False):
    """Keep optimizer liveness consistent with the actual callee words.

    Conservative state inputs prevent deleting stores used inside a callee.
    The original call-all-clobbers model cannot be used after reserving state.
    """
    original = optimize.effects
    by_start = {f['start']: f for f in fs}
    clobbers, calls = {}, {}
    for f in fs:
        clobbers[f['start']] = set()
        calls[f['start']] = set()
        for pc in range(f['start'], f['end'], 4):
            if image.mnemonic(code[pc]) == 'bl':
                calls[f['start']].add(image.target(pc, code[pc]))
            else:
                clobbers[f['start']].update(original(code[pc])[1])
    for _ in fs:
        for start, cs in calls.items():
            for c in cs:
                assert c in by_start
                clobbers[start].update(clobbers[c])
    def effects(text):
        if image.mnemonic(text) == 'bl':
            t = int(text.split()[-1], 16)
            return {6} | (set(STATE_REGS) if state_live else set()), clobbers[t] | {30}
        return original(text)
    optimize.effects = effects
    try:
        yield
    finally:
        optimize.effects = original


def cleanup(code, fs, state_live=True):
    with call_effects(code, fs, state_live):
        for _ in range(12):
            n = optimize.forward(code, fs)+optimize.dead(code)+optimize.branch_layout(code)
            recipes.cleanup(code, fs, True)
            if not n:
                break


def dead_local_stores(code, fs):
    """Discard original caller-save homes with no following local read.

    These private cells are not results and their addresses do not escape.
    Dropping dead saves also removes spurious uses of undefined incoming regs.
    """
    removed = 0
    taken = v2promo_alloc.taken_slots(code)
    for f in fs:
        slots = {h['offset'] for h in FRAMES[f['name']]['homes'] if h['reg'] is not None}-taken
        pcs = list(range(f['start'], f['end'], 4))
        if f['name'] == 'lex_spans' and not any(image.mnemonic(code[p]) == 'bl' for p in pcs):
            slots = {h['offset'] for data in FRAMES.values() for h in data['homes'] if h['reg'] is not None}-taken
        succ = {p: [q for q in optimize.successors(p, code[p], code) if f['start'] <= q < f['end']] for p in pcs}
        live = {p: set() for p in pcs}
        changed = True
        while changed:
            changed = False
            for p in reversed(pcs):
                out = set().union(*(live[q] for q in succ[p]))
                pm = image.private_memory(code[p])
                new = out
                if pm and pm[2] in slots:
                    new = out | {pm[2]} if pm[0] else out-{pm[2]}
                if new != live[p]: live[p] = new; changed = True
        for p in pcs:
            pm = image.private_memory(code[p])
            if pm and not pm[0] and pm[2] in slots and pm[2] not in set().union(*(live[q] for q in succ[p])):
                code[p] = ''; removed += 1
    return removed


def resolve_state(code, fs):
    """Resolve remaining field pointers through CFG joins, including cold paths."""
    fields = {h['name'].split('.')[-1]: h['offset'] for h in FRAMES['lex_spans']['homes']
              if h['name'].startswith('s@')}
    fields['bad_col'] = next(h['offset'] for h in FRAMES['lex_spans']['homes'] if h['name'].startswith('bad_col@'))
    pointer_homes = {h['offset']: fields['bad_col' if h['name'].startswith('bad_col@') else h['name'].split('.')[-1]]
                     for h in FRAMES['scan_line']['homes'] if h['indirect']}
    blocks = image.blocks(code, fs)
    pred = {s: [] for s, _ in blocks}
    for s, e in blocks:
        for q in optimize.successors(e-4, code[e-4], code):
            if q in pred: pred[q].append(s)
    outputs = {s: None for s, _ in blocks}
    changes = {}
    def walk(s, e, facts, rewrite=False):
        facts = dict(facts)
        for p in range(s, e, 4):
            t = code[p]
            if image.mnemonic(t) == 'bl': facts.clear(); continue
            pm = image.private_memory(t)
            indirect = re.fullmatch(r'(ldr[b h]?|str[b h]?) ([wx]\d+), \[x(\d+)\]', t)
            ptr = facts.get(int(indirect[3])) if indirect else None
            if rewrite and ptr and ptr[0] == 'pointer' and ptr[1] in STATE:
                op = 'ldr' if indirect[1].startswith('ldr') else 'str'
                changes[p] = f'{op} {indirect[2].replace("w", "x")}, [x6, #{ptr[1]}]'
            value, dst = None, None
            move = re.fullmatch(r'mov x(\d+), (?:x(\d+)|#(0x[0-9a-f]+|\d+))', t)
            add = re.fullmatch(r'add x(\d+), x6, (?:x(\d+)|#(0x[0-9a-f]+|\d+))', t)
            if move:
                value = facts.get(int(move[2])) if move[2] else ('constant', int(move[3], 0)); dst = int(move[1])
            if add:
                off = facts.get(int(add[2])) if add[2] else ('constant', int(add[3], 0))
                if off and off[0] == 'constant': value = ('pointer', off[1]); dst = int(add[1])
            if pm and pm[0] and pm[2] in pointer_homes:
                value, dst = ('pointer', pointer_homes[pm[2]]), pm[1]
            for r in optimize.effects(t)[1]-{32}: facts.pop(r, None)
            if value: facts[dst] = value
        return facts
    def inputs(s):
        ins = [outputs[p] for p in pred[s] if outputs[p] is not None]
        facts = dict(ins[0]) if ins else {}
        for other in ins[1:]: facts = {r: v for r, v in facts.items() if other.get(r) == v}
        return facts
    for _ in range(len(blocks)+1):
        changed = False
        for s, e in blocks:
            new = walk(s, e, inputs(s))
            if new != outputs[s]: outputs[s] = new; changed = True
        if not changed: break
    for s, e in blocks: walk(s, e, inputs(s), True)
    code.update(changes)
    return len(changes)


def webs(code, f, fixed):
    """Reaching-definition webs for physical registers AND scalar memory cells."""
    pcs = list(range(f['start'], f['end'], 4))
    eff = {p: optimize.effects(code[p]) for p in pcs}
    if f['name'] == 'lex_spans':
        for p in pcs:
            if image.mnemonic(code[p]) == 'ret':
                eff[p][0].update({0, 1, 2})
    variables = set().union(*(u | d for u, d in eff.values()))-fixed
    initial = {r: {(-1, r)} for r in variables}
    leaders = {pcs[0]}
    for p in pcs:
        op, t = image.mnemonic(code[p]), image.target(p, code[p])
        if op not in ('adr', 'bl') and t in eff:
            leaders.add(t)
        if (op in ('bl', 'b', 'ret', 'cbz', 'cbnz', 'tbz', 'tbnz') or op.startswith('b.')) and p+4 in eff:
            leaders.add(p+4)
    leaders = sorted(leaders)
    blocks = [(s, leaders[i+1] if i+1 < len(leaders) else f['end']) for i, s in enumerate(leaders)]
    owner = {p: s for s, e in blocks for p in range(s, e, 4)}
    pred = {s: [] for s in leaders}
    succ = {p: [q for q in optimize.successors(p, code[p], code) if q in eff] for p in pcs}
    for s, e in blocks:
        for q in succ[e-4]: pred[owner[q]].append(s)
    outputs = {s: None for s in leaders}
    def incoming(s):
        ins = [outputs[p] for p in pred[s] if outputs[p] is not None]
        if s == pcs[0]: ins.append(initial)
        return {r: set().union(*(i.get(r, set()) for i in ins)) for r in variables}
    changed = True
    while changed:
        changed = False
        for s, e in blocks:
            state = incoming(s)
            for p in range(s, e, 4):
                for r in eff[p][1]-fixed: state[r] = {(p, r)}
            if state != outputs[s]: outputs[s] = state; changed = True
    union, uses, defs = pa.Union(), {}, {}
    for s, e in blocks:
        state = incoming(s)
        for p in range(s, e, 4):
            uses[p], defs[p] = {}, {}
            for r in eff[p][0]-fixed:
                reaching = sorted(state[r])
                if not reaching:
                    # Unreachable blocks may contain arbitrary old recipes.
                    reaching = [(-1, r)]
                for v in reaching[1:]: union.join(reaching[0], v)
                uses[p][r] = reaching[0]
            for r in eff[p][1]-fixed:
                defs[p][r] = (p, r); state[r] = {(p, r)}
            if image.mnemonic(code[p]) == 'movk':
                r = next(iter(defs[p])); union.join(uses[p][r], defs[p][r])
    uses = {p: {r: union.find(v) for r, v in rs.items()} for p, rs in uses.items()}
    defs = {p: {r: union.find(v) for r, v in rs.items()} for p, rs in defs.items()}
    pre = {v: r for rs in uses.values() for r, v in rs.items() if v[0] == -1 and r < VIRTUAL}
    for p in pcs:
        if image.mnemonic(code[p]) == 'bl':
            for r, v in defs[p].items(): pre[v] = r
        if f['name'] == 'lex_spans' and image.mnemonic(code[p]) == 'ret':
            for r, v in uses[p].items(): pre[v] = r
    live = {p: set() for p in pcs}
    changed = True
    while changed:
        changed = False
        for p in reversed(pcs):
            out = set().union(*(live[q] for q in succ[p]))
            new = set(uses[p].values()) | (out-set(defs[p].values()))
            if new != live[p]: live[p] = new; changed = True
    graph = collections.defaultdict(set)
    def edge(a, bs):
        for b in bs-{a}: graph[a].add(b); graph[b].add(a)
    for p in pcs:
        out = set().union(*(live[q] for q in succ[p]))
        move = re.fullmatch(r'mov x(\d+), x(\d+)', code[p])
        if move and int(move[2]) in uses[p]: out.discard(uses[p][int(move[2])])
        for d in defs[p].values(): graph[d]; edge(d, out)
        for v in uses[p].values(): graph[v]
    for v in live[pcs[0]]: edge(v, live[pcs[0]])
    return uses, defs, pre, graph, live


def color(graph, pre, moves, weights, colors):
    """Optimistic simplify/coalesce, spilling whole webs to private slots."""
    union = pa.Union()
    original = {v: set(ns) for v, ns in graph.items()}
    graph = {v: set(ns) for v, ns in graph.items()}
    fixed = dict(pre)
    for a, b, w in sorted(moves, key=lambda x: -x[2]):
        a, b = union.find(a), union.find(b)
        if a == b or b in graph[a] or (a in fixed and b in fixed and fixed[a] != fixed[b]): continue
        ns = (graph[a] | graph[b])-{a, b}
        if sum(n in fixed or len(graph[n]) >= len(colors) for n in ns) >= len(colors): continue
        c = fixed.get(a, fixed.get(b))
        if c is not None and any(fixed.get(n) == c for n in ns): continue
        union.join(a, b); merged, removed = union.find(a), max(a, b)
        for n in ns: graph[n].discard(a); graph[n].discard(b); graph[n].add(merged)
        graph[merged] = ns; del graph[removed]
        fixed.pop(a, None); fixed.pop(b, None)
        if c is not None: fixed[merged] = c
    preferred, costs = collections.defaultdict(collections.Counter), collections.Counter()
    for v, w in weights.items(): costs[union.find(v)] += w
    for a, b, w in moves:
        a, b = union.find(a), union.find(b); preferred[a][b] += w; preferred[b][a] += w
    pending, stack = set(graph)-fixed.keys(), []
    while pending:
        low = [v for v in pending if len(graph[v] & (pending | fixed.keys())) < len(colors)]
        v = min(low or pending, key=lambda v: (costs[v]/(1+len(graph[v])), v))
        stack.append(v); pending.remove(v)
    assigned = dict(fixed)
    for v in reversed(stack):
        allowed = set(colors)-{assigned[n] for n in graph[v] if n in assigned}
        if not allowed: assigned[v] = None; continue
        prefs = collections.Counter()
        for n, w in preferred[v].items():
            if n in assigned: prefs[assigned[n]] += w
        assigned[v] = max(allowed, key=lambda r: (prefs[r], r == v[1], -colors.index(r)))
    result = {v: assigned[union.find(v)] for v in original}
    assert all(result[v] is None or result[n] is None or result[v] != result[n]
               for v, ns in original.items() for n in ns)
    assert all(result[v] == r for v, r in pre.items())
    return result, union


def allocate(code, f, fixed, reserved, spill_start, dynamic=None, scavenge=False):
    local = {p: code[p] for p in range(f['start'], f['end'], 4)}
    abi = {}
    if f['name'] == 'lex_spans':
        for p, t in local.items():
            pm = image.private_memory(t)
            if pm and 19 <= pm[1] <= 28 and pm[2] == 8*(pm[1]-19):
                abi[p] = t
        for p in abi: local[p] = ''
    uses, defs, pre, graph, live = webs(local, f, fixed)
    incoming = live[f['start']]
    # An incoming host register may merge with a loop-carried temporary web.
    # Preserve its incoming value explicitly instead of pinning that whole web
    # to a register which now holds a state field.
    incoming_regs = {v: r for v, r in pre.items() if v[0] == -1 and r in reserved}
    for v in incoming_regs: del pre[v]
    weights, moves = collections.Counter(), []
    loops = [(image.target(p, t), p) for p, t in local.items()
             if image.mnemonic(t) != 'adr' and image.target(p, t) in local and image.target(p, t) <= p]
    for p, t in local.items():
        w = dynamic.get(p, 0) if dynamic is not None else 10**min(5, sum(s <= p <= e for s, e in loops))
        for v in set(uses[p].values()) | set(defs[p].values()): weights[v] += w
        m = re.fullmatch(r'mov x(\d+), x(\d+)', t)
        if m and int(m[1]) in defs[p] and int(m[2]) in uses[p]:
            moves.append((defs[p][int(m[1])], uses[p][int(m[2])], w))
    colors = [r for r in pa.COLORS if r not in reserved and (scavenge or r not in SCRATCH)]
    assigned, union = color(graph, pre, moves, weights, colors)
    spilled = sorted({union.find(v) for v, r in assigned.items() if r is None})
    spill = {v: spill_start+8*i for i, v in enumerate(spilled)}
    save_base = spill_start+8*len(spill)
    spill_end = save_base+(24 if scavenge else 0)
    assert spill_end <= 25904, 'private region exhausted'
    changes = {}
    borrowed_words = 0
    for p, t in local.items():
        explicit = optimize.registers(t)
        vals = {v for r, v in uses[p].items() if r in explicit} | {v for r, v in defs[p].items() if r in explicit}
        needs = sorted({union.find(v) for v in vals if assigned[v] is None})
        assert len(needs) <= len(SCRATCH), (p, t, needs)
        borrowed = []
        if scavenge:
            occupied = {assigned[v] for v in live[p] | vals if assigned[v] is not None}
            operands = {assigned[v] for v in vals if assigned[v] is not None}
            scratch = {}
            for v in needs:
                free = [r for r in colors if r not in occupied and r not in scratch.values()]
                r = free[0] if free else next(r for r in colors if r not in operands and r not in scratch.values())
                scratch[v] = r
                if not free: borrowed.append(r)
        else:
            scratch = dict(zip(needs, SCRATCH))
        def reg(v): return assigned[v] if assigned[v] is not None else scratch[union.find(v)]
        first = re.match(r'\S+ [wx](\d+)', t)
        first_end = first.end() if first and int(first[1]) in defs[p] else -1
        def replace(m):
            r = int(m[2])
            if r in fixed: return m[0]
            v = defs[p][r] if m.end() == first_end else uses[p][r]
            return m[1]+str(reg(v))
        rewritten = re.sub(r'\b([wx])(\d+)\b', replace, t)
        m = re.fullmatch(r'mov ([wx]\d+), \1', rewritten)
        body = [] if m else [rewritten] if rewritten else []
        before = sorted({union.find(v) for r, v in uses[p].items() if r in explicit and assigned[v] is None})
        after = sorted({union.find(v) for r, v in defs[p].items() if r in explicit and assigned[v] is None})
        changes[p] = [f'str x{r}, [x6, #{save_base+8*i}]' for i, r in enumerate(borrowed)]+[
            f'ldr x{scratch[v]}, [x6, #{spill[v]}]' for v in before]+body+[
            f'str x{scratch[v]}, [x6, #{spill[v]}]' for v in after]+[
            f'ldr x{r}, [x6, #{save_base+8*i}]' for i, r in enumerate(borrowed)]
        borrowed_words += 2*len(borrowed)
    initial = []
    for v in sorted(incoming):
        if v[1] < VIRTUAL: continue
        r = assigned[v]
        if r is None:
            initial += [f'ldr x8, [x6, #{v[1]-VIRTUAL}]', f'str x8, [x6, #{spill[union.find(v)]}]']
        else: initial += [f'ldr x{r}, [x6, #{v[1]-VIRTUAL}]']
    changes[f['start']] = initial+changes[f['start']]
    incoming_words = []
    for v, original_reg in incoming_regs.items():
        r = assigned[v]
        if r is None:
            incoming_words.append(f'str x{original_reg}, [x6, #{spill[union.find(v)]}]')
        elif r != original_reg:
            incoming_words.append(f'mov x{r}, x{original_reg}')
    init_pc = max((p+4 for p, t in abi.items() if t.startswith('str')), default=f['start'])
    changes[init_pc] = incoming_words+changes[init_pc]
    for p, t in abi.items(): changes[p] = [t]
    return changes, dict(webs=len(graph), spilledWebs=len(spill), spillEnd=spill_end,
                         incomingHomeLoads=len(initial), spillSlots=spill, borrowedWords=borrowed_words)


def state(source, name):
    m, original, fs = load(source)
    code = dict(original)
    aliases = resolve_state(code, fs)
    for _ in range(12):
        n = dead_local_stores(code, fs)+optimize.dead(code)
        if not n: break
    # Reserve one program-wide callee-saved register per field. Original physical
    # webs are recolored first, so no original x19..x27 temporary can alias it.
    changes, stats, next_spill = {}, {}, 19920
    for f in fs:
        rewritten, st = allocate(code, f, FIXED, set(STATE_REGS), next_spill)
        next_spill = st['spillEnd']
        stats[f['name']] = st
        for p in rewritten:
            pm = image.private_memory(code[p])
            if pm and pm[2] in STATE:
                assert pm[3] == 8, pm
                # Its rewritten load/store may itself have a spill wrapper.
                texts = rewritten[p]
                for i, text in enumerate(texts):
                    q = image.private_memory(text)
                    if q and q[2] == pm[2]:
                        load_, r, off, _ = q
                        dst, src = (r, STATE[off]) if load_ else (STATE[off], r)
                        texts[i] = '' if dst == src else f'mov x{dst}, x{src}'
            changes.update({p: rewritten[p]})
    with parity.raw_at(parity.RAW):
        image.emit(m, original, fs, name+'-allocated', changes)
        m2, c2, fs2 = instrument.load_generated(name+'-allocated')
    old = dict(c2)
    cleanup(c2, fs2)
    recipes.emit(name, c2, old, m2, fs2)
    # JSON keys cannot be tuples.
    for st in stats.values(): st['spillSlots'] = {str(k): v for k, v in st['spillSlots'].items()}
    write(name+'-allocation', dict(state=STATE, aliases=aliases, functions=stats))
    print(name, 'state regs', STATE, 'spill end', next_spill, flush=True)


def inline_all(source, name):
    m, code, fs = load(source)
    by_start = {f['start']: f for f in fs}
    serial, sites = 0, []
    def clone(f, continuation, active, origin):
        nonlocal serial
        assert f['name'] not in active, 'recursive call graph'
        serial += 1; prefix = f'Lrs{serial}_'
        body = []
        for p in range(f['start'], f['end'], 4):
            body.append(prefix+f'{p:x}:')
            t = code[p]; op, target = image.mnemonic(t), image.target(p, t)
            pm = image.private_memory(t)
            if pm and pm[1] == 30 and pm[2] == FRAMES[f['name']]['link']: continue
            if op == 'bl':
                callee = by_start[target]
                sites.append(dict(caller=f['name'], callee=callee['name']))
                body += clone(callee, prefix+f'{p+4:x}', active | {f['name']}, origin)
            elif op == 'ret': body.append('b '+continuation)
            elif op == 'adr': body.append(re.sub(r'#-?\d+', f'#{target-origin}', t))
            elif target is not None:
                assert f['start'] <= target < f['end']
                body.append(re.sub(r'0x[0-9a-f]+$', prefix+f'{target:x}', t))
            else: body.append(t)
        return body
    root = next(f for f in fs if f['name'] == 'lex_spans')
    changes = {}
    for p in range(root['start'], root['end'], 4):
        if image.mnemonic(code[p]) == 'bl':
            changes[p] = clone(by_start[image.target(p, code[p])], f'L{p+4:x}', {'lex_spans'}, p)
    with parity.raw_at(parity.RAW):
        image.emit(m, code, fs, name+'-inlined', changes)
        m, code, fs = instrument.load_generated(name+'-inlined')
    old = dict(code); cleanup(code, fs)
    recipes.emit(name, code, old, m, fs)
    write(name+'-inline', sites)


def promote(source, name, buffers=False):
    m, original, fs = load(source)
    code = dict(original)
    scalar = {h['offset'] for f in FRAMES.values() for h in f['homes']
              if buffers or not h['indirect']}
    scalar |= {p for f in FRAMES.values() for p in f['temporaries']+f['results']}
    if buffers:
        scalar |= {p for f in FRAMES.values() for p in range(f['frame']+8*len(f['homes']),
                   min(f['results'] or f['temporaries']), 8)}
    scalar -= v2promo_alloc.taken_slots(code)
    root = next(f for f in fs if f['name'] == 'lex_spans')
    assert not any(image.mnemonic(code[p]) == 'bl' for p in range(root['start'], root['end'], 4))
    replacements = 0
    for p in range(root['start'], root['end'], 4):
        pm = image.private_memory(code[p])
        if pm and pm[2] in scalar and pm[3] == 8:
            load_, r, off, _ = pm; v = VIRTUAL+off
            dst, src = (r, v) if load_ else (v, r)
            code[p] = f'mov x{dst}, x{src}'; replacements += 1
    # State is globally fixed; earlier spill cells remain ordinary memory.
    spill_start = max(pm[2]+8 for t in original.values() for pm in [image.private_memory(t)] if pm)
    spill_start = (spill_start+7)//8*8
    changes, stats = allocate(code, root, FIXED | set(STATE_REGS), set(STATE_REGS), spill_start)
    with parity.raw_at(parity.RAW):
        image.emit(m, original, fs, name+'-allocated', changes)
        m, c2, fs2 = instrument.load_generated(name+'-allocated')
    old = dict(c2); cleanup(c2, fs2)
    recipes.emit(name, c2, old, m, fs2)
    stats['spillSlots'] = {str(k): v for k, v in stats['spillSlots'].items()}
    write(name+'-promotion', dict(replacedAccesses=replacements, allocation=stats))
    print(name, 'replaced accesses', replacements, 'spills', stats['spilledWebs'], flush=True)


def locals(source, name):
    inline_all(source, name+'-inline')
    promote(name+'-inline', name)


def buffers(source, name):
    promote(source, name, True)


def chains(source, name):
    import parity_schedule
    m, code, fs = load(source)
    old = dict(code)
    folds = recipes.indexed_addresses(code, fs)
    immediates = recipes.immediate_operands(code, fs)
    flags = recipes.flag_branches(code, fs)
    cleanup(code, fs)
    recipes.emit(name+'-indexed', code, old, m, fs)
    parity_schedule.hoist(name+'-indexed', name+'-hoisted', FRAMES)
    parity_schedule.schedule(name+'-hoisted', name)
    write(name+'-chains', dict(indexedFolds=folds, immediates=immediates, flagBranches=flags))


def dynamic_weights(name):
    blocks = json.loads((parity.RAW / f'gap-{name}-blocks.json').read_text())
    counts = dict(map(lambda line: map(int, line.split()),
                     (parity.RAW / f'gap-{name}-counts.txt').read_text().splitlines()))
    weights, pc = {}, 0
    for b in blocks:
        for _ in b['instructions']: weights[pc] = counts[b['id']]; pc += 4
    return weights


def dead_private_stores(code, root):
    pcs = list(range(root['start'], root['end'], 4))
    taken = v2promo_alloc.taken_slots(code)
    slots = {pm[2] for p in pcs for pm in [image.private_memory(code[p])] if pm and pm[3] == 8}-taken
    succ = {p: [q for q in optimize.successors(p, code[p], code) if q in pcs] for p in pcs}
    live = {p: set() for p in pcs}
    changed = True
    while changed:
        changed = False
        for p in reversed(pcs):
            out = set().union(*(live[q] for q in succ[p]))
            pm = image.private_memory(code[p])
            new = out
            if pm and pm[2] in slots: new = out | {pm[2]} if pm[0] else out-{pm[2]}
            if new != live[p]: live[p] = new; changed = True
    removed = 0
    for p in pcs:
        pm = image.private_memory(code[p])
        if pm and not pm[0] and pm[2] in slots and pm[2] not in set().union(*(live[q] for q in succ[p])):
            code[p] = ''; removed += 1
    return removed


def flex(source, name, scavenge=False):
    """After inlining, reuse state registers when their actual webs are dead.

    Re-promote actual spills and remaining private cells using measured weights.
    This is the bounded counter-directed extension, not another call protocol.
    """
    m, original, fs = load(source)
    code = dict(original)
    root = next(f for f in fs if f['name'] == 'lex_spans')
    assert not any(image.mnemonic(code[p]) == 'bl' for p in range(root['start'], root['end'], 4))
    removed = 0
    for _ in range(12):
        n = dead_private_stores(code, root)
        removed += n
        n += optimize.dead(code)
        if not n: break
    taken = v2promo_alloc.taken_slots(code)
    replacements = 0
    for p in range(root['start'], root['end'], 4):
        pm = image.private_memory(code[p])
        if pm and pm[2] >= 80 and pm[1] != 30 and pm[2] not in taken and pm[3] == 8:
            load_, r, off, _ = pm; v = VIRTUAL+off
            dst, src = (r, v) if load_ else (v, r)
            code[p] = f'mov x{dst}, x{src}'; replacements += 1
    spill_start = (max(pm[2]+8 for t in original.values() for pm in [image.private_memory(t)] if pm)+7)//8*8
    changes, stats = allocate(code, root, FIXED, set(), spill_start, dynamic_weights(source), scavenge)
    with parity.raw_at(parity.RAW):
        image.emit(m, original, fs, name+'-allocated', changes)
        m, code, fs = instrument.load_generated(name+'-allocated')
    old = dict(code); cleanup(code, fs)
    recipes.emit(name, code, old, m, fs)
    stats['spillSlots'] = {str(k): v for k, v in stats['spillSlots'].items()}
    write(name+'-flex', dict(deadStores=removed, replacedAccesses=replacements, allocation=stats, scavenge=scavenge))
    print(name, 'dead stores', removed, 'replaced', replacements, 'spills', stats['spilledWebs'], flush=True)


def scavenge(source, name):
    flex(source, name, True)
