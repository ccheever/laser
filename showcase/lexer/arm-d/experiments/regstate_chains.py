#!/usr/bin/env python3
"""Unproved local value numbering and shifted-address recipes.

@ref LLP 0002.003#118-s4-the-route — measure dependent address chains after allocation.
"""
import re

import image
import optimize
import parity_recipes as recipes
import regstate_alloc as alloc


def build(source, name):
    m, code, fs = alloc.load(source)
    old = dict(code)
    shifted = common = 0
    for start, end in image.blocks(code, fs):
        values = {r: ('entry', start, r) for r in range(31)}
        for p in range(start, end, 4):
            t = code[p]
            if not t: continue
            op = image.mnemonic(t)
            if op == 'bl': values = {r: ('call', p, r) for r in range(31)}; continue
            binary = re.fullmatch(r'(add|sub|and|orr|eor|mul) x(\d+), x(\d+), (?:x(\d+)|#(0x[0-9a-f]+|\d+))', t)
            shift = re.fullmatch(r'(lsl|lsr) x(\d+), x(\d+), #(0x[0-9a-f]+|\d+)', t)
            extract = re.fullmatch(r'ubfx x(\d+), x(\d+), #(0x[0-9a-f]+|\d+), #(0x[0-9a-f]+|\d+)', t)
            move = re.fullmatch(r'mov x(\d+), (?:x(\d+)|#(0x[0-9a-f]+|\d+))', t)
            expr = dst = None
            if binary:
                dst = int(binary[2]); left = values[int(binary[3])]
                right = values[int(binary[4])] if binary[4] else ('constant', int(binary[5], 0))
                expr = (binary[1], left, right)
                if binary[1] == 'add' and binary[4]:
                    for a, b, base in [(left, right, int(binary[3])), (right, left, int(binary[4]))]:
                        if b[0] != 'lsl': continue
                        index = next((r for r, v in values.items() if v == b[1]), None)
                        if index is not None:
                            code[p] = f'add x{dst}, x{base}, x{index}, lsl #{b[2]}'
                            shifted += 1; break
            elif shift:
                dst = int(shift[2]); expr = (shift[1], values[int(shift[3])], int(shift[4], 0))
            elif extract:
                dst = int(extract[1]); expr = ('ubfx', values[int(extract[2])], int(extract[3], 0), int(extract[4], 0))
            elif move:
                dst = int(move[1]); expr = values[int(move[2])] if move[2] else ('constant', int(move[3], 0))
            if expr is not None:
                same = next((r for r, v in values.items() if v == expr), None)
                if same is not None and not move:
                    code[p] = '' if dst == same else f'mov x{dst}, x{same}'
                    common += 1
                values[dst] = expr
            else:
                for r in optimize.effects(t)[1]-{32}: values[r] = ('definition', p, r)
    alloc.cleanup(code, fs)
    recipes.emit(name, code, old, m, fs)
    alloc.write(name+'-addresses', dict(shiftedAdds=shifted, commonExpressions=common))
    print(name, 'shifted adds', shifted, 'common expressions', common, flush=True)


