#!/usr/bin/env python3
"""Small unverified machine prototypes, deliberately outside the Lean compiler.

@ref LLP 0002.003#115-for-ccheever — isolate performance experiments from proved defaults.
"""
import collections
import re

import image

ALL = set(range(31)) | {32}
HOME_REGS = set(range(9, 16)) | set(range(19, 29))


def registers(text):
    return {int(r) for r in re.findall(r'\b[wx](\d+)\b', text)}


def effects(text):
    if not text:
        return set(), set()
    op = image.mnemonic(text)
    rs = registers(text)
    if op == 'bl':
        return {6}, ALL-{6, 18}
    if op == 'b':
        return set(), set()
    if op.startswith('b.'):
        return {32}, set()
    if op.startswith(('cb', 'tb')):
        return rs, set()
    if op == 'ret':
        return {30}, set()
    if op.startswith('str'):
        return rs, set()
    if op in ('cmp', 'tst', 'cmn'):
        return rs, {32}
    first = re.match(r'\S+ [wx](\d+)', text)
    if first:
        dst = int(first[1])
        if op == 'movk':
            return rs, {dst}
        uses = registers(text[first.end():])
        if op.startswith(('cset', 'csel', 'csinc', 'csinv', 'csneg')):
            uses.add(32)
        return uses, {dst} | ({32} if op in ('adds', 'subs', 'ands') else set())
    raise ValueError(f'unhandled instruction: {text}')


def successors(pc, text, code):
    if not text:
        return [pc+4] if pc+4 in code else []
    op = image.mnemonic(text)
    if op == 'ret':
        return []
    if op == 'b':
        return [image.target(pc, text)]
    if op.startswith(('cb', 'tb', 'b.')):
        return [pc+4, image.target(pc, text)]
    return [pc+4] if pc+4 in code else []


def liveness(code):
    live = {pc: set() for pc in code}
    eff = {pc: effects(text) for pc, text in code.items()}
    succ = {pc: successors(pc, text, code) for pc, text in code.items()}
    ret = {0, 1, 2, 6, 30} | set(range(19, 29))
    changed = True
    while changed:
        changed = False
        for pc in reversed(code):
            out = set().union(*(live.get(s, set()) for s in succ[pc])) if succ[pc] else ret
            uses, defs = eff[pc]
            before = uses | (out-defs)
            if before != live[pc]:
                live[pc] = before
                changed = True
    return live, succ


def calls(code, fs, live_only=True):
    live, _ = liveness(code)
    clobbers, callees = {}, {}
    by_start = {f['start']: f for f in fs}
    for f in fs:
        clobbers[f['name']] = set()
        callees[f['name']] = set()
        for pc in range(f['start'], f['end'], 4):
            text = code[pc]
            if text and image.mnemonic(text) == 'bl':
                callees[f['name']].add(by_start[image.target(pc, text)]['name'])
            else:
                clobbers[f['name']].update(effects(text)[1])
    for _ in fs:
        for f in fs:
            for c in callees[f['name']]:
                clobbers[f['name']].update(clobbers[c])
    removed = 0
    for f in fs:
        assigned = [h for h in f['homes'] if h['reg'] is not None]
        n = len(assigned)
        saves = [f'str x{h["reg"]}, [x6, #0x{h["offset"]:x}]' for h in assigned]
        loads = [f'ldr x{h["reg"]}, [x6, #0x{h["offset"]:x}]' for h in assigned]
        for pc in range(f['start'], f['end'], 4):
            if [code.get(pc+4*j) for j in range(n)] != saves:
                continue
            call = pc+4*n
            while image.mnemonic(code[call]) != 'bl':
                call += 4
            assert code[call] and image.mnemonic(code[call]) == 'bl'
            assert [code.get(call+4+4*j) for j in range(n)] == loads
            callee = by_start[image.target(call, code[call])]['name']
            needed = live[call+4+4*n]
            for j, h in enumerate(assigned):
                if h['reg'] not in clobbers[callee] or (live_only and h['reg'] not in needed):
                    code[pc+4*j] = code[call+4+4*j] = ''
                    removed += 2
        if not callees[f['name']] and f['name'] != 'lex_spans':
            for pc in range(f['start'], f['end'], 4):
                if code[pc] in (f'str x30, [x6, #0x{f["link"]:x}]', f'ldr x30, [x6, #0x{f["link"]:x}]'):
                    code[pc] = ''
                    removed += 1
    return removed


