#!/usr/bin/env python3
"""Unproved scalar recipe experiments on the existing all-postopt image.

@ref LLP 0002.003#118-s4-the-route — compose measured remedies outside accepted images.
"""
import argparse
import json
import re

import gap_recipes
import image
import instrument
import optimize
import parity


def cleanup(code, fs, destinations=False):
    for _ in range(16):
        n = gap_recipes.route(code, fs)
        if destinations:
            n += route_results(code, fs)
        n += optimize.dead(code)
        if n == 0:
            break


def route_results(code, fs):
    """Retarget a producer through its final copy when both live ranges allow it."""
    live, succ = optimize.liveness(code)
    changes = 0
    protected = {6, 18, 29, 30}
    for start, end in image.blocks(code, fs):
        for pc in range(start, end, 4):
            move = re.fullmatch(r'mov x(\d+), x(\d+)', code[pc])
            if not move:
                continue
            dst, src = map(int, move.groups())
            if dst == src or {dst, src} & protected:
                continue
            after = set().union(*(live.get(s, set()) for s in succ[pc]))
            if src in after:
                continue
            for producer in range(pc-4, start-1, -4):
                uses, defs = optimize.effects(code[producer])
                if dst in uses | defs:
                    break
                if src not in defs:
                    continue
                first = re.match(r'(\S+ [wx])'+str(src)+r'\b', code[producer])
                if first and image.mnemonic(code[producer]) != 'bl':
                    code[producer] = (code[producer][:first.start(0)] + first[1]+str(dst)
                                      + code[producer][first.end():])
                    for q in range(producer+4, pc, 4):
                        code[q] = re.sub(r'\b([wx])'+str(src)+r'\b',
                                         lambda m: m[1]+str(dst), code[q])
                    code[pc] = ''
                    changes += 1
                break
    return changes


def newline(code):
    start = next(pc for pc, text in code.items() if text == 'cmp x13, x9'
                 and code.get(pc+4) == 'cset x0, lo')
    end = start+100
    assert code[end-4] == f'b 0x{start:x}'
    live, _ = optimize.liveness(code)
    assert not ({0, 1, 2, 3, 4, 32} & live[end])
    for pc in range(start, end, 4):
        code[pc] = ''
    for pc, line in zip(range(start, end, 4), [
            'cmp x13, x9', f'b.hs 0x{end:x}', 'ldr x1, [x6, #0x4b60]',
            'ldrb w0, [x1, x13]', 'cmp x0, #10', f'b.eq 0x{end:x}',
            'add x13, x13, #1', f'b 0x{start:x}']):
        code[pc] = line


def emit(name, code, original, manifest, fs):
    with parity.raw_at(parity.RAW):
        image.emit(manifest, original, fs, 'gap-'+name,
                   {pc: [text] if text else [] for pc, text in code.items() if text != original[pc]})
    print(name, sum(bool(t) for t in code.values()), 'static instructions', flush=True)


def output_address(code, fs):
    """Share the scanner emit payload's four identical token-address recipes."""
    live, _ = optimize.liveness(code)
    f = next(f for f in fs if f['name'] == 'scan_line')
    prefix = ['ldr x16, [x6, #0x43d0]', 'ldr x0, [x16]',
              'lsl x0, x0, #4', 'ldr x1, [x6, #0x46b8]']
    sites = [pc for pc in range(f['start'], f['end'], 4)
             if [code.get(pc+4*i) for i in range(4)] == prefix]
    groups = []
    for start in sites:
        if groups and start <= groups[-1][-1]:
            continue
        group = [p for p in sites if start <= p < start+256][:4]
        if len(group) != 4 or code[group[0]+16] != 'add x3, x1, x0':
            continue
        fields = [next((q for q in range(p+20, p+32, 4)
                        if code[q] == f'add x3, x0, #0x{4*i:x}'), None)
                  for i, p in enumerate(group[1:], 1)]
        if any(code[p+16] != 'add x0, x1, x0' or fields[i-1] is None
               for i, p in enumerate(group[1:], 1)):
            continue
        end = next(p for p in range(group[3]+24, group[3]+128, 4)
                   if code[p].startswith('str w') and code[p].endswith('[x3]'))
        scratch = next((r for r in [17, 2, 5, 7, 8] if r not in live[start]
                        and all(r not in optimize.registers(code[p])
                                for p in range(start, end+4, 4))), None)
        assert scratch is not None, (start, end)
        code[start+16] = f'add x{scratch}, x1, x0'
        for i, p in enumerate(group):
            store = next(q for q in range(p+16, (group[i+1] if i < 3 else end+4), 4)
                         if code[q].startswith('str w') and code[q].endswith('[x3]'))
            code[store] = code[store].replace('[x3]', f'[x{scratch}, #{4*i}]')
            if i:
                for q in range(p, fields[i-1]+4, 4):
                    code[q] = ''
        groups.append(group)
    assert len(groups) == 1, groups
    return len(groups)


