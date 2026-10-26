#!/usr/bin/env python3
"""Unverified hand-NEON classifier with the scalar walker compiled from IR.

@ref LLP 0002.003#118-s4-the-route — exact canonical pool set; no proof claims.
"""
import argparse
import json

import image
import instrument
import optimize
import shape
import vector


def export(inline=False):
    source = (image.HERE / 'ShapeRewrite.lean').read_text()
    assert source.count('def main (args') == 1
    source = source.replace('def main (args', 'def originalShapeMain (args')
    if inline:
        source = source.replace('["emit", "ident_end", "punct"]',
                                '["emit", "ident_end", "punct", "vector_scan"]')
    source += '\n'+(image.HERE / 'VectorWalk.lean').read_text()
    path = image.RAW / 'VectorIR.lean'
    path.write_text(source)
    vector.command(['lake', 'env', 'lean', '--run', path, *(['inline'] if inline else [])], 'ir-export', image.ROOT / 'validator')
    shape.build(['vector-ir']+(['vector-ir-inline'] if inline else []))


def stage(f, cache, blocks):
    assert blocks > 0 and blocks & (blocks-1) == 0
    src = f['frame']+8*len(f['homes'])
    p = vector.home(f, 'p')
    out = [f'mov x16, #{cache}', 'add x16, x6, x16',
           f'ldr x1, [x6, #{p}]', 'lsr x2, x1, #4',
           f'and x3, x2, #{(2**64-1) ^ (blocks-1)}',
           'ldr x4, [x16]', 'cmp x3, x4', 'b.eq VC_hit', 'str x3, [x16]',
           f'ldr x0, [x6, #{src}]', 'add x0, x0, x3, lsl #4',
           f'ldr x1, [x6, #{src+8}]', 'sub x1, x1, #49', 'lsr x1, x1, #4',
           f'add x2, x3, #{blocks}', 'cmp x1, x2', 'csel x1, x1, x2, lo',
           'sub x1, x1, x3', 'add x17, x16, #16',
           *[f'movi v{reg}.16b, #{val}' for reg, val in
             [(16,32),(17,96),(18,123),(19,47),(20,58),(21,95),(22,45),(23,9),(24,34),(25,92),(27,10)]],
           'VC_loop:', 'ldr q0, [x0]', 'add x8, x0, #1', 'ldr q1, [x8]',
           'orr v2.16b, v0.16b, v16.16b', 'cmhi v4.16b, v2.16b, v17.16b',
           'cmhi v2.16b, v18.16b, v2.16b', 'and v2.16b, v2.16b, v4.16b',
           'cmhi v3.16b, v0.16b, v19.16b', 'cmhi v4.16b, v20.16b, v0.16b',
           'and v3.16b, v3.16b, v4.16b',
           'orr v4.16b, v1.16b, v16.16b', 'cmhi v5.16b, v4.16b, v17.16b',
           'cmhi v4.16b, v18.16b, v4.16b', 'and v4.16b, v4.16b, v5.16b',
           'cmeq v5.16b, v0.16b, v22.16b', 'and v5.16b, v5.16b, v4.16b',
           'orr v5.16b, v5.16b, v2.16b', 'orr v5.16b, v5.16b, v3.16b',
           'cmeq v4.16b, v0.16b, v21.16b', 'orr v5.16b, v5.16b, v4.16b',
           'cmeq v4.16b, v0.16b, v16.16b', 'cmeq v6.16b, v0.16b, v23.16b',
           'orr v6.16b, v6.16b, v4.16b',
           'cmeq v4.16b, v0.16b, v24.16b', 'cmeq v7.16b, v0.16b, v25.16b',
           'orr v7.16b, v7.16b, v4.16b', 'cmeq v0.16b, v0.16b, v27.16b']
    for i, reg in enumerate([5,3,6,7,0]):
        out += [f'shrn v26.8b, v{reg}.8h, #4', 'fmov x8, d26', f'str x8, [x17, #{8*i}]']
    out += ['add x0, x0, #16', 'add x17, x17, #40', 'subs x1, x1, #1', 'b.ne VC_loop',
            'VC_hit:', f'ldr x1, [x6, #{p}]', 'lsr x1, x1, #4', f'and x1, x1, #{blocks-1}',
            'mov x2, #40', 'madd x17, x1, x2, x16', 'add x17, x17, #16']
    for i, offset in enumerate(f['results']):
        out += [f'ldr x0, [x17, #{8*i}]', f'str x0, [x6, #{offset}]']
    return out+['ret']