def dead(code):
    live, succ = liveness(code)
    changed = 0
    for pc, text in list(code.items()):
        if not text:
            continue
        op = image.mnemonic(text)
        if op.startswith(('str', 'b', 'cb', 'tb')) or op == 'ret':
            continue
        _, defs = effects(text)
        out = set().union(*(live.get(s, set()) for s in succ[pc])) if succ[pc] else ALL
        if defs and not defs & out:
            code[pc] = ''
            changed += 1
    return changed


def forward(code, fs):
    serial = 0
    changed = 0
    for start, end in image.blocks(code, fs):
        values = {r: ('initial', start, r) for r in range(31)}
        memory = {}
        pending = {}
        for pc in range(start, end, 4):
            text = code[pc]
            if not text:
                continue
            original = text
            op = image.mnemonic(text)
            if op == 'bl':
                values = {r: ('call', pc, r) for r in range(31)}
                memory.clear()
                pending.clear()
                continue
            # Propagate register copies and constants within a straight-line block.
            move = re.fullmatch(r'mov ([xw])(\d+), (?:[xw](\d+)|#(0x[0-9a-f]+|\d+))', text)
            if move:
                width, dst, src, const = move.groups()
                dst = int(dst)
                val = values[int(src)] if src else ('constant', int(const, 0))
                if width == 'w' and val[0] == 'constant':
                    val = ('constant', val[1] & 0xffffffff)
                if values[dst] == val:
                    code[pc] = ''
                    changed += 1
                values[dst] = val
                continue
            # After promotion, use the surviving value directly rather than
            # copying it through x0/x1 for every generated expression recipe.
            def alias(m):
                width, reg = m[1], int(m[2])
                if reg in (6, 16, 17, 18, 29, 30):
                    return m[0]
                matches = [r for r in values if values[r] == values[reg]]
                preferred = sorted(matches, key=lambda r: (r in (0, 1, 2), r))
                return width+str(preferred[0]) if preferred else m[0]
            if op in ('cmp', 'cmn', 'tst'):
                text = op+' '+re.sub(r'\b([xw])(\d+)\b', alias, text.split(' ', 1)[1])
            elif op not in ('bl', 'b', 'ret', 'cbz', 'cbnz') and not op.startswith(('b.', 'tb', 'str', 'ldr')) and ',' in text:
                prefix, args = text.split(',', 1)
                text = prefix+','+re.sub(r'\b([xw])(\d+)\b', alias, args)
            branch = re.fullmatch(r'(cbz|cbnz) x(\d+), (0x[0-9a-f]+)', text)
            if branch and values[int(branch[2])][0] == 'constant':
                taken = (values[int(branch[2])][1] == 0) == (branch[1] == 'cbz')
                code[pc] = f'b {branch[3]}' if taken else ''
                changed += 1
                continue
            pm = image.private_memory(text)
            if pm:
                load, reg, off, size = pm
                key = off, size
                if load:
                    pending.pop(key, None)
                    val = memory.get(key)
                    match = next((r for r in values if values[r] == val), None) if val is not None else None
                    if match is not None:
                        if values[reg] == val:
                            code[pc] = ''
                        else:
                            code[pc] = f'mov x{reg}, x{match}' if size == 8 else f'ubfx x{reg}, x{match}, #0, #{8*size}'
                        changed += 1
                        values[reg] = val
                    elif val is not None and val[0] == 'constant' and val[1] < 65536:
                        code[pc] = f'mov x{reg}, #{val[1]}'
                        values[reg] = val
                        changed += 1
                    else:
                        values[reg] = ('load', pc)
                        memory[key] = values[reg]
                else:
                    if key in pending:
                        code[pending[key]] = ''
                        changed += 1
                    pending[key] = pc
                    for old in list(memory):
                        if old[0] < off+size and off < old[0]+old[1]:
                            del memory[old]
                    val = values[reg]
                    if size < 8:
                        val = ('constant', val[1] & ((1 << (8*size))-1)) if val[0] == 'constant' else ('truncated', val, size)
                    memory[key] = val
                continue
            if op.startswith(('ldr', 'str')):
                # Unknown addresses may alias address-taken scalar homes.
                pending.clear()
                if op.startswith('str'):
                    memory.clear()
            arith = re.fullmatch(r'(add|sub|mul|and|orr|eor) x(\d+), x(\d+), x(\d+)', text)
            if arith:
                operation, dst, lhs, rhs = arith.groups()
                right = values[int(rhs)]
                if right[0] == 'constant':
                    k = right[1]
                    if operation in ('add', 'sub') and k <= 4095:
                        text = f'{operation} x{dst}, x{lhs}, #{k}'
                    if operation == 'mul' and k and (k & (k-1)) == 0:
                        text = f'lsl x{dst}, x{lhs}, #{k.bit_length()-1}'
            cmp = re.fullmatch(r'cmp x(\d+), x(\d+)', text)
            if cmp and values[int(cmp[2])][0] == 'constant' and values[int(cmp[2])][1] <= 4095:
                text = f'cmp x{cmp[1]}, #{values[int(cmp[2])][1]}'
            if text != original:
                code[pc] = text
                changed += 1
            _, defs = effects(text)
            for r in defs:
                if r < 31:
                    serial += 1
                    values[r] = ('computed', serial)
    return changed


