#!/usr/bin/env python3
"""Unverified S1/vector measurements. All generated artifacts stay in raw/.

@ref LLP 0002.003#118-s4-the-route — measure before proof; preserve the frozen root.
"""
import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
from datetime import datetime, timezone

import check_splice
import image
import instrument
import shape

HERE, ROOT, RAW = image.HERE, image.ROOT, image.RAW
ENV = {**shape.ENV, 'PYTHONDONTWRITEBYTECODE': '1'}
CONTROLS = ['arm-b', 'arm-c', 'arm-d-proved', 'vector-s4homes',
            'shape-all-combined', 'shape-all-postopt',
            'shape-all-no-inline-combined', 'shape-all-no-inline-postopt']
S1 = [f'vector-{s}-{p}-s1' for s in ['all', 'all-no-inline']
      for p in ['combined', 'postopt']] + ['vector-real-s1', 'vector-s4homes-s1']
TWO_STAGE = ['vector-ceiling', 'vector-ceiling-4', 'vector-ceiling-16',
             'vector-ceiling-64', 'vector-c-scalar', 'vector-b-bulk'] + [
    f'{v}-{p}-{n}' for v in ['vector-ir', 'vector-ir-inline']
    for p in ['combined', 'postopt'] for n in [4, 16, 64]]


def stamp(label):
    line = f'{datetime.now(timezone.utc).isoformat(timespec="seconds")} {label}'
    with (RAW / 'vector-milestones.txt').open('a') as out:
        out.write(line+'\n')
    print(line, flush=True)


def command(args, label, cwd=ROOT, env=ENV):
    with (RAW / f'vector-{label}.log').open('w') as out:
        p = subprocess.run([str(a) for a in args], cwd=cwd, env=env,
                           stdout=out, stderr=subprocess.STDOUT)
    if p.returncode:
        print((RAW / f'vector-{label}.log').read_text()[-6000:], flush=True)
        raise RuntimeError(f'{label}: exit {p.returncode}')
    print(f'{label}: PASS', flush=True)


def export_s1_shape():
    # The all shape still inlines ident_end. Its body now calls one separately
    # compiled primitive adapter, rather than cloning the scalar table loop.
    # This reaches every hot call site and lets the normal passes clean setup.
    source = (HERE / 'ShapeRewrite.lean').read_text()
    point = '  if mode == "scan-locals" || composed then'
    assert source.count(point) == 1
    source = source.replace(point, '''  if mode == "all" then
    let originals := functions.filter (·.name == "ident_end")
    functions := functions.map fun fn => if fn.name == "ident_end" then
      compact { fn with body := block [
        .call ["i@857"] "s1_ident" [.buffer "b", .value (loc "start@811"),
          .value (loc "limit@824")] {}, .ret [loc "i@857"]] }
      else fn
    functions := functions ++ originals.map (fun original => { original with name := "s1_ident" })
''' + point)
    source = source.replace('raw/shape-{mode}-base', 'raw/shape-vector-{mode}-base')
    path = RAW / 'VectorShape.lean'
    path.write_text(source)
    command(['lake', 'env', 'lean', '--run', path, 'all'], 'export-s1-shape', ROOT / 'validator')
    # Reuse the shape driver without changing its public variant registry.
    shape.build(['vector-all'])


def load_variant(name, frame_shape):
    return shape.load_shape(name, frame_shape)[:3]


def home(f, name):
    return next(h['offset'] for h in f['homes'] if h['name'].startswith(name))