def predicates(source, name, hybrid=False):
    """Replace exact ASCII range diamonds by arithmetic membership tests."""
    m, code, fs = alloc.load(source)
    original = dict(code)
    root = next(f for f in fs if f['name'] == 'lex_spans')
    live, _ = optimize.liveness(code)
    changes, sites = {}, []
    save_base = (max(pm[2]+8 for t in code.values() for pm in [image.private_memory(t)] if pm)+7)//8*8
    assert save_base+16 <= 25904
    for p in range(root['start'], root['end'], 4):
        first = re.fullmatch(r'cmp x(\d+), #0x41', code[p])
        if not first or not code.get(p+4, '').startswith('b.lo '): continue
        src = int(first[1])
        word = code.get(p+32) == f'cmp x{src}, #0x30'
        tail = p+(48 if word else 32)
        result = re.fullmatch(r'cset x(\d+), eq' if word else r'mov x(\d+), #0x0', code.get(tail+4 if word else tail, ''))
        if not result: continue
        dst = int(result[1])
        yes = tail+(12 if word else 8)
        done = yes+4
        expected = [f'cmp x{src}, #0x41', f'b.lo 0x{p+16:x}', f'cmp x{src}, #0x5a', f'b.ls 0x{yes:x}',
                    f'cmp x{src}, #0x61', f'b.lo 0x{p+32:x}', f'cmp x{src}, #0x7a', f'b.ls 0x{yes:x}']
        if word:
            expected += [f'cmp x{src}, #0x30', f'b.lo 0x{p+48:x}', f'cmp x{src}, #0x39', f'b.ls 0x{yes:x}',
                         f'cmp x{src}, #0x5f', f'cset x{dst}, eq', f'b 0x{done:x}', f'mov x{dst}, #0x1']
        else:
            expected += [f'mov x{dst}, #0x0', f'b 0x{done:x}', f'mov x{dst}, #0x1']
        if [code.get(q) for q in range(p, done, 4)] != expected: continue
        if 32 in live[done]: continue
        assert not any(p < image.target(q, t) < done for q, t in code.items()
                       if image.mnemonic(t) != 'adr' and image.target(q, t) is not None and not p <= q < done)
        occupied = live[p] | live[done] | {src, dst, 6, 18, 29, 30, 32}
        candidates = [17, 16, 8, 7, 5, 4, 3, 2, 1, 0]+list(range(9, 16))+list(range(19, 29))
        free = [r for r in candidates if r not in occupied]
        needed = 2 if word and src == dst else 1
        chosen = free[:needed]
        borrowed = []
        while len(chosen) < needed:
            r = next(r for r in candidates if r not in chosen and r not in {src, dst})
            chosen.append(r); borrowed.append(r)
        body = [f'str x{r}, [x6, #{save_base+8*i}]' for i, r in enumerate(borrowed)]
        tmp = chosen[0]
        char = src
        if word and src == dst:
            char = chosen[1]; body.append(f'mov x{char}, x{src}')
        body += [f'orr x{tmp}, x{char}, #0x20', f'sub x{tmp}, x{tmp}, #97', f'cmp x{tmp}, #25']
        if word and hybrid:
            prefix = f'Lrs_predicate_{p:x}_'
            body += [f'b.ls {prefix}yes', f'sub x{tmp}, x{char}, #48', f'cmp x{tmp}, #9',
                     f'b.ls {prefix}yes', f'cmp x{char}, #95', f'cset x{dst}, eq', f'b {prefix}done',
                     prefix+'yes:', f'mov x{dst}, #1', prefix+'done:']
        else:
            body += [f'cset x{dst}, ls']
        if word and not hybrid:
            body += [f'sub x{tmp}, x{char}, #48', f'cmp x{tmp}, #9', f'cset x{tmp}, ls',
                     f'orr x{dst}, x{dst}, x{tmp}', f'cmp x{char}, #95', f'cset x{tmp}, eq',
                     f'orr x{dst}, x{dst}, x{tmp}']
        body += [f'ldr x{r}, [x6, #{save_base+8*i}]' for i, r in enumerate(borrowed)]
        changes[p] = body
        for q in range(p+4, done, 4): changes[q] = []
        sites.append(dict(pc=p, kind='word' if word else 'letter', borrowed=borrowed, hybrid=hybrid))
    with alloc.parity.raw_at(alloc.parity.RAW):
        image.emit(m, original, fs, name+'-expanded', changes)
        m, code, fs = alloc.instrument.load_generated(name+'-expanded')
    old = dict(code); alloc.cleanup(code, fs)
    recipes.emit(name, code, old, m, fs)
    alloc.write(name+'-predicates', sites)
    print(name, 'arithmetic predicate sites', sites, flush=True)


def schedule(source, name):
    """List-schedule with exact private-cell aliasing and a load-latency model.

    This instance has no materialized private pointers or calls in root. Other
    memory originates in the disjoint ABI input/output/scratch regions or pool.
    Unknown other-memory stores retain their order with all other memory.
    """
    m, code, fs = alloc.load(source)
    old = dict(code)
    root = next(f for f in fs if f['name'] == 'lex_spans')
    assert not any(6 in optimize.effects(code[p])[0] and not image.private_memory(code[p])
                   for p in range(root['start'], root['end'], 4))
    moved = blocks = 0
    for start, end in image.blocks(code, fs):
        if not root['start'] <= start < root['end']: continue
        pcs = list(range(start, end, 4))
        if len(pcs) < 3: continue
        texts = [code[p] for p in pcs]
        effects = [optimize.effects(t) for t in texts]
        pm = [image.private_memory(t) for t in texts]
        memory = [image.mnemonic(t).startswith(('ldr', 'str')) for t in texts]
        stores = [image.mnemonic(t).startswith('str') for t in texts]
        barriers = [image.mnemonic(t) in ('adr', 'b', 'bl', 'ret', 'cbz', 'cbnz', 'tbz', 'tbnz')
                    or image.mnemonic(t).startswith('b.') for t in texts]
        pred, succ = [set() for _ in pcs], [set() for _ in pcs]
        for i in range(len(pcs)):
            ui, di = effects[i]
            for j in range(i+1, len(pcs)):
                uj, dj = effects[j]
                dependent = bool(di & (uj | dj) or ui & dj or barriers[i] or barriers[j])
                if memory[i] and memory[j] and (stores[i] or stores[j]):
                    if pm[i] and pm[j]:
                        dependent |= pm[i][2] < pm[j][2]+pm[j][3] and pm[j][2] < pm[i][2]+pm[i][3]
                    elif not pm[i] and not pm[j]: dependent = True
                if dependent: succ[i].add(j); pred[j].add(i)
        critical = {}
        for i in reversed(range(len(pcs))):
            critical[i] = (4 if memory[i] and not stores[i] else 1)+max((critical[j] for j in succ[i]), default=0)
        pending, order, done = set(range(len(pcs))), [], set()
        while pending:
            ready = [i for i in pending if pred[i] <= done]
            assert ready
            i = max(ready, key=lambda i: (critical[i], memory[i] and not stores[i], -i))
            order.append(i); done.add(i); pending.remove(i)
        moved += sum(i != j for i, j in enumerate(order)); blocks += 1
        for p, i in zip(pcs, order): code[p] = texts[i]
    recipes.emit(name, code, old, m, fs)
    alloc.write(name+'-schedule', dict(movedInstructions=moved, blocks=blocks, assumedLoadLatency=4))
    print(name, 'moved instructions', moved, 'blocks', blocks, flush=True)
