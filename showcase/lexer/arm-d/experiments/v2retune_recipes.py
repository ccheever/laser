#!/usr/bin/env python3
"""Exact V2 layout ports of PARITY's newline and four-store address recipes.

@ref LLP 0002.003#118-s4-the-route — reuse V2's shape and canonical pool.
This is an unproved, fail-closed matcher, never part of the proved compiler.
"""
import re

import image
import optimize


def indexed_addresses(code, fs):
    """Follow V2's staged addresses through exact private scratch accesses.

    No scratch store is removed: only the final memory operand changes. Clear
    memory facts on unknown stores and calls, just as optimize.forward does.
    """
    count = 0
    for start, end in image.blocks(code, fs):
        values = {r: ('entry', start, r) for r in range(31)}
        memory = {}
        for pc in range(start, end, 4):
            text = code[pc]
            if not text:
                continue
            op = image.mnemonic(text)
            if op == 'bl':
                values = {r: ('call', pc, r) for r in range(31)}
                memory.clear()
                continue
            available = lambda expr: next((r for r, v in values.items() if v == expr), None)
            access = re.fullmatch(r'(ldr[b h]?|str[b h]?) ([xw]\d+), \[x(\d+)\]', text)
            if access and values[int(access[3])][0] == 'add':
                expr = values[int(access[3])]
                size = 1 if op.endswith('b') else 2 if op.endswith('h') else 4 if access[2][0] == 'w' else 8
                for left, right in ((expr[1], expr[2]), (expr[2], expr[1])):
                    base = available(left)
                    if base is None:
                        continue
                    operand = None
                    if right[0] == 'constant' and 0 <= right[1] <= 4095*size and right[1] % size == 0:
                        operand = f'#{right[1]}'
                    if right[0] == 'lsl' and right[2] in (0, size.bit_length()-1):
                        index = available(right[1])
                        if index is not None:
                            operand = f'x{index}, lsl #{right[2]}'
                    index = available(right)
                    if operand is None and index is not None:
                        operand = f'x{index}'
                    if operand is not None:
                        code[pc] = f'{op} {access[2]}, [x{base}, {operand}]'
                        count += 1
                        break
            pm = image.private_memory(text)
            # Memory facts describe original operations, independent of a fold.
            if pm:
                load, reg, offset, size = pm
                if load:
                    values[reg] = memory.setdefault((offset, size), ('load', pc, reg))
                else:
                    for key in list(memory):
                        if key[0] < offset+size and offset < key[0]+key[1]:
                            del memory[key]
                    if size == 8:
                        memory[offset, size] = values[reg]
                continue
            if op.startswith('str'):
                memory.clear()
            move = re.fullmatch(r'mov x(\d+), (?:x(\d+)|#(0x[0-9a-f]+|\d+))', text)
            binary = re.fullmatch(r'(add|mul|lsl) x(\d+), x(\d+), (?:x(\d+)|#(0x[0-9a-f]+|\d+))', text)
            value = None
            if move:
                value = values[int(move[2])] if move[2] else ('constant', int(move[3], 0))
                dst = int(move[1])
            elif binary:
                op_, dst, a, b, immediate = binary.groups()
                dst = int(dst)
                left = values[int(a)]
                right = values[int(b)] if b else ('constant', int(immediate, 0))
                if op_ == 'add':
                    value = ('add', left, right)
                elif right[0] == 'constant':
                    k = right[1]
                    if op_ == 'lsl' and k < 64:
                        value = ('lsl', left, k)
                    if op_ == 'mul' and k and k & (k-1) == 0:
                        value = ('lsl', left, k.bit_length()-1)
            for r in optimize.effects(text)[1]-{32}:
                values[r] = ('definition', pc, r)
            if value is not None:
                values[dst] = value
    return count