def s1_image(source, name, fs, manifest=None, code=None, real=False):
    if manifest is None:
        manifest, code, positions = instrument.load_generated(source)
        by_name = {f['name']: f for f in fs}
        fs = [{**by_name[f['name']], **f} for f in positions]
    f = next(f for f in fs if f['name'] == ('s1_ident' if any(x['name'] == 's1_ident' for x in fs) else 'ident_end'))
    base = f['frame']+8*len(f['homes'])
    start, limit = home(f, 'start@'), home(f, 'limit@')
    save = (f['temporaries'][0]+15)//16*16
    assert save+176 <= f['frame']+f['bytes']
    wrapper = [f'ldr x0, [x6, #{base}]', f'ldr x1, [x6, #{start}]',
               f'ldr x2, [x6, #{limit}]', 'cmp x1, x2', 'b.hs V_scalar',
               'ldrb w8, [x0, x1]', 'cmp x8, #95', 'b.eq V_vector',
               'orr x8, x8, #32', 'sub x8, x8, #97', 'cmp x8, #25',
               'b.hi V_scalar', 'V_vector:', f'mov x20, #{save}',
               'add x20, x6, x20', 'str x6, [x20]', 'str x30, [x20, #8]',
               'str x2, [x20, #16]',
               *[f'str q{r}, [x20, #{32+16*(r-8)}]' for r in range(8, 16)],
               'add x2, x20, #160', 'mov x3, #0', 'mov x4, #0']
    changes = {}
    if real:
        scan = next(x for x in fs if x['name'] == 'scan_line')
        emit = next(x for x in fs if x['name'] == 'emit')
        calls = [pc for pc in code if scan['start'] <= pc < scan['end']
                 and image.mnemonic(code[pc]) == 'bl' and image.target(pc, code[pc]) == f['start']]
        assert len(calls) == 1
        # The root's unused tail cell is reset on every entry. Only the direct
        # scan call can publish output; vendor lookahead must have no effects.
        flag = max(x['frame']+x['bytes'] for x in fs)
        root = fs[0]
        changes[root['start']] = [f'str xzr, [x6, #{flag}]', code[root['start']]]
        wrapper += [f'adr x8, #{calls[0]+4-f["start"]}', 'cmp x30, x8', 'b.ne V_dummy',
                    f'ldr x8, [x6, #{home(scan, "s@1319.nref")}]',
                    'ldr x8, [x8]', 'cbnz x8, V_dummy',
                    f'ldr x8, [x6, #{home(scan, "s@1319.ntok")}]', 'ldr x8, [x8]',
                    f'ldr x2, [x6, #{scan["frame"]+8*len(scan["homes"])+16}]',
                    'add x2, x2, x8, lsl #4',
                    f'ldr x8, [x6, #{home(scan, "s@1319.line")}]', 'ldr w3, [x8]',
                    f'ldr x8, [x6, #{home(scan, "s@1319.base")}]', 'ldr x4, [x8]',
                    'mov x8, #1', f'str x8, [x6, #{flag}]', 'V_dummy:']
        # The normal call protocol/bookkeeping stays; emit commits the already
        # written record by incrementing ntok, with no duplicate record stores.
        changes[emit['start']] = [f'ldr x8, [x6, #{flag}]', 'cbz x8, V_plain_emit',
            f'str xzr, [x6, #{flag}]', f'ldr x0, [x6, #{home(emit, "s@989.ntok")}]',
            'ldr x1, [x0]', 'add x1, x1, #1', 'str x1, [x0]', 'ret',
            'V_plain_emit:', code[emit['start']]]
    wrapper += ['bl _ident_step_image',
                *[f'ldr q{r}, [x20, #{32+16*(r-8)}]' for r in range(8, 16)],
                'ldr x2, [x20, #16]', 'cmp x1, x2', 'csel x1, x1, x2, lo',
                'ldr x6, [x20]', 'ldr x30, [x20, #8]',
                f'str x1, [x6, #{f["results"][0]}]', 'ret', 'V_scalar:', code[f['start']]]
    changes[f['start']] = wrapper
    path = image.emit(manifest, code, fs, name, changes)
    primitive = (ROOT / 'validator/lower/ident_step.s').read_text()
    path.write_text(path.read_text().replace('.globl _experiment_image_end\n', primitive+'\n.globl _experiment_image_end\n'))


