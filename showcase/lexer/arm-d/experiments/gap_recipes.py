#!/usr/bin/env python3
"""Unverified copy-routing ablation on the already promoted all-postopt image.

@ref LLP 0002.003#118-s4-the-route — measure an additional recipe before assigning proof hours.
No allocator, frozen IR, or accepted image is modified.
"""
import re

import image
import instrument
import optimize


def route(code, fs):
    changes = 0
    protected = {6, 18, 29, 30}
    for start, end in image.blocks(code, fs):
        values = {r: ('entry', start, r) for r in range(31)}
        for pc in range(start, end, 4):
            text = code[pc]
            if not text:
                continue
            original = text
            op = image.mnemonic(text)
            if op == 'bl':
                values = {r: ('call', pc, r) for r in range(31)}
                continue
            if re.fullmatch(r'lsr x\d+, x\d+, #0', text):
                text = re.sub(r'^lsr', 'mov', text).removesuffix(', #0')
                op = 'mov'
            uses, defs = optimize.effects(text)
            # Substitute uses, including memory operands, store values and CBZ.
            # The earlier prototype intentionally skips those positions.
            def alias(match):
                r = int(match[2])
                if r in protected or r not in uses:
                    return match[0]
                available = [q for q in values if q not in protected and values[q] == values[r]]
                q = min(available, key=lambda q: (q in (0, 1, 2, 16, 17), q))
                return match[1]+str(q)
            first = re.match(r'\S+ [wx](\d+)', text)
            if first and int(first[1]) in defs:
                text = text[:first.end()] + re.sub(r'\b([wx])(\d+)\b', alias, text[first.end():])
            else:
                text = re.sub(r'\b([wx])(\d+)\b', alias, text)
            move = re.fullmatch(r'mov x(\d+), x(\d+)', text)
            if move:
                dst, src = map(int, move.groups())
                value = values[src]
                if values[dst] == value:
                    text = ''
                values[dst] = value
            else:
                for dst in defs - {32}:
                    values[dst] = ('definition', pc, dst)
            if text != original:
                code[pc] = text
                changes += 1
    return changes


def build():
    manifest, original, fs = instrument.load_generated('shape-all-postopt')
    code = dict(original)
    for _ in range(8):
        if route(code, fs) + optimize.dead(code) == 0:
            break
    image.emit(manifest, original, fs, 'gap-copies',
               {pc: ([text] if text else []) for pc, text in code.items() if text != original[pc]})
    print('copy-routing original words', len(original), 'remaining', sum(bool(t) for t in code.values()))
    # Independently substitute the root's byte-wise newline loop. This is a
    # measurement of fused test/branch/address recipes, not an adopted kernel.
    # Check the complete original slice so a different image is never patched.
    start = next(pc for pc, text in original.items() if text == 'cmp x13, x9'
                 and original.get(pc+4) == 'cset x0, lo')
    end = start + 100
    expected = [
        'cmp x13, x9', 'cset x0, lo', 'mov x3, x0', 'mov x0, x13',
        'mov x4, x0', 'cmp x4, x9', 'cset x0, lo', f'cbz x0, 0x{start+72:x}',
        'lsr x0, x13, #0', 'ldr x1, [x6, #0x4b60]', 'add x0, x1, x0',
        'ldrb w0, [x0]', 'mov x3, x0', 'cmp x3, #0xa', 'cset x0, eq',
        'mov x1, #0x1', 'eor x0, x0, x1', 'mov x3, x0', 'mov x0, x3',
        f'cbz x0, 0x{end:x}', 'mov x0, x13', 'mov x4, x0', 'add x0, x4, #0x1',
        'mov x13, x0', f'b 0x{start:x}']
    assert [original[pc] for pc in range(start, end, 4)] == expected
    live, _ = optimize.liveness(original)
    # x0-x4 and flags must be dead at this boundary. The surviving values
    # x6/x9/x13 etc. are retained by the replacement; no hidden result is used.
    assert not ({0, 1, 2, 3, 4, 32} & live[end]), live[end]
    changes = {pc: [] for pc in range(start, end, 4)}
    changes[start] = ['cmp x13, x9', f'b.hs 0x{end:x}',
                      'ldr x1, [x6, #0x4b60]', 'ldrb w0, [x1, x13]',
                      'cmp x0, #10', f'b.eq 0x{end:x}',
                      'add x13, x13, #1', f'b 0x{start:x}']
    image.emit(manifest, original, fs, 'gap-newline', changes)
    print('newline-loop ablation emitted')


if __name__ == '__main__':
    build()