def newline(code, fs):
    root = next(f for f in fs if f['name'] == 'lex_spans')
    prefix = ['mov x0, x13', 'mov x1, x9', 'cmp x0, x1', 'cset x0, lo',
              'str x0, [x6, #0x4928]']
    sites = [p for p in range(root['start'], root['end'], 4)
             if [code.get(p+4*i) for i in range(len(prefix))] == prefix]
    assert len(sites) == 1, sites
    start = sites[0]
    end = start+128
    expected = prefix + [
        'mov x0, x13', 'mov x1, x9', 'cmp x0, x1', 'cset x0, lo',
        f'cbz x0, 0x{start+100:x}', 'mov x0, x13', 'mov x1, #0x1',
        'mul x0, x0, x1', 'ldr x1, [x6, #0x4b30]', 'add x0, x1, x0',
        'ldrb w0, [x0]', 'str x0, [x6, #0x4930]', 'ldr x0, [x6, #0x4930]',
        'mov x1, #0xa', 'cmp x0, x1', 'cset x0, eq', 'mov x1, #0x1',
        'eor x0, x0, x1', 'str x0, [x6, #0x4928]', f'b 0x{start+100:x}',
        'ldr x0, [x6, #0x4928]', f'cbz x0, 0x{end:x}', 'mov x0, x13',
        'mov x1, #0x1', 'add x0, x0, x1', 'mov x13, x0', f'b 0x{start:x}']
    assert [code[p] for p in range(start, end, 4)] == expected
    live, _ = optimize.liveness(code)
    assert not ({0, 1, 2, 3, 4, 32} & live[end]), live[end]
    # The original scratch homes have no consumer outside the matched loop.
    assert not any(pm and pm[0] and pm[2] in (0x4928, 0x4930)
                   for p, t in code.items() if not start <= p < end
                   for pm in [image.private_memory(t)])
    replacement = ['cmp x13, x9', f'b.hs 0x{end:x}', 'ldr x1, [x6, #0x4b30]',
                   'ldrb w0, [x1, x13]', 'cmp x0, #10', f'b.eq 0x{end:x}',
                   'add x13, x13, #1', f'b 0x{start:x}']
    for pc in range(start, end, 4):
        code[pc] = replacement[(pc-start)//4] if pc < start+4*len(replacement) else ''
    return dict(start=start, end=end, originalWords=32, replacementWords=8)


def output_address(code, fs):
    """Share V2's standalone emit address without inlining emit or its calls."""
    f = next(f for f in fs if f['name'] == 'emit')
    prefix = ['ldr x16, [x6, #0x1b60]', 'ldr x0, [x16]', 'mov x1, #0x10',
              'mul x0, x0, x1', 'ldr x1, [x6, #0x1ba0]', 'add x0, x1, x0']
    sites = [p for p in range(f['start'], f['end'], 4)
             if [code.get(p+4*i) for i in range(6)] == prefix]
    assert len(sites) == 4, sites
    stores = []
    for i, p in enumerate(sites):
        q = p+24
        if i:
            expected = [f'mov x2, #0x{4*i:x}', 'add x0, x0, x2']
            assert [code[q], code[q+4]] == expected
            q += 8
        assert code[q] == 'str x0, [x6, #0x1bb0]'
        stop = sites[i+1] if i < 3 else f['end']
        candidates = [s for s in range(q+4, stop, 4) if code[s] == 'str w0, [x1]']
        assert len(candidates) == 1, candidates
        store = candidates[0]
        assert code[store-4] == 'ldr x1, [x6, #0x1bb0]'
        assert all(image.mnemonic(code[s]) not in ('bl', 'b', 'cbz', 'cbnz')
                   for s in range(p, store, 4))
        stores.append((q, store))
    live, _ = optimize.liveness(code)
    start, end = sites[0], stores[-1][1]+4
    scratch = next(r for r in (17, 5, 7, 8, 2) if r not in live[start]
                   and all(r not in optimize.registers(code[p]) for p in range(start, end, 4)))
    code[start+8] = 'lsl x0, x0, #4'
    code[start+12] = ''
    code[start+20] = f'add x{scratch}, x1, x0'
    for i, (p, (address_store, store)) in enumerate(zip(sites, stores)):
        if i:
            for q in range(p, address_store, 4):
                code[q] = ''
        code[address_store] = code[store-4] = ''
        code[store] = f'str w0, [x{scratch}, #{4*i}]'
    return 1