def s1_build():
    export_s1_shape()
    for s in ['all', 'all-no-inline']:
        frame_shape = 'vector-all' if s == 'all' else s
        data = json.loads((RAW / f'shape-{frame_shape}-base.json').read_text())
        for p in ['combined', 'postopt']:
            source = f'shape-{frame_shape}-{p}'
            name = f'vector-{s}-{p}-s1'
            s1_image(source, name, data['frames'])
            shape.build_binary(name, data['frameBytes'])
            check_splice.check(RAW / 'bins' / name)
    data = json.loads((RAW / 'shape-all-no-inline-base.json').read_text())
    s1_image('shape-all-no-inline-postopt', 'vector-real-s1', data['frames'], real=True)
    shape.build_binary('vector-real-s1', data['frameBytes'])
    check_splice.check(RAW / 'bins/vector-real-s1')
    # Exact proved s4homes input, not the superficially similar nozero-wide
    # prototype. Its layout is still the frozen S3 layout.
    manifest = json.loads((HERE.parent / 'image/s4homes/lexer-image.json').read_text())
    asm = '.text\n.p2align 2\n.globl _experiment_image\n_experiment_image:\n'
    # Recover entries from exact saved-link slots, as image.load_image does.
    asm += ''.join(f'.long {w}\n' for w in manifest['words'])
    asm += '.globl _experiment_image_end\n_experiment_image_end:\n'
    (RAW / 'vector-s4homes.s').write_text(asm)
    obj = RAW / 'vector-s4homes.o'
    image.run(['clang', '-c', str(RAW / 'vector-s4homes.s'), '-o', str(obj)])
    dis = image.run(['xcrun', 'llvm-objdump', '--macho', '--disassemble', '--no-show-raw-insn', str(obj)])
    code = {int(m[1], 16): re.sub(r'\s+', ' ', m[2]).strip()
            for line in dis.splitlines() if (m := re.match(r'\s*([0-9a-f]+):\s+(.*)', line))
            and int(m[1], 16) < 4*manifest['codeWords']}
    fs = list(image.frames().values())
    for f in fs:
        f['start'] = 0 if f['name'] == 'lex_spans' else next(pc for pc, text in code.items()
            if text == f'str x30, [x6, #{hex(f["link"])}]')
        frame = next(p for p in (image.ALLOC / 'Frames').glob('F*.lean') if f'function := "{f["name"]}"' in p.read_text()).read_text()
        f['temporaries'] = [f['frame']+int(x) for x in re.search(r'temporaries := \[(.*?)\]', frame, re.S)[1].split(',')]
    fs.sort(key=lambda f: f['start'])
    for i, f in enumerate(fs):
        f['end'] = fs[i+1]['start'] if i+1 < len(fs) else 4*manifest['codeWords']
    s1_image(None, 'vector-s4homes-s1', fs, manifest, code)
    shape.build_binary('vector-s4homes-s1')
    check_splice.check(RAW / 'bins/vector-s4homes-s1')


def verify(names, label):
    shape.verify(names, f'vector-{label}')
    stamp(label+' span-equal')


def controls_build():
    cli = os.environ.get('LASER_CLI', str(ROOT / 'target/debug/laser'))
    for arm, binary, name, extra in [
            ('b', 'lexer_arm_b', 'arm-b', {}),
            ('c', 'arm-c-O3', 'arm-c', {'LASER_CLI': cli}),
            ('d', 'arm-d', 'arm-d-proved', {})]:
        command(['cargo', 'build', '--release', '--manifest-path',
                 ROOT / f'showcase/lexer/arm-{arm}/Cargo.toml'], f'control-build-{arm}',
                env={**ENV, **extra})
        shutil.copy2(ROOT / f'showcase/lexer/arm-{arm}/target/release/{binary}', RAW / 'bins' / name)
    command(['cargo', 'build', '--release', '--manifest-path', HERE.parent / 'Cargo.toml'],
            'control-build-s4homes', env={**ENV, 'ARM_D_IMAGE': 's4homes'})
    shutil.copy2(HERE.parent / 'target/release/arm-d', RAW / 'bins/vector-s4homes')
    command(['cargo', 'build', '--release', '--manifest-path', HERE.parent / 'Cargo.toml'], 'restore-default-d')


