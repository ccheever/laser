#!/usr/bin/env python3
"""Count dynamic basic-block visits for a generated scalar experimental image.

An instrument-only stack cell retains the counter pointer, including across S1
which uses x6 as scratch. Probes save x7/x8 and preserve flags. Their instructions
are excluded from counts; instrumented images are never used for timing.
@ref LLP 0002.003#35-where-the-speed-comes-from-and-the-bars — count the work independently of time.
"""
import argparse
import json
import re
import struct

import image


def object_text(path):
    data = path.read_bytes()
    assert struct.unpack_from('<I', data)[0] == 0xfeedfacf
    pos = 32
    for _ in range(struct.unpack_from('<I', data, 16)[0]):
        kind, size = struct.unpack_from('<II', data, pos)
        if kind == 0x19:
            for j in range(struct.unpack_from('<I', data, pos+64)[0]):
                sec = pos+72+80*j
                if data[sec:sec+16].rstrip(b'\0') == b'__text':
                    length, offset = struct.unpack_from('<QI', data, sec+40)
                    return data[offset:offset+length]
        pos += size
    raise ValueError('missing text')


def relative_target(word, pc):
    def signed(value, bits):
        return value-(1 << bits) if value & (1 << (bits-1)) else value
    if word & 0x7c000000 == 0x14000000:
        return pc+4*signed(word & 0x3ffffff, 26)
    if word & 0xff000010 == 0x54000000 or word & 0x7e000000 == 0x34000000:
        return pc+4*signed((word >> 5) & 0x7ffff, 19)
    if word & 0x7e000000 == 0x36000000:
        return pc+4*signed((word >> 5) & 0x3fff, 14)
    if word & 0x9f000000 == 0x10000000:
        return pc+signed(((word >> 29) & 3) | (((word >> 5) & 0x7ffff) << 2), 21)
    return None


def load_generated(mode):
    obj = image.RAW / f'{mode}-count-source.o'
    image.run(['clang', '-c', str(image.RAW / f'{mode}.s'), '-o', str(obj)])
    data = object_text(obj)
    symbols = {}
    for line in image.run(['nm', '-n', str(obj)]).splitlines():
        m = re.match(r'([0-9a-f]+) \S (\S+)', line)
        if m:
            symbols[m[2]] = int(m[1], 16)
    end = symbols['_experiment_code_end']
    primitive = symbols.get('_ident_step_image')
    code = {}
    dis = image.run(['xcrun', 'llvm-objdump', '--macho', '--disassemble', '--no-show-raw-insn', str(obj)])
    for line in dis.splitlines():
        m = re.match(r'\s*([0-9a-f]+):\s+(.*)', line)
        if not m:
            continue
        offset = int(m[1], 16)
        if offset >= end and not (primitive is not None and primitive <= offset < len(data)):
            continue
        pc, text = int(m[1], 16), re.sub(r'\s+', ' ', m[2]).strip()
        word = struct.unpack_from('<I', data, pc)[0]
        t = relative_target(word, pc)
        if t is not None:
            if image.mnemonic(text) == 'adr':
                text = f'adr x{word & 31}, #{t-pc}'
            elif ',' in text:
                text = text.rsplit(',', 1)[0]+f', 0x{t:x}'
            else:
                text = text.split()[0]+f' 0x{t:x}'
        code[pc] = text
    assert len(code) == end//4 + ((len(data)-primitive)//4 if primitive is not None else 0)
    fs = sorted([dict(name=name[4:], start=off) for name, off in symbols.items() if name.startswith('_ir_')], key=lambda f: f['start'])
    for i, f in enumerate(fs):
        f['end'] = fs[i+1]['start'] if i+1 < len(fs) else end
    if primitive is not None:
        fs.append(dict(name='ident_step', start=primitive, end=len(data)))
    metadata = dict(codeWords=end//4, words=[f'0x{w:08x}' for w in struct.unpack(f'<{len(data)//4}I', data)])
    return metadata, code, fs


def count_image(mode):
    metadata, code, fs = load_generated(mode)
    end = metadata['codeWords']*4
    bs = image.blocks(code, fs)
    leaders = {b[0]: i for i, b in enumerate(bs)}
    # The S1 primitive uses x6 as source scratch. Keep the counter descriptor
    # in an instrument-only stack cell, outside all original register state.
    root = next(f for f in fs if f['name'] == 'lex_spans')
    out = ['.text', '.p2align 2', '.globl _experiment_image', '_experiment_image:',
           'sub sp, sp, #16', 'str x7, [sp]']
    for pc, text in code.items():
        out.append(f'L{pc:x}:')
        if pc in leaders:
            off = 8*leaders[pc]
            assert off < 32768
            out.extend(['stp x7, x8, [sp, #-16]!', 'ldr x7, [sp, #16]',
                        f'ldr x8, [x7, #{off}]', 'add x8, x8, #1', f'str x8, [x7, #{off}]',
                        'ldp x7, x8, [sp], #16'])
        t = image.target(pc, text)
        if t is not None:
            text = re.sub(r'#-?\d+', f'L{t:x}', text) if image.mnemonic(text) == 'adr' else re.sub(r'0x[0-9a-f]+$', f'L{t:x}', text)
        if image.mnemonic(text) == 'ret' and root['start'] <= pc < root['end']:
            out.append('add sp, sp, #16')
        out.append(text)
    for pc in range(end, len(metadata['words'])*4, 4):
        if pc not in code:
            out.extend([f'L{pc:x}:', f'.long {metadata["words"][pc//4]}'])
    for t in sorted({image.target(pc, text) for pc, text in code.items()
                     if image.mnemonic(text) == 'adr'}):
        if t >= end and t % 4:
            out.append(f'.set L{t:x}, L{t-t%4:x}+{t%4}')
    out.extend(['.globl _experiment_image_end', '_experiment_image_end:'])
    (image.RAW / f'{mode}-count.s').write_text('\n'.join(out)+'\n')
    (image.RAW / f'{mode}-blocks.json').write_text(json.dumps(dict(blocks=bs, code=code, functions=fs), indent=2)+'\n')


def summarize(mode):
    metadata = json.loads((image.RAW / f'{mode}-blocks.json').read_text())
    bs = metadata['blocks']
    weights = {int(a): int(b) for a, b in (line.split() for line in (image.RAW / f'{mode}-counts.txt').read_text().splitlines())}
    total = sum((b-a)//4*weights.get(i, 0) for i, (a, b) in enumerate(bs))
    result = dict(instructions=total, per_byte=total/1451061, per_token=total/259741, functions=[])
    for f in metadata['functions']:
        instructions = sum((b-a)//4*weights.get(i, 0) for i, (a, b) in enumerate(bs) if f['start'] <= a < f['end'])
        entry = next(i for i, (a, _) in enumerate(bs) if a == f['start'])
        calls = weights.get(entry, 0)
        result['functions'].append(dict(function=f['name'], instructions=instructions,
            calls=calls, instructions_per_call=instructions/calls if calls else None,
            code_words=(f['end']-f['start'])//4))
    print(json.dumps(result, indent=2))
    (image.RAW / f'{mode}-dynamic.json').write_text(json.dumps(result, indent=2)+'\n')


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('mode')
    p.add_argument('--summarize', action='store_true')
    args = p.parse_args()
    summarize(args.mode) if args.summarize else count_image(args.mode)