def indexed_addresses(code, fs):
    changes = 0
    for start, end in image.blocks(code, fs):
        values = {r: ('entry', start, r) for r in range(31)}
        for pc in range(start, end, 4):
            text = code[pc]
            if not text:
                continue
            if image.mnemonic(text) == 'bl':
                values = {r: ('call', pc, r) for r in range(31)}
                continue
            def available(value):
                return next((r for r in values if values[r] == value), None)
            memory = re.fullmatch(r'(ldr[b h]?|str[b h]?) ([xw]\d+), \[x(\d+)\]', text)
            if memory:
                op, reg, base = memory.groups()
                size = 1 if op.endswith('b') else 2 if op.endswith('h') else 4 if reg[0] == 'w' else 8
                expr = values[int(base)]
                if expr[0] == 'add':
                    for left, right in [(expr[1], expr[2]), (expr[2], expr[1])]:
                        a, b = available(left), available(right)
                        if a is None:
                            continue
                        if right[0] == 'constant' and 0 <= right[1] <= 4095*size and right[1] % size == 0:
                            code[pc] = f'{op} {reg}, [x{a}, #{right[1]}]'
                            break
                        if right[0] == 'lsl' and right[2] in (0, size.bit_length()-1):
                            index = available(right[1])
                            if index is not None:
                                code[pc] = f'{op} {reg}, [x{a}, x{index}, lsl #{right[2]}]'
                                break
                        if b is not None:
                            code[pc] = f'{op} {reg}, [x{a}, x{b}]'
                            break
            if code[pc] != text:
                changes += 1
            move = re.fullmatch(r'mov x(\d+), x(\d+)', text)
            const = re.fullmatch(r'mov x(\d+), #(0x[0-9a-f]+|\d+)', text)
            add = re.fullmatch(r'add x(\d+), x(\d+), (?:x(\d+)|#(0x[0-9a-f]+|\d+))', text)
            shift = re.fullmatch(r'lsl x(\d+), x(\d+), #(0x[0-9a-f]+|\d+)', text)
            if move:
                values[int(move[1])] = values[int(move[2])]
            elif const:
                values[int(const[1])] = ('constant', int(const[2], 0))
            elif add:
                right = values[int(add[3])] if add[3] else ('constant', int(add[4], 0))
                values[int(add[1])] = ('add', values[int(add[2])], right)
            elif shift:
                values[int(shift[1])] = ('lsl', values[int(shift[2])], int(shift[3], 0))
            else:
                for reg in optimize.effects(text)[1] - {32}:
                    values[reg] = ('definition', pc, reg)
    return changes


def addresses():
    with parity.raw_at(parity.RAW):
        m, original, fs = instrument.load_generated('gap-newline')
    code = dict(original)
    print('shared emit payloads', output_address(code, fs))
    for _ in range(4):
        print('indexed addressing folds', indexed_addresses(code, fs))
        cleanup(code, fs, True)
    emit('addresses', code, original, m, fs)


INVERSE = dict(eq='ne', ne='eq', lo='hs', hs='lo', hi='ls', ls='hi',
               lt='ge', ge='lt', gt='le', le='gt', mi='pl', pl='mi', vs='vc', vc='vs')