def build(blocks, inline=False):
    variant = 'vector-ir-inline' if inline else 'vector-ir'
    data = json.loads((image.RAW / f'shape-{variant}-base.json').read_text())
    cache = (data['frameBytes']+15)//16*16
    needed = cache+16+40*blocks
    assert needed <= 25904, (needed, 'canonical private-frame budget')
    for pipeline in ['combined', 'postopt']:
        source = f'shape-{variant}-{pipeline}'
        if pipeline == 'combined':
            # calls() filters saves using callee clobbers, while dead() treats
            # BL as clobber-all. At this new boundary the combination deletes
            # a still-live mode load. Retain the compiler's full protocol here.
            m0, original, fs0, _ = shape.load_shape(f'shape-{variant}-base', variant)
            changes = {}
            image.widehomes(original, fs0, changes)
            image.nozero(original, fs0, changes)
            code0 = {pc: changes.get(pc, [text])[0] if changes.get(pc, [text]) else ''
                     for pc, text in original.items()}
            wide = dict(code0)
            optimize.calls(code0, fs0)
            primitive = next(f for f in fs0 if f['name'] == 'vector_class')
            for fn in fs0:
                if any(image.mnemonic(original[pc]) == 'bl' and image.target(pc, original[pc]) == primitive['start']
                       for pc in range(fn['start'], fn['end'], 4)):
                    for pc in range(fn['start'], fn['end'], 4):
                        code0[pc] = wide[pc]
            for _ in range(6):
                optimize.forward(code0, fs0)
                optimize.dead(code0)
                optimize.branch_layout(code0)
            source = f'{variant}-combined-source'
            image.emit(m0, original, fs0, source,
                       {pc: ([text] if text else []) for pc, text in code0.items() if text != original[pc]})
        m, code, positions = instrument.load_generated(source)
        frames = {f['name']: f for f in data['frames']}
        fs = [{**frames[f['name']], **f} for f in positions]
        fn = next(f for f in fs if f['name'] == 'vector_class')
        changes = {fn['start']: stage(fn, cache, blocks)+[code[fn['start']]],
                   0: ['mov x8, #-1', f'str x8, [x6, #{cache}]', code[0]]}
        name = f'{variant}-{pipeline}-{blocks}'
        image.emit(m, code, fs, name, changes)
        shape.build_binary(name, 25904)
        (image.RAW / f'{name}-metadata.json').write_text(json.dumps({
            'compiledFrameBytes': data['frameBytes'], 'cacheOffset': cache,
            'cacheBytes': 16+40*blocks, 'privateBytesUsed': needed, 'canonicalBytes':25904,
            'newPools': False, 'primitive': fn}, indent=2)+'\n')


def check(blocks):
    name = f'vector-ir-combined-{blocks}'
    data = json.loads((image.RAW / f'{name}-metadata.json').read_text())
    fn = data['primitive']
    (image.RAW / 'vector-stage-offsets.h').write_text(
        f'#define SRC_OFFSET {fn["frame"]+8*len(fn["homes"])}\n'
        f'#define P_OFFSET {vector.home(fn, "p")}\n'
        f'#define RESULT_OFFSET {fn["results"][0]}\n'
        f'#define CACHE_OFFSET {data["cacheOffset"]}\n')
    vector.command(['clang', '-O2', '-Wall', '-Wextra', '-Werror', '-I', image.RAW,
                    image.HERE / 'vector_stage_check.c', image.RAW / f'{name}.s',
                    '-o', image.RAW / 'vector-stage-check'], f'stage-{blocks}-build')
    vector.command([image.RAW / 'vector-stage-check'], f'stage-{blocks}-check')


def decode_check(name):
    m, _, _ = instrument.load_generated(name)
    path = image.RAW / 'vector-code-words.txt'
    path.write_text(''.join(str(int(w, 16))+'\n' for w in m['words'][:m['codeWords']]))
    lean = image.RAW / 'VectorDecode.lean'
    lean.write_text('''import Validator.Arm64.Decode
def main (args : List String) : IO Unit := do
  let text ← IO.FS.readFile args.head!
  let mut count := 0
  let mut bad := []
  for line in text.splitOn "\\n" do
    if !line.isEmpty then
      if (Validator.Arm64.decode (BitVec.ofNat 32 line.toNat!)).isNone then
        bad := count :: bad
      count := count + 1
  unless bad.isEmpty do throw (IO.userError s!"unsupported code-word offsets: {repr bad}")
  IO.println s!"{count}/{count} code words decode in the pinned Arm64 model"
''')
    vector.command(['lake', 'env', 'lean', '--run', lean, path], f'decode-{name}', image.ROOT / 'validator')


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('action', choices=['export', 'build', 'check', 'decode'])
    p.add_argument('--blocks', type=int, default=16)
    p.add_argument('--inline', action='store_true')
    p.add_argument('--pipeline', choices=['combined', 'postopt'], default='combined')
    args = p.parse_args()
    if args.action == 'export': export(args.inline)
    elif args.action == 'build': build(args.blocks, args.inline)
    elif args.action == 'check': check(args.blocks)
    else: decode_check(f'{"vector-ir-inline" if args.inline else "vector-ir"}-{args.pipeline}-{args.blocks}')
