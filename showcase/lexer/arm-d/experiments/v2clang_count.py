#!/usr/bin/env python3
"""GAP block probes extended to clang halfword jump tables.

Copied from gap_count.instrument, preserving its weights, red-zone saves,
NZCV saves and branch trampolines. The original ordinary assembly is untouched.
@ref LLP 0002.003#36-benchmark-discipline — never time counter instrumentation.
"""
import json
import re
from gap_count import instruction


def instrument_c(name, raw):
    RAW = raw
    lines = (RAW / f'gap-{name}.s').read_text().splitlines()
    functions, instructions, pending = [], [], []
    current, loc, sites = None, None, []
    # Only actual branch/function targets split blocks. Debug/LOH labels are
    # deliberately not split: a probe between a LOH pair would invalidate it.
    targets = set()
    for line in lines:
        text = instruction(line)
        if text:
            op, *rest = text.split(None, 1)
            if op in ('b', 'bl', 'cbz', 'cbnz', 'tbz', 'tbnz') or op.startswith('b.'):
                targets.add(rest[0].rsplit(',', 1)[-1].strip())
    for i, line in enumerate(lines):
        text = line.split(';', 1)[0].strip()
        if re.match(r'^_[\w.]+:$', text):
            current = text[:-1]
            functions.append(current)
            pending.append(current)
        elif re.match(r'^[\w.]+:$', text):
            pending.append(text[:-1])
        if text.startswith('.loc'):
            m = re.match(r'\.loc\s+(\d+)\s+(\d+)\s+(\d+)', text)
            if m:
                loc = [int(x) for x in m.groups()]
                sites = [(a, int(b)) for a, b in re.findall(r'([-\w.]+\.c):(\d+):\d+', line)]
        ins = instruction(line)
        if current and ins:
            instructions.append(dict(line=i, function=current, text=ins,
                                     labels=pending, loc=loc, sites=sites))
            pending = []
        if text == '.cfi_endproc':
            current, pending, loc, sites = None, [], None, []
    blocks, prev = [], None
    for ins in instructions:
        op = prev['text'].split()[0] if prev else ''
        terminal = op in ('b', 'bl', 'blr', 'br', 'ret', 'cbz', 'cbnz', 'tbz', 'tbnz') or op.startswith('b.')
        if (prev is None or ins['function'] != prev['function'] or terminal
                or targets.intersection(ins['labels']) or any(l.startswith('LBB') for l in ins['labels'])):
            blocks.append(dict(id=len(blocks), function=ins['function'], instructions=[]))
        blocks[-1]['instructions'].append(ins)
        prev = ins
    assert len(blocks)*8 < 32768, len(blocks)
    starts = {b['instructions'][0]['line']: b['id'] for b in blocks}
    replacements = {}
    for j, ins in enumerate(instructions[:-1]):
        if re.match(r'adr\s+x\d+, LBB', ins['text']):
            load = instructions[j+1]
            assert re.match(r'ldr[bh]\s+w\d+, \[x\d+, x\d+(?:, lsl #1)?\]', load['text']), load
            replacements[load['line']] = re.sub(r'^ldr[bh]', 'ldr', load['text']).replace(', lsl #1', '').replace(']', ', lsl #2]')
    jump_entries = sum(bool(re.match(r'\s*\.(?:byte|short)\s+\(LBB', l)) for l in lines)
    assert bool(replacements) == bool(jump_entries)
    out = []
    for i, line in enumerate(lines):
        if i in starts:
            offset = 8*starts[i]
            # Darwin leaf code may use the 128-byte red zone. Place saves
            # below it; preserve both scratch registers, NZCV and original SP.
            out += ['sub sp, sp, #160', 'stp x16, x17, [sp]', 'mrs x16, nzcv',
                    'str x16, [sp, #16]', 'adrp x16, _gap_counts@PAGE',
                    'add x16, x16, _gap_counts@PAGEOFF', f'ldr x17, [x16, #{offset}]',
                    'add x17, x17, #1', f'str x17, [x16, #{offset}]',
                    'ldr x16, [sp, #16]', 'msr nzcv, x16', 'ldp x16, x17, [sp]',
                    'add sp, sp, #160']
        # Probes expand branch distances beyond clang's byte jump table.
        # Widen entries/load together; this preserves one original instruction.
        line = replacements.get(i, line)
        if re.match(r'\s*\.(?:byte|short)\s+\(LBB', line):
            line = re.sub(r'\.(byte|short)', '.long', line, count=1)
        m = re.match(r'\s*(tbz|tbnz)\s+(.*),\s*(LBB\w+)', line)
        if m:
            inverse = 'tbnz' if m[1] == 'tbz' else 'tbz'
            # Only instrumented distance is enlarged; retain the original
            # single branch's weight, excluding this trampoline's words.
            line = f'{inverse} {m[2]}, LGAP_skip_{i}\nb {m[3]}\nLGAP_skip_{i}:'
        out.append(line)
    out += [f'.zerofill __DATA,__bss,_gap_counts,{len(blocks)*8},3', '.globl _gap_counts']
    (RAW / f'gap-{name}-count.s').write_text('\n'.join(out)+'\n')
    (RAW / f'gap-{name}-blocks.json').write_text(json.dumps(blocks, indent=2)+'\n')
    print(name, len(instructions), 'instructions', len(blocks), 'blocks', len(functions), 'functions')
    return len(blocks)