def ceiling_build(blocks=0):
    name = 'vector-c-scalar' if blocks == -1 else f'vector-ceiling-{blocks}' if blocks else 'vector-ceiling'
    base = next((ROOT / 'showcase/lexer/arm-c/target/release/build').glob('*/out/main.c'))
    shutil.copyfile(base, RAW / 'vector-c-base.h')
    command(['clang', '-O3', '-mcpu=native', '-std=c11', '-ffp-contract=off',
             '-fno-strict-aliasing', '-Wno-parentheses-equality', f'-DVECTOR_BLOCKS={max(0, blocks)}',
             f'-DVECTOR_SCALAR={int(blocks == -1)}', '-I', RAW, '-c',
             HERE / 'vector_ceiling.c', '-o', RAW / f'{name}.o'], f'{name}-clang')
    deps = HERE / 'target/release/deps'
    common = next(deps.glob('liblexer_common-*.rlib'))
    command(['rustc', '--edition=2021', '-C', 'opt-level=3', '-C', 'target-cpu=native',
             '--extern', f'lexer_common={common}', '-L', f'dependency={deps}',
             '-C', f'link-arg={RAW / (name+".o")}', '-C', 'link-arg=-lm',
             HERE / 'vector_ceiling.rs', '-o', RAW / 'bins' / name], f'{name}-rustc',
            env={**ENV, **({'VECTOR_MASK_WORDS': str(3+5*(max(0, blocks)+1))} if blocks else {})})


def b_bulk_build():
    command(['cargo', 'build', '--release', '--features', 'block-masks', '--manifest-path',
             ROOT / 'showcase/lexer/arm-b/Cargo.toml'], 'b-bulk-build')
    binary = RAW / 'bins/vector-b-bulk'
    shutil.copy2(ROOT / 'showcase/lexer/arm-b/target/release/lexer_arm_b', binary)
    args = ['node', ROOT / 'showcase/lexer/bench/same-spans.mjs', RAW / 'bins/arm-b', binary]
    command(args, 'b-bulk-dev')
    command(args+['--input', ROOT / 'showcase/lexer/bench/raw/dev-accepted.cat'], 'b-bulk-cat')
    fixtures = sorted((ROOT / 'ladder/02-lexer/fixtures').rglob('*.exact'))
    assert len(fixtures) == 32
    command(args+[a for f in fixtures for a in ['--input', f]], 'b-bulk-goldens')
    (RAW / 'shape-vector-b-bulk-equal.json').write_text(json.dumps({
        'vector-b-bulk': hashlib.sha256(binary.read_bytes()).hexdigest()}, indent=2)+'\n')
    stamp('b bulk span-equal')
    command(['cargo', 'build', '--release', '--manifest-path',
             ROOT / 'showcase/lexer/arm-b/Cargo.toml'], 'b-default-restore')


def bench(session, extra):
    names = CONTROLS+S1+extra
    verified = {}
    for p in sorted(RAW.glob('shape-vector-*-equal.json'), key=lambda p: p.stat().st_mtime):
        verified.update(json.loads(p.read_text()))
    for n in names:
        assert verified[n] == hashlib.sha256((RAW / 'bins' / n).read_bytes()).hexdigest(), n
    if session == 2:
        names.reverse()
    stamp(f'timing session {session} start')
    command(['node', ROOT / 'showcase/lexer/bench/run.mjs', *[RAW / 'bins' / n for n in names],
             '--input', ROOT / 'showcase/lexer/bench/raw/dev-accepted.cat', '--rounds', 9,
             '--iters', 50, '--warmup', 5, '--unofficial', '--out', RAW / f'vector-timing-{session}.jsonl'],
            f'timing-{session}')
    stamp(f'timing session {session} end')


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('action', choices=['controls', 's1-build', 'ceiling-build', 'b-bulk', 'verify', 'bench', 'stamp'])
    p.add_argument('--names', nargs='*', default=[])
    p.add_argument('--session', type=int, default=1)
    p.add_argument('--blocks', type=int, default=0)
    args = p.parse_args()
    if args.action == 'controls': controls_build()
    elif args.action == 's1-build': s1_build()
    elif args.action == 'ceiling-build': ceiling_build(args.blocks)
    elif args.action == 'b-bulk': b_bulk_build()
    elif args.action == 'verify': verify(CONTROLS+S1+args.names, 's1' if not args.names else 'two-stage')
    elif args.action == 'bench': bench(args.session, args.names or TWO_STAGE)
    else: stamp(' '.join(args.names))