def branch_layout(code):
    changed = 0
    for pc, text in list(code.items()):
        if not text:
            continue
        op = image.mnemonic(text)
        if op == 'b' or op.startswith(('b.', 'cb', 'tb')):
            t = image.target(pc, text)
            seen = set()
            while t not in seen:
                seen.add(t)
                while t in code and not code[t]:
                    t += 4
                if t in code and code[t].startswith('b '):
                    t = image.target(t, code[t])
                else:
                    break
            if t != image.target(pc, text):
                code[pc] = re.sub(r'0x[0-9a-f]+$', f'0x{t:x}', text)
                changed += 1
            nextpc = pc+4
            while nextpc in code and not code[nextpc]:
                nextpc += 4
            if t == nextpc:
                code[pc] = ''
                changed += 1
    return changed


def prototype(mode, base, fs):
    code = dict(base)
    changes = {}
    if mode in ('calls', 'leaf-calls'):
        calls(code, fs, mode == 'calls')
    if mode in ('cache', 'combined'):
        image.widehomes(base, fs, changes)
        if mode == 'combined':
            image.nozero(base, fs, changes)
        for pc, lines in changes.items():
            assert len(lines) <= 1
            code[pc] = lines[0] if lines else ''
        if mode == 'combined':
            calls(code, fs)
        for _ in range(6):
            forward(code, fs)
            dead(code)
            branch_layout(code)
    if mode == 'branches':
        for _ in range(3):
            branch_layout(code)
    return {pc: ([text] if text else []) for pc, text in code.items() if text != base[pc]}


if __name__ == '__main__':
    import argparse
    import json
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=['calls', 'leaf-calls', 'cache', 'combined', 'branches'])
    args = parser.parse_args()
    m, code, fs = image.load_image()
    changes = prototype(args.mode, code, fs)
    print(image.emit(m, code, fs, args.mode, changes))
    (image.RAW / f'{args.mode}-static.json').write_text(json.dumps(dict(mode=args.mode,
        changed_words=len(changes), remaining_words=sum(len(changes.get(pc, [text])) for pc, text in code.items())), indent=2)+'\n')
