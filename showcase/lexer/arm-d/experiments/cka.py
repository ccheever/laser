#!/usr/bin/env python3
"""Stage A lexer ablations on identical S3 words; no proof or receipt writes.

@ref LLP 0010.001#4-stages — measure the fixed passes before funding their proofs.
"""
import argparse
from collections import Counter
import copy
import datetime
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import statistics
import struct
import subprocess
import tarfile

import image
import instrument
import layout3
import optimize
import promote

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
RAW = HERE / 'raw/cka'
WARM = Path('/Users/ccheever/projects/laser')
CORPUS = WARM / 'showcase/lexer/bench/raw'
NAMES = ['s3', 'promotion', 'cleanup', 'cleanup-layout', 'promotion-layout',
         'shape', 'layout', 'b', 'c']
IMAGE_NAMES = NAMES[:-2]
INVERSE = layout3.INVERSE


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def save(name, value):
    (RAW / name).write_text(json.dumps(value, separators=(',', ':')) + '\n')


def read(name):
    return json.loads((RAW / name).read_text())


def run(argv, label, cwd=ROOT, extra=None):
    argv = list(map(str, argv))
    environment = {**os.environ, 'PYTHONDONTWRITEBYTECODE': '1',
                   'CARGO_NET_OFFLINE': 'true', **(extra or {})}
    with (RAW / 'commands.jsonl').open('a') as out:
        out.write(json.dumps(dict(utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                                 argv=argv, cwd=str(cwd), env=extra or {})) + '\n')
    log = RAW / (label + '.log')
    assert not log.exists(), log
    with log.open('x') as out:
        result = subprocess.run(argv, cwd=cwd, env=environment,
                                stdout=out, stderr=subprocess.STDOUT)
    output = log.read_text()
    lines = output.splitlines()
    if len(lines) > 1500:
        parts = []
        for i in range(0, len(lines), 1200):
            part = RAW / f'{label}-part-{i//1200}.log'
            part.write_text('\n'.join(lines[i:i+1200]) + '\n')
            parts.append(part.name)
        log.write_text('Complete output, in order:\n' + '\n'.join(parts) + '\n')
    if result.returncode:
        print(output[-6000:], flush=True)
        raise RuntimeError(f'{label}: exit {result.returncode}')
    print(label + ': PASS', flush=True)
    return output


def pack(words):
    return struct.pack(f'<{len(words)}I', *[int(w, 0) if isinstance(w, str) else w for w in words])


def write_asm(name, lines):
    path = RAW / (name + '.s')
    includes = []
    for i in range(0, len(lines), 1200):
        part = RAW / f'{name}-{i//1200}.inc'
        part.write_text('\n'.join(lines[i:i+1200]) + '\n')
        includes.append('.include ' + json.dumps(str(part)))
    path.write_text('\n'.join(includes) + '\n')
    run(['clang', '-c', path, '-o', path.with_suffix('.o')], name + '-assemble')
    return instrument.object_text(path.with_suffix('.o'))


