#!/usr/bin/env python3
"""Unverified, opt-in image rewrites. All generated bulk output goes in raw/.

@ref LLP 0002.003#115-for-ccheever — measure candidates before paying for proofs.
"""
import argparse
import bisect
import collections
import json
import pathlib
import re
import subprocess

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[3]
RAW = HERE / 'raw'
ALLOC = ROOT / 'validator/Validator/Lower/FragmentV1Alloc'


def run(args):
    return subprocess.run(args, check=True, capture_output=True, text=True).stdout


def frames():
    result = {}
    for path in sorted((ALLOC / 'Frames').glob('F*.lean')):
        s = path.read_text()
        name, offset, size = re.search(r'function := "(.*?)", offset := (\d+), bytes := (\d+)', s).groups()
        homes = []
        for line in s.splitlines():
            if not line.strip().startswith('Home.mk'):
                continue
            hname = re.search(r'Home.mk "(.*?)"', line).group(1)
            off, indirect, reg = re.search(r'\) (\d+) (true|false) (none|\(some \d+\))', line).groups()
            width = 1 if '.bool)' in line or '.w8)' in line else 2 if '.w16)' in line else 4 if '.w32)' in line else 8
            homes.append(dict(name=hname, offset=int(offset)+int(off), width=width,
                              indirect=indirect == 'true', reg=int(re.search(r'\d+', reg).group()) if reg != 'none' else None))
        result[name] = dict(name=name, frame=int(offset), bytes=int(size), homes=homes,
                            link=int(offset)+int(re.search(r'savedLink := (\d+)', s).group(1)),
                            results=[int(offset)+int(x) for x in re.search(r'results := \[(.*?)\]', s).group(1).split(',') if x.strip()])
    return result


def mnemonic(text):
    return text.split()[0] if text else ''


def target(pc, text):
    op = mnemonic(text)
    if op in ('b', 'bl', 'cbz', 'cbnz', 'tbz', 'tbnz') or op.startswith('b.'):
        m = re.search(r'0x([0-9a-f]+)\s*$', text)
        return int(m[1], 16) if m else None
    if op == 'adr':
        return pc + int(re.search(r'#(-?\d+)', text).group(1))
    return None


def load_image():
    RAW.mkdir(exist_ok=True)
    manifest = json.loads((HERE.parent / 'image/lexer-image.json').read_text())
    words = manifest['words']
    src = '.text\n.p2align 2\n.globl _experiment_image\n_experiment_image:\n'
    src += ''.join(f'.long {w}\n' for w in words)
    src += '.globl _experiment_image_end\n_experiment_image_end:\n'
    (RAW / 'decode-original.s').write_text(src)
    run(['clang', '-c', str(RAW / 'decode-original.s'), '-o', str(RAW / 'decode-original.o')])
    dis = run(['xcrun', 'llvm-objdump', '--macho', '--disassemble', '--no-show-raw-insn', str(RAW / 'decode-original.o')])
    (RAW / 'baseline.dis').write_text(dis)
    code = {}
    for line in dis.splitlines():
        m = re.match(r'\s*([0-9a-f]+):\s+(.*)', line)
        if m and int(m[1], 16) < manifest['codeWords']*4:
            code[int(m[1], 16)] = re.sub(r'\s+', ' ', m[2]).strip()
    assert len(code) == manifest['codeWords']
    fs = frames()
    by_link = {f['link']: f for f in fs.values()}
    for pc, text in code.items():
        m = re.fullmatch(r'str x30, \[x6, #(0x[0-9a-f]+)\]', text)
        if m:
            f = by_link[int(m[1], 16)]
            f['start'] = 0 if f['name'] == 'lex_spans' else pc
    fs = sorted(fs.values(), key=lambda f: f['start'])
    for i, f in enumerate(fs):
        f['end'] = fs[i+1]['start'] if i+1 < len(fs) else len(code)*4
        z = f['start']
        while code[z] != 'mov x0, #0x0':
            z += 4
        finish = z+4
        while code[finish].startswith('str x0, [x6,'):
            finish += 4
        f['zero_start'], f['zero_end'] = z, finish
    return manifest, code, fs


def blocks(code, fs):
    leaders = {f['start'] for f in fs}
    for pc, text in code.items():
        op = mnemonic(text)
        t = target(pc, text)
        if t is not None and op != 'adr':
            leaders.add(t)
        if op in ('b', 'bl', 'ret', 'cbz', 'cbnz', 'tbz', 'tbnz') or op.startswith('b.'):
            if pc+4 in code:
                leaders.add(pc+4)
    leaders = sorted(leaders)
    return [(start, min(leaders[i+1] if i+1 < len(leaders) else max(code)+4,
                        next(f['end'] for f in fs if f['start'] <= start < f['end'])))
            for i, start in enumerate(leaders)]