def flag_branches(code, fs):
    """Track a Boolean's relation to current NZCV through CFG merges."""
    blocks = image.blocks(code, fs)
    owner = {pc: start for start, end in blocks for pc in range(start, end, 4)}
    predecessors = {start: [] for start, _ in blocks}
    for start, end in blocks:
        for q in optimize.successors(end-4, code[end-4], code):
            if q in owner:
                predecessors[owner[q]].append(start)
    outputs = {start: None for start, _ in blocks}
    changes = {}
    def walk(start, end, facts):
        facts = dict(facts)
        for pc in range(start, end, 4):
            text = code[pc]
            if not text:
                continue
            op = image.mnemonic(text)
            branch = re.fullmatch(r'(cbz|cbnz) [wx](\d+), (0x[0-9a-f]+)', text)
            if branch and facts.get(int(branch[2]), ('',))[0] == 'condition':
                cond = facts[int(branch[2])][1]
                changes[pc] = f'b.{cond if branch[1] == "cbnz" else INVERSE[cond]} {branch[3]}'
            if op == 'bl':
                facts.clear()
                continue
            uses, defs = optimize.effects(text)
            move = re.fullmatch(r'mov [wx](\d+), [wx](\d+)', text)
            const = re.fullmatch(r'mov [wx](\d+), #(0x[0-9a-f]+|\d+)', text)
            cset = re.fullmatch(r'cset [wx](\d+), (\w+)', text)
            xor = re.fullmatch(r'eor [wx](\d+), [wx](\d+), (?:[wx](\d+)|#(0x[0-9a-f]+|\d+))', text)
            value = None
            if move:
                value = facts.get(int(move[2]))
            elif const:
                value = ('constant', int(const[2], 0))
            elif cset:
                value = ('condition', cset[2])
            elif xor:
                left = facts.get(int(xor[2]))
                right = facts.get(int(xor[3])) if xor[3] else ('constant', int(xor[4], 0))
                if left and left[0] == 'condition' and right == ('constant', 1):
                    value = ('condition', INVERSE[left[1]])
            for reg in defs:
                facts.pop(reg, None)
            if 32 in defs:
                facts = {r: v for r, v in facts.items() if v[0] != 'condition'}
            if value:
                facts[int((move or const or cset or xor)[1])] = value
        return facts
    for _ in range(len(blocks)+1):
        changed = False
        for start, end in blocks:
            incoming = [outputs[p] for p in predecessors[start] if outputs[p] is not None]
            facts = dict(incoming[0]) if incoming else {}
            for other in incoming[1:]:
                facts = {r: v for r, v in facts.items() if other.get(r) == v}
            new = walk(start, end, facts)
            if new != outputs[start]:
                outputs[start] = new
                changed = True
        if not changed:
            break
    # Discard provisional substitutions from early dataflow iterations.
    changes.clear()
    for start, end in blocks:
        incoming = [outputs[p] for p in predecessors[start] if outputs[p] is not None]
        facts = dict(incoming[0]) if incoming else {}
        for other in incoming[1:]:
            facts = {r: v for r, v in facts.items() if other.get(r) == v}
        walk(start, end, facts)
    code.update(changes)
    return len(changes)


def flags():
    with parity.raw_at(parity.RAW):
        m, original, fs = instrument.load_generated('gap-state')
    code = dict(original)
    for _ in range(3):
        print('flag branches', flag_branches(code, fs))
        cleanup(code, fs, True)
    emit('flags', code, original, m, fs)


def logical_immediate(value, bits=64):
    for size in (2, 4, 8, 16, 32, 64):
        if size > bits:
            continue
        mask = (1 << size)-1
        pattern = value & mask
        if sum(pattern << shift for shift in range(0, bits, size)) != value:
            continue
        for ones in range(1, size):
            initial = (1 << ones)-1
            if any(((initial >> rotation) | (initial << (size-rotation))) & mask == pattern
                   for rotation in range(size)):
                return True
    return False