def export(name, original, data, code_words):
    delta = 4*(code_words-original['codeWords'])
    m = {**original, 'words': [f'0x{x:08x}' for x in struct.unpack(f'<{len(data)//4}I', data)],
         'codeWords': code_words, 'codeBitmap': [True]*code_words + [False]*(len(data)//4-code_words),
         'pools': [{**p, 'offset': p['offset']+delta} for p in original['pools']],
         'wordsSha256': hashlib.sha256(data).hexdigest()}
    for key in ['frozenProgramHash', 'relationHash', 'machineHash']:
        m[key] = 'UNPROVED-CKA-' + original[key]
    save(name + '.json', m)
    header = ['laser-arm64-words-v1', f'entryOffset {m["entryOffset"]}',
              f'codeWords {code_words}', f'frameBytes {m["frameBytes"]}',
              f'frameAlign {m["frameAlign"]}',
              'codeBitmap ' + ' '.join(str(int(x)) for x in m['codeBitmap'])]
    header += [f"pool {p['name']} {p['offset']} {p['bytes']}" for p in m['pools']]
    header += ['words']
    header += [' '.join(m['words'][i:i+16]) for i in range(0, len(m['words']), 16)]
    (RAW / (name + '.words')).write_text('\n'.join(header) + '\n')
    (RAW / (name + '.bin')).write_bytes(data)


def emit(name, manifest, code, fs, changes):
    # Reuse the existing relocation emitter, splitting its bulk assembly immediately.
    path = image.emit(manifest, code, fs, name, changes)
    save('functions.json', fs)
    lines = path.read_text().splitlines()
    data = write_asm(name, lines)
    symbols = run(['nm', '-n', RAW / (name + '.o')], name + '-symbols')
    end = int(re.search(r'^([0-9a-f]+) \S _experiment_code_end$', symbols, re.M)[1], 16)
    assert data[end:] == pack(manifest['words'])[4*manifest['codeWords']:]
    export(name, manifest, data, end//4)


def load(name):
    # The disassembler converts branch displacements back to numeric source PCs.
    m, code, fs = instrument.load_generated(name)
    return read(name + '.json'), code, fs


def prepare():
    RAW.mkdir(parents=True, exist_ok=True)
    (RAW / 'bin').mkdir(exist_ok=True)
    image.RAW = RAW
    m, code, fs = image.load_image()
    # The generic loader's unbounded diagnostic copies duplicate our bounded
    # round-trip disassembly and are not part of the handoff.
    for filename in ['decode-original.s', 'decode-original.o', 'baseline.dis']:
        (RAW / filename).unlink()
    save('source-frames.json', fs)
    emit('s3', m, code, fs, {})
    assert (RAW / 's3.bin').read_bytes() == pack(m['words'])
    # S3 has narrow homes with full-width initialization. Promotion's virtual
    # memory model tracks only eight-byte accesses; exclude every narrow home
    # rather than silently adding the stock command's widening/no-zero passes.
    guarded = copy.deepcopy(fs)
    narrow = {h['offset'] for f in fs for h in f['homes'] if h['width'] < 8}
    for f in guarded:
        f['homes'] = [h for h in f['homes'] if h['width'] == 8 or h['reg'] is not None]
    _, stock = promote.allocate(code, fs)
    changes, allocation = promote.allocate(code, guarded)
    assigned = {int(off) for off in allocation['allocation']}
    assert not assigned.intersection(narrow)
    assert all(pm[3] == 8 for text in code.values()
               if (pm := image.private_memory(text)) and pm[2] in assigned)
    save('allocation.json', allocation)
    save('eligibility.json', dict(stock=stock, narrowOffsets=sorted(narrow),
         stockPromotedNarrow=sorted(int(o) for o in stock['allocation'] if int(o) in narrow)))
    emit('promotion', m, code, fs, changes)
    allocated_manifest, allocated, allocated_fs = load('promotion')
    cleaned = dict(allocated)
    passes = []
    for iteration in range(12):
        forward = optimize.forward(cleaned, allocated_fs)
        dead = optimize.dead(cleaned)
        passes.append(dict(iteration=iteration, forward=forward, dead=dead))
        if not forward+dead:
            break
    save('cleanup-passes.json', passes)
    emit('cleanup', allocated_manifest, allocated, allocated_fs,
         {pc: ([text] if text else []) for pc, text in cleaned.items() if text != allocated[pc]})
    for name in ['shape', 'layout']:
        source = json.loads((HERE.parent / f'image/{name}/lexer-image.json').read_text())
        literal = (HERE.parent / f'image/{name}/lexer-image.words').read_text().split('\nwords\n')[1]
        assert pack(source['words']) == pack(literal.split())
        export(name, source, pack(source['words']), source['codeWords'])
    planner = HERE / 'raw/pmu/experiments.py'
    shutil.copy2(planner, RAW / 'planner.source.txt')
    save('input-pins.json', dict(s3ImageSha256=sha(RAW / 's3.bin'),
         plannerSha256=sha(planner), devAcceptedSha256=sha(CORPUS / 'dev-accepted.cat'),
         sourceFiles={str(p.relative_to(ROOT)): sha(p) for p in
                      [HERE / 'cka.py', HERE / 'image.py', HERE / 'promote.py',
                       HERE / 'optimize.py', HERE / 'layout3.py', HERE / 'instrument.py']}))


def decode(name):
    m = read(name + '.json')
    old = [int(w, 0) for w in m['words']]
    write_asm(name + '-decode', ['.text', '.globl _experiment_image', '_experiment_image:'] +
              [f'.long 0x{w:08x}' for w in old] +
              ['.globl _experiment_image_end', '_experiment_image_end:'])
    dis = run(['xcrun', 'llvm-objdump', '--macho', '--disassemble', '--no-show-raw-insn',
               RAW / (name + '-decode.o')], name + '-disassemble')
    code, leaders = {}, {0}
    for line in dis.splitlines():
        match = re.match(r'\s*([0-9a-f]+):\s+(.*)', line)
        if not match or int(match[1], 16) >= 4*m['codeWords']:
            continue
        pc, text = int(match[1], 16), re.sub(r'\s+', ' ', match[2]).strip()
        t = instrument.relative_target(old[pc//4], pc)
        if t is not None:
            if layout3.op(text) == 'adr':
                text = f'adr x{old[pc//4] & 31}, L{t:x}'
            elif layout3.control(text):
                text = (text.rsplit(',', 1)[0] + f', L{t:x}' if ',' in text
                        else layout3.op(text) + f' L{t:x}')
                leaders.add(t)
            else:
                raise AssertionError((pc, text))
        if layout3.control(text) and pc+4 < 4*m['codeWords']:
            leaders.add(pc+4)
        code[pc] = text
    assert len(code) == m['codeWords']
    assert not any(layout3.op(t) in ['br', 'blr', 'adrp'] for t in code.values())
    leaders = sorted(leaders)
    assert all(t in code for t in leaders)
    blocks, lines, starts = [], [], {}
    for i, low in enumerate(leaders):
        high = leaders[i+1] if i+1 < len(leaders) else 4*m['codeWords']
        starts[i] = len(lines)
        ins = []
        for pc in range(low, high, 4):
            lines.append(f'L{pc:x}:')
            ins.append(dict(line=len(lines), labels=[f'L{pc:x}'], text=code[pc], pc=pc))
            lines.append(code[pc])
        blocks.append(dict(id=i, function='_s3_image_cfg', instructions=ins,
                           oldStart=low//4, words=(high-low)//4))
    starts[len(blocks)] = len(lines)
    suffix = []
    for pc in range(4*m['codeWords'], 4*len(old), 4):
        suffix += [f'L{pc:x}:', f'.long 0x{old[pc//4]:08x}']
    for text in code.values():
        if layout3.op(text) == 'adr':
            t = int(layout3.target(text)[1:], 16)
            if t % 4:
                suffix.append(f'.set L{t:x}, L{t-t%4:x}+{t%4}')
    rebuilt = write_asm(name + '-roundtrip',
        ['.text', '.globl _experiment_image', '_experiment_image:'] + lines + suffix +
        ['.globl _experiment_image_end', '_experiment_image_end:'])
    assert rebuilt == pack(old), 'full disassembly round trip'
    save(name + '-blocks.json', blocks)
    save(name + '-lines.json', dict(lines=lines, starts=starts, suffix=suffix))
    return blocks, dict(lines=lines, starts=starts, suffix=suffix)


def profile(name):
    blocks, source = decode(name)
    lines = ['.text', '.globl _experiment_image', '_experiment_image:']
    for b in blocks:
        off = 8*b['id']
        assert off < 32768
        for j, ins in enumerate(b['instructions']):
            lines.append(ins['labels'][0] + ':')
            if j == 0:
                lines += ['sub sp, sp, #160', 'stp x16, x17, [sp]', 'mrs x16, nzcv',
                          'str x16, [sp, #16]', 'adrp x16, _gap_counts@PAGE',
                          'add x16, x16, _gap_counts@PAGEOFF', f'ldr x17, [x16, #{off}]',
                          'add x17, x17, #1', f'str x17, [x16, #{off}]',
                          'ldr x16, [sp, #16]', 'msr nzcv, x16',
                          'ldp x16, x17, [sp]', 'add sp, sp, #160']
            text = ins['text']
            if layout3.op(text) in ['tbz', 'tbnz']:
                args = text.split(None, 1)[1].rsplit(',', 1)[0]
                skip = 'Lcount_skip_' + str(ins['pc'])
                lines += [f'{INVERSE[layout3.op(text)]} {args}, {skip}',
                          'b ' + layout3.target(text), skip + ':']
            else:
                lines.append(text)
    lines += source['suffix'] + ['.globl _experiment_image_end', '_experiment_image_end:',
              f'.zerofill __DATA,__bss,_gap_counts,{8*len(blocks)},3', '.globl _gap_counts']
    write_asm(name + '-count', lines)
    run(['rustc', '--edition=2021', '-C', 'opt-level=3', '-C', 'target-cpu=native',
         '--cfg', 'gap_private', '--cfg', 'gap_counts', '--extern',
         f'lexer_common={RAW / "liblexer_common.rlib"}',
         '-C', f'link-arg={RAW / (name + "-count.o")}', '-C', f'link-arg={RAW / "usage.o"}',
         '-C', 'link-arg=-lm', RAW / 'count-driver.rs', '-o', RAW / 'bin' / (name + '-count')],
        name + '-count-link', extra={'GAP_BLOCKS': str(len(blocks))})
    result = run([RAW / 'bin' / (name + '-count'), '--counts', CORPUS / 'dev-accepted.cat'],
                 name + '-count-dev')
    counts = {int(a): int(b) for a, b in re.findall(r'^(\d+) (\d+)$', result, re.M)}
    assert set(counts) == set(range(len(blocks)))
    assert 'tokens=259741 refusals=0 consumed=1451061' in result
    save(name + '-counts.json', counts)
    save(name + '-dynamic.json', dict(instructions=sum(b['words']*counts[b['id']] for b in blocks),
                                     blocks=len(blocks)))


def layout(source_name, name):
    spec = importlib.util.spec_from_file_location('cka_planner', HERE / 'raw/pmu/experiments.py')
    planner = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(planner)
    assert sha(HERE / 'raw/pmu/experiments.py') == read('input-pins.json')['plannerSha256']
    blocks, source, counts = read(source_name + '-blocks.json'), read(source_name + '-lines.json'), read(source_name + '-counts.json')
    for b in blocks:
        b['visits'] = counts[str(b['id'])]
    body, changes = planner.layout_function(blocks, source['lines'],
                          {int(k): v for k, v in source['starts'].items()}, INVERSE)
    assert changes['unresolvedEdgeWeights'] == 0
    original = read(source_name + '.json')
    old = [int(w, 0) for w in original['words']]
    by_label = {f'L{4*i:x}:': w for i, w in enumerate(old)}
    relocated, address, labels, actual, node = [], 0, {}, {}, None
    old_label = None
    for line in body:
        if not line:
            continue
        if line.endswith(':'):
            labels[line[:-1]] = address
            if line.startswith('Lpmu_layout_'):
                node = int(line[len('Lpmu_layout_'):-1])
                actual[node] = []
            elif line in by_label:
                old_label = line
            relocated.append(line)
        else:
            actual[node].append(line)
            relocated.append(line if layout3.control(line) or layout3.op(line) == 'adr'
                             else f'.long 0x{by_label[old_label]:08x}')
            address += 4
    data = write_asm(name, ['.text', '.globl _experiment_image', '_experiment_image:'] +
                     relocated + source['suffix'] +
                     ['.globl _experiment_image_end', '_experiment_image_end:'])
    assert data[address:] == pack(old)[4*original['codeWords']:]
    # Layout cannot substitute, delete or duplicate an ordinary instruction.
    ordinary = lambda texts: Counter(t for t in texts if not layout3.control(t))
    assert ordinary(i['text'] for b in blocks for i in b['instructions']) == ordinary(t for ins in actual.values() for t in ins)
    assert labels['Lpmu_layout_0'] == 0
    export(name, original, data, address//4)
    save(name + '-accounting.json', changes)
    save(name + '-map.json', dict(order=changes['order'], labels=labels,
         blocks=[dict(id=b['id'], oldStart=b['oldStart'], oldWords=b['words'],
                      newStart=labels[f'Lpmu_layout_{b["id"]}']//4,
                      newWords=len(actual[b['id']])) for b in blocks]))


def support():
    run(['rustc', '--edition=2021', '--crate-type=rlib', '--crate-name=lexer_common',
         '-C', 'opt-level=3', '-C', 'target-cpu=native',
         ROOT / 'showcase/lexer/common/src/lib.rs', '-o', RAW / 'liblexer_common.rlib'],
        'common-compile')
    driver = (HERE / 'gap_driver.rs').read_text()
    driver = driver.replace('#[path = "../src/digest.rs"]',
                            '#[path = ' + json.dumps(str(HERE.parent / 'src/digest.rs')) + ']')
    driver = driver.replace('src.resize(n + 64, 0)', "src.resize(n + 64, b'\\n')")
    (RAW / 'count-driver.rs').write_text(driver)
    run(['clang', '-O3', '-Wall', '-Wextra', '-Werror', '-c', HERE / 'gap_usage.c',
         '-o', RAW / 'usage.o'], 'usage-compile')


def build_images():
    for name in IMAGE_NAMES:
        run(['cargo', 'build', '--offline', '--release', '--manifest-path',
             HERE.parent / 'Cargo.toml', '--bin', 'arm-d'], name + '-build',
            extra={'RUSTFLAGS': '-C target-cpu=native',
                   'ARM_D_UNPROVED_EXPERIMENT': '1',
                   'ARM_D_IMAGE': str(RAW / (name + '.json')),
                   'ARM_D_WORDS': str(RAW / (name + '.words')),
                   'CARGO_TARGET_DIR': str(RAW / 'd-target')})
        shutil.copy2(RAW / 'd-target/release/arm-d', RAW / 'bin' / name)
        run([RAW / 'bin' / name, '--image-info'], name + '-image-info')


def controls():
    run(['cargo', 'build', '--offline', '--release', '--manifest-path',
         ROOT / 'showcase/lexer/arm-b/Cargo.toml'], 'b-build',
        extra={'RUSTFLAGS': '-C target-cpu=native', 'CARGO_TARGET_DIR': str(RAW / 'b-target')})
    shutil.copy2(RAW / 'b-target/release/lexer_arm_b', RAW / 'bin/b')
    sources = sorted((ROOT / 'showcase/lexer/arm-c/laser').rglob('*.lsr'))
    assert all(p.read_bytes() == (WARM / p.relative_to(ROOT)).read_bytes() for p in sources)
    warm = WARM / 'showcase/lexer/arm-c'
    candidates = [p.parent for p in (warm / 'target/release/build').glob('*/out/commands.txt')
                  if '"-mcpu=native"' in p.read_text()]
    assert len(candidates) == 1
    out = candidates[0]
    run(['clang', '-std=c11', '-O3', '-ffp-contract=off', '-mcpu=native', '-g', '-w',
         '-fno-strict-aliasing', '-DLSR_COUNT_ALLOC', '-c', out / 'bridge-O3.c',
         '-o', RAW / 'c.o'], 'c-clang')
    driver = '''use lexer_common::{LexOut, Token, Refusal};
extern "C" { fn arm_c_O3(s: *const u8, n: usize, t: *mut Token, c: usize, r: *mut Refusal) -> LexOut; }
unsafe fn lex(s: *const u8, n: usize, t: *mut Token, c: usize, r: *mut Refusal) -> LexOut { arm_c_O3(s,n,t,c,r) }
fn main() { lexer_common::harness_main("arm-c-O3", lex) }
'''
    (RAW / 'c-driver.rs').write_text(driver)
    run(['rustc', '--edition=2021', '-C', 'opt-level=3', '-C', 'debuginfo=1',
         '-C', 'target-cpu=native', '--extern', f'lexer_common={RAW / "liblexer_common.rlib"}',
         '-C', f'link-arg={RAW / "c.o"}', '-C', 'link-arg=-lm',
         RAW / 'c-driver.rs', '-o', RAW / 'bin/c'], 'c-rustc')
    save('c-control.json', dict(source=str(out), executableSha256=sha(RAW / 'bin/c'),
         emittedC={str(p): sha(p) for p in [out / 'main.c', out / 'bridge-O3.c', out / 'commands.txt']},
         sourceHashes={str(p.relative_to(ROOT)): sha(p) for p in sources}))


def hashes(names):
    return {n: sha(RAW / 'bin' / n) for n in names}


def verify():
    names = NAMES + [n + '-count' for n in IMAGE_NAMES]
    args = ['node', ROOT / 'showcase/lexer/bench/same-spans.mjs', *[RAW / 'bin' / n for n in names]]
    run([*args, '--corpus', CORPUS], 'equal-dev')
    run([*args, '--input', CORPUS / 'dev-accepted.cat'], 'equal-cat')
    fixtures = sorted((ROOT / 'ladder/02-lexer/fixtures').rglob('*.exact'))
    assert len(fixtures) == 32
    run([*args, *[a for p in fixtures for a in ['--input', p]]], 'equal-golden-spans')
    for n in names:
        if n not in ['b', 'c']:
            run([RAW / 'bin' / n, '--goldens', ROOT / 'ladder/02-lexer/fixtures'], 'goldens-' + n)
    save('checked.json', hashes(names))


def bench(session):
    checked = read('checked.json')
    assert all(checked[n] == sha(RAW / 'bin' / n) for n in NAMES)
    names = NAMES if session == 1 else list(reversed(NAMES))
    out = RAW / f'session-{session}.jsonl'
    assert not out.exists()
    run(['node', ROOT / 'showcase/lexer/bench/run.mjs', *[RAW / 'bin' / n for n in names],
         '--input', CORPUS / 'dev-accepted.cat', '--rounds', '9', '--iters', '50',
         '--warmup', '5', '--unofficial', '--out', out], f'session-{session}')


def summary():
    result = dict(images={}, sessions=[])
    for n in IMAGE_NAMES:
        m = read(n + '.json')
        result['images'][n] = dict(words=len(m['words']), codeWords=m['codeWords'],
              imageSha256=sha(RAW / (n + '.bin')), **read(n + '-dynamic.json'))
    for session in [1, 2]:
        rows = [json.loads(line) for line in (RAW / f'session-{session}.jsonl').read_text().splitlines()]
        assert len(rows) == 9*len(NAMES)
        groups = {n: [] for n in NAMES}
        order = NAMES if session == 1 else list(reversed(NAMES))
        for index, r in enumerate(rows):
            assert 'error' not in r and r['official'] is False and r['batch'] == 1
            assert r['round'] == index//len(NAMES)+1 and r['iters'] == 50
            assert Path(r['binary']).name == order[(index//len(NAMES)+index%len(NAMES)) % len(NAMES)]
            assert r['bytes'] == r['bytes_consumed']
            assert (r['bytes_consumed'], r['tokens'], r['refusals']) == (1451061, 259741, 0)
            name = Path(r['binary']).name
            if name in IMAGE_NAMES:
                assert 'executableSha256=' + sha(RAW / 'bin' / name) in r['audit_stderr']
                assert 'imageSha256=' + sha(RAW / (name + '.bin')) in r['audit_stderr']
            groups[name].append(r['ns_median']/1e6)
        assert all(len(v) == 9 for v in groups.values())
        times = {n: dict(medianMs=statistics.median(v), minMs=min(v), maxMs=max(v)) for n, v in groups.items()}
        for v in times.values():
            v['ratioC'] = v['medianMs']/times['c']['medianMs']
        gains = {a + ' -> ' + b: 100*(1-times[b]['medianMs']/times[a]['medianMs'])
                 for a, b in [('s3', 'promotion'), ('promotion', 'cleanup'),
                              ('cleanup', 'cleanup-layout'), ('promotion', 'promotion-layout')]}
        result['sessions'].append(dict(session=session, times=times, reductionPercent=gains,
               first=rows[0]['timestamp_utc'], last=rows[-1]['timestamp_utc'],
               load1MinMax=[min(r['load_avg'][0] for r in rows), max(r['load_avg'][0] for r in rows)]))
    result['gap'] = [dict(session=s['session'],
         bestWithCleanupOverLayout=s['times']['cleanup-layout']['medianMs']/s['times']['layout']['medianMs'],
         pairOnlyOverLayout=s['times']['promotion-layout']['medianMs']/s['times']['layout']['medianMs'])
         for s in result['sessions']]
    save('results.json', result)
    save('binaries.json', hashes(NAMES + [n + '-count' for n in IMAGE_NAMES]))
    (RAW / 'SHA256SUMS').write_text(''.join(h + '  bin/' + n + '\n' for n, h in hashes(NAMES).items()))
    handoff()
    print(json.dumps(result, indent=2))


def handoff():
    # The bundle is copied as a unit; the orchestrator supplies its Studio A repo
    # and corpus paths, so no embedded Studio B path is used by the timing script.
    lines = ['#!/bin/sh', 'set -eu',
             'bundle=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)',
             'root=${1:?usage: rerun-studio-a.sh REPO [CORPUS]}',
             'corpus=${2:-"$root/showcase/lexer/bench/raw"}',
             '(cd "$bundle" && shasum -a 256 -c SHA256SUMS)',
             "printf '%s  %s\\n' '" + read('input-pins.json')['devAcceptedSha256'] +
             "' \"$corpus/dev-accepted.cat\" | shasum -a 256 -c -",
             'test ! -e "$bundle/studio-a-1.jsonl"',
             'test ! -e "$bundle/studio-a-2.jsonl"']
    for session in [1, 2]:
        names = NAMES if session == 1 else list(reversed(NAMES))
        lines.append('node "$root/showcase/lexer/bench/run.mjs" ' +
                     ' '.join('"$bundle/bin/' + n + '"' for n in names) +
                     ' --input "$corpus/dev-accepted.cat" --rounds 9 --iters 50 --warmup 5' +
                     f' --out "$bundle/studio-a-{session}.jsonl"')
    (RAW / 'rerun-studio-a.sh').write_text('\n'.join(lines) + '\n')
    paths = [ROOT / p for p in read('input-pins.json')['sourceFiles']]
    paths.append(HERE / 'raw/pmu/experiments.py')
    save('final-source-pins.json', {str(p.relative_to(ROOT)): sha(p) for p in paths})
    members = ['SHA256SUMS', 'rerun-studio-a.sh', 'results.json', 'input-pins.json',
               'final-source-pins.json', 'binaries.json']
    members += [n for n in ['reproduction.json', 'historical-gains.json', 'environment.json']
                if (RAW / n).exists()]
    members += ['bin/' + n for n in NAMES]
    members += [n + suffix for n in IMAGE_NAMES for suffix in ['.json', '.words', '.bin']]
    with tarfile.open(RAW / 'studio-a-bundle.tar.gz', 'w:gz') as archive:
        for member in members:
            archive.add(RAW / member, arcname=member)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=['prepare', 'support', 'profiles', 'layouts',
                                          'build', 'controls', 'verify', 'bench', 'summary'])
    parser.add_argument('--session', type=int, choices=[1, 2])
    args = parser.parse_args()
    image.RAW = RAW
    if args.action == 'profiles':
        for name in ['s3', 'promotion', 'cleanup', 'shape', 'layout']:
            profile(name)
    elif args.action == 'layouts':
        layout('cleanup', 'cleanup-layout')
        layout('promotion', 'promotion-layout')
        for name in ['cleanup-layout', 'promotion-layout']:
            profile(name)
    elif args.action == 'build':
        build_images()
    elif args.action == 'bench':
        assert args.session
        bench(args.session)
    else:
        globals()[args.action]()


if __name__ == '__main__':
    main()