def emit(manifest, code, fs, mode, changes):
    out = ['.text', '.p2align 2', '.globl _experiment_image', '_experiment_image:']
    labels = {f['start']: f['name'] for f in fs}
    bs = blocks(code, fs)
    counters = {b[0]: i for i, b in enumerate(bs)} if mode == 'count' else {}
    for pc, text in code.items():
        out.append(f'L{pc:x}:')
        if pc in labels:
            out.extend([f'.globl _ir_{labels[pc]}', f'_ir_{labels[pc]}:'])
        if pc in counters:
            off = 8*counters[pc]
            assert off < 32768
            out.extend([f'ldr x8, [x7, #{off}]', 'add x8, x8, #1', f'str x8, [x7, #{off}]'])
        for line in changes.get(pc, [text]):
            t = target(pc, line)
            if t is not None:
                if mnemonic(line) == 'adr':
                    line = re.sub(r'#-?\d+', f'L{t:x}', line)
                else:
                    line = re.sub(r'0x[0-9a-f]+\s*$', f'L{t:x}', line)
            out.append(line)
    out.extend(['.globl _experiment_code_end', '_experiment_code_end:'])
    # Shape experiments may add byte-aligned pools after the 309-byte pool.
    for t in sorted({target(pc, text) for pc, text in code.items()
                     if mnemonic(text) == 'adr'}):
        if t >= 4*manifest['codeWords'] and t % 4:
            out.append(f'.set L{t:x}, L{t-t%4:x}+{t%4}')
    for i in range(manifest['codeWords'], len(manifest['words'])):
        out.extend([f'L{4*i:x}:', f'.long {manifest["words"][i]}'])
    out.extend(['.globl _experiment_image_end', '_experiment_image_end:'])
    path = RAW / f'{mode}.s'
    path.write_text('\n'.join(out)+'\n')
    (RAW / 'functions.json').write_text(json.dumps(fs, indent=2)+'\n')
    (RAW / 'blocks.json').write_text(json.dumps(bs)+'\n')
    return path


def private_memory(text):
    m = re.fullmatch(r'(ldr[b h]?|str[b h]?) ([xw]\d+), \[x6(?:, #(0x[0-9a-f]+|\d+))?\]', text)
    if not m:
        return None
    op, reg, off = m.groups()
    size = 1 if op.endswith('b') else 2 if op.endswith('h') else 4 if reg[0] == 'w' else 8
    return op.startswith('ldr'), int(reg[1:]), int(off or '0', 0), size


def stats(manifest, code, fs):
    result = []
    for f in fs:
        counts = collections.Counter()
        for pc in range(f['start'], f['end'], 4):
            counts[classify(pc, code[pc], f)] += 1
        result.append(dict(function=f['name'], start=f['start'], end=f['end'], **counts))
    return result


def classify(pc, text, f):
    op = mnemonic(text)
    if f['zero_start'] <= pc < f['zero_end']:
        return 'zero_homes'
    if op in ('bl', 'ret') or (private_memory(text) and private_memory(text)[1] in list(range(9, 16))+list(range(19, 31))):
        return 'call_register_slots'
    if private_memory(text):
        return 'private_memory'
    if op.startswith(('ldr', 'str')):
        return 'other_memory'
    if op in ('mov', 'movk', 'movz', 'movn') and '#' in text:
        return 'constants'
    if op.startswith('b') or op.startswith(('cb', 'tb')):
        return 'branches'
    if op == 'mov':
        return 'moves'
    return 'compute'


def nozero(code, fs, changes):
    for f in fs:
        for pc in range(f['zero_start'], f['zero_end'], 4):
            changes[pc] = []


def widehomes(code, fs, changes):
    homes = {h['offset'] for f in fs for h in f['homes'] if not h['indirect']}
    for pc, text in code.items():
        # Narrow homes above their immediate range cost an address materialization.
        m = re.fullmatch(r'mov x17, #(0x[0-9a-f]+)', text)
        if m and code.get(pc+4) == 'add x17, x6, x17':
            access = re.fullmatch(r'(ldr[bh]?|str[bh]?) [xw](\d+), \[x17\]', code.get(pc+8, ''))
            if access and int(m[1], 16) in homes:
                changes[pc] = [f'{"ldr" if access[1].startswith("ldr") else "str"} x{access[2]}, [x6, #{m[1]}]']
                changes[pc+4] = changes[pc+8] = []
        pm = private_memory(text)
        if pm and pm[2] in homes and pm[3] < 8:
            load, reg, off, _ = pm
            changes[pc] = [f'{"ldr" if load else "str"} x{reg}, [x6, #{off}]']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=['baseline', 'count', 'nozero', 'widehomes', 'nozero-wide'])
    args = parser.parse_args()
    manifest, code, fs = load_image()
    changes = {}
    if args.mode in ('nozero', 'nozero-wide'):
        nozero(code, fs, changes)
    if args.mode in ('widehomes', 'nozero-wide'):
        widehomes(code, fs, changes)
    path = emit(manifest, code, fs, args.mode, changes)
    summary = dict(mode=args.mode, changed_words=len(changes), functions=stats(manifest, code, fs))
    (RAW / f'{args.mode}-static.json').write_text(json.dumps(summary, indent=2)+'\n')
    print(path)


if __name__ == '__main__':
    main()