def immediate_operands(code, fs):
    n = 0
    for start, end in image.blocks(code, fs):
        constants = {}
        widths = {}
        normalized = {}
        for pc in range(start, end, 4):
            text = code[pc]
            if not text:
                continue
            op = image.mnemonic(text)
            if op == 'bl':
                constants.clear()
                widths.clear()
                normalized.clear()
                continue
            binary = re.fullmatch(r'(add|sub|cmp|lsl|lsr|asr|and|orr|eor) ([wx])(\d+), ([wx])(\d+)(?:, ([wx])(\d+))?', text)
            if binary:
                op_, width, a, _, b, _, c = binary.groups()
                right = int(c if c is not None else b)
                k = constants.get(right)
                if k is not None:
                    allowed = ((op_ in ('add', 'sub', 'cmp') and k <= 4095) or
                               (op_ in ('lsl', 'lsr', 'asr') and k < (32 if width == 'w' else 64)) or
                               (op_ in ('and', 'orr', 'eor') and logical_immediate(k, 32 if width == 'w' else 64)))
                    if allowed:
                        prefix = f'{op_} {width}{a}, '
                        if c is not None:
                            prefix += f'{width}{b}, '
                        code[pc] = prefix+f'#{k}'
            store = re.match(r'str ([wx])(\d+), ', text)
            if store and int(store[2]) in normalized:
                src, producer, bits = normalized[int(store[2])]
                if (store[1] == 'w' and bits >= 32 and
                        not any(src in optimize.effects(code[q])[1] for q in range(producer+4, pc, 4))):
                    code[pc] = re.sub(r'^str w\d+,', f'str w{src},', text)
            ubfx = re.fullmatch(r'ubfx x(\d+), x(\d+), #0, #(\d+)', text)
            if ubfx and widths.get(int(ubfx[2]), 64) <= int(ubfx[3]):
                code[pc] = f'mov x{ubfx[1]}, x{ubfx[2]}'
            if code[pc] != text:
                n += 1
            uses, defs = optimize.effects(text)
            bits = 64
            value = None
            move = re.fullmatch(r'mov ([wx])(\d+), (?:[wx](\d+)|#(0x[0-9a-f]+|\d+))', code[pc])
            if move:
                value = constants.get(int(move[3])) if move[3] else int(move[4], 0)
                bits = widths.get(int(move[3]), 64) if move[3] else value.bit_length()
                if move[1] == 'w':
                    bits = min(bits, 32)
            if ubfx:
                bits = int(ubfx[3])
            if op.startswith('cset'):
                bits = 1
            if re.match(r'\S+ w\d+', text) and not op.startswith(('str', 'cmp')):
                bits = min(bits, 32)
            if op == 'ldrb':
                bits = 8
            bitwise = re.fullmatch(r'(orr|and|eor) x\d+, x(\d+), x(\d+)', text)
            if bitwise:
                bits = max(widths.get(int(bitwise[2]), 64), widths.get(int(bitwise[3]), 64))
            for reg in defs-{32}:
                constants.pop(reg, None)
                widths[reg] = bits
                normalized.pop(reg, None)
            if move and value is not None:
                constants[int(move[2])] = value
            if ubfx:
                normalized[int(ubfx[1])] = (int(ubfx[2]), pc, int(ubfx[3]))
    return n


def immediates():
    with parity.raw_at(parity.RAW):
        m, original, fs = instrument.load_generated('gap-flags')
    code = dict(original)
    for _ in range(3):
        print('immediate/width rewrites', immediate_operands(code, fs))
        cleanup(code, fs, True)
        optimize.branch_layout(code)
    emit('immediates', code, original, m, fs)


def build_m1():
    m, original, fs = instrument.load_generated('shape-all-postopt')
    code = dict(original)
    cleanup(code, fs, True)
    emit('routing', code, original, m, fs)
    # Apply the identical matched newline substitution to the original coordinates
    # before routing: routing can otherwise remove words in the matched pattern.
    code = dict(original)
    newline(code)
    cleanup(code, fs, True)
    emit('newline', code, original, m, fs)


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('action', choices=['m1', 'addresses', 'flags', 'immediates'])
    a = p.parse_args()
    {'m1': build_m1, 'addresses': addresses, 'flags': flags, 'immediates': immediates}[a.action]()
