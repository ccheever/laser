#!/usr/bin/env python3
"""Unproved dscan layout; all generated material stays in raw/layout3/.

@ref LLP 0002.003#34-producers — the profile/planner are untrusted inputs.
@ref LLP 0002.003#36-benchmark-discipline — freeze dev-only layout before held-out.
"""
import argparse
from collections import Counter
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

from instrument import object_text, relative_target

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
RAW = HERE / 'raw/layout3'
V2 = False
IMAGE = HERE.parent / 'image/dscan'
WARM = Path('/Users/ccheever/projects/laser')
CORPUS = WARM / 'showcase/lexer/bench/raw'
PIN = '15c204c800f6576163a778ee6902a94d9857d850d7bc14ca60d85416a43ef806'
INVERSE = {'b.eq': 'b.ne', 'b.ne': 'b.eq', 'b.hs': 'b.lo', 'b.lo': 'b.hs',
           'b.hi': 'b.ls', 'b.ls': 'b.hi', 'b.ge': 'b.lt', 'b.lt': 'b.ge',
           'b.gt': 'b.le', 'b.le': 'b.gt', 'b.mi': 'b.pl', 'b.pl': 'b.mi',
           'b.vs': 'b.vc', 'b.vc': 'b.vs', 'cbz': 'cbnz', 'cbnz': 'cbz',
           'tbz': 'tbnz', 'tbnz': 'tbz'}


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def save(name, value):
    # Compact rows keep every generated file below the lane's line cap.
    (RAW / name).write_text(json.dumps(value, separators=(',', ':')) + '\n')


def read(name):
    return json.loads((RAW / name).read_text())


def run(argv, label, cwd=ROOT, extra=None):
    argv = list(map(str, argv))
    with (RAW / 'commands.jsonl').open('a') as out:
        out.write(json.dumps(dict(utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                                 argv=argv, cwd=str(cwd), env=extra or {})) + '\n')
    log = RAW / (label + '.log')
    assert not log.exists(), log
    environment = {**os.environ, 'PYTHONDONTWRITEBYTECODE': '1',
                   'CARGO_NET_OFFLINE': 'true', **(extra or {})}
    with log.open('x') as out:
        result = subprocess.run(argv, cwd=cwd, env=environment,
                                stdout=out, stderr=subprocess.STDOUT)
    if result.returncode:
        print(log.read_text()[-6000:], flush=True)
        raise RuntimeError(f'{label}: exit {result.returncode}')
    print(label + ': PASS', flush=True)
    output = log.read_text()
    lines = output.splitlines()
    if len(lines) > 1500:
        parts = []
        for i in range(0, len(lines), 1200):
            part = RAW / f'{label}-part-{i//1200}.log'
            part.write_text('\n'.join(lines[i:i+1200]) + '\n')
            parts.append(part.name)
        log.write_text('Complete output, in order:\n' + '\n'.join(parts) + '\n')
    return output


def pack(words):
    return struct.pack(f'<{len(words)}I', *words)


def words(manifest):
    return [int(w, 0) for w in manifest['words']]


def op(text):
    return text.split()[0]


def control(text):
    return op(text) in ['b', 'bl', 'ret'] or op(text) in INVERSE


def target(text):
    return text.split(None, 1)[1].rsplit(',', 1)[-1].strip()


def write_asm(name, lines):
    # Includes keep every physical file below 1,500 lines without changing code.
    path = RAW / (name + '.s')
    includes = []
    for i in range(0, len(lines), 1200):
        part = RAW / f'{name}-{i//1200}.inc'
        part.write_text('\n'.join(lines[i:i+1200]) + '\n')
        includes.append('.include ' + json.dumps(str(part)))
    path.write_text('\n'.join(includes) + '\n')
    run(['clang', '-c', path, '-o', path.with_suffix('.o')], name + '-assemble')
    return object_text(path.with_suffix('.o'))


def export(name, original, data, code_words):
    delta = 4*(code_words-original['codeWords'])
    m = {**original, 'words': [f'0x{x:08x}' for x in struct.unpack(f'<{len(data)//4}I', data)],
         'codeWords': code_words, 'codeBitmap': [True]*code_words + [False]*(len(data)//4-code_words),
         'pools': [{**p, 'offset': p['offset']+delta} for p in original['pools']],
         'wordsSha256': hashlib.sha256(data).hexdigest()}
    for key in ['frozenProgramHash', 'relationHash', 'machineHash']:
        m[key] = 'UNPROVED-LAYOUT3-' + original[key]
    save(name + '.json', m)
    header = ['laser-arm64-words-v1', 'entryOffset 0', f'codeWords {code_words}',
              'frameBytes 25904', 'frameAlign 16',
              'codeBitmap ' + ' '.join(str(int(x)) for x in m['codeBitmap'])]
    header += [f"pool {p['name']} {p['offset']} {p['bytes']}" for p in m['pools']]
    header += ['words']
    header += [' '.join(m['words'][i:i+16]) for i in range(0, len(m['words']), 16)]
    (RAW / (name + '.words')).write_text('\n'.join(header) + '\n')
    (RAW / (name + '.bin')).write_bytes(data)


def prepare():
    RAW.mkdir(parents=True, exist_ok=True)
    (RAW / 'bin').mkdir(exist_ok=True)
    original = json.loads((IMAGE / 'lexer-image.json').read_text())
    old = words(original)
    literal = (IMAGE / 'lexer-image.words').read_text().split('\nwords\n')[1]
    assert [int(x, 0) for x in literal.split()] == old
    assert hashlib.sha256(pack(old)).hexdigest() == PIN
    assert original['codeBitmap'] == [True]*4423 + [False]*(6105-4423)
    data = write_asm('decode', ['.text', '.globl _experiment_image', '_experiment_image:'] +
                     [f'.long 0x{x:08x}' for x in old] +
                     ['.globl _experiment_image_end', '_experiment_image_end:'])
    assert data == pack(old)
    dis = run(['xcrun', 'llvm-objdump', '--macho', '--disassemble', '--no-show-raw-insn',
               RAW / 'decode.o'], 'disassemble')
    code, leaders = {}, {0}
    for line in dis.splitlines():
        match = re.match(r'\s*([0-9a-f]+):\s+(.*)', line)
        if not match or int(match[1], 16) >= 4*original['codeWords']:
            continue
        pc, text = int(match[1], 16), re.sub(r'\s+', ' ', match[2]).strip()
        t = relative_target(old[pc//4], pc)
        if t is not None:
            if op(text) == 'adr':
                text = f'adr x{old[pc//4] & 31}, L{t:x}'
            elif control(text):
                text = (text.rsplit(',', 1)[0] + f', L{t:x}' if ',' in text
                        else op(text) + f' L{t:x}')
                leaders.add(t)
            else:
                raise AssertionError((pc, text))
        if control(text) and pc+4 < 4*original['codeWords']:
            leaders.add(pc+4)
        code[pc] = text
    assert len(code) == original['codeWords']
    assert not any(op(t) in ['br', 'blr', 'adrp'] for t in code.values())
    leaders = sorted(leaders)
    assert all(t in code for t in leaders)
    blocks, lines, starts = [], [], {}
    # The image CFG includes the out-of-line LF/quote scans and cold filler.
    # Calls have a continuation edge; their target labels are relocated too.
    for i, low in enumerate(leaders):
        high = leaders[i+1] if i+1 < len(leaders) else 4*original['codeWords']
        starts[i] = len(lines)
        ins = []
        for pc in range(low, high, 4):
            lines.append(f'L{pc:x}:')
            ins.append(dict(line=len(lines), labels=[f'L{pc:x}'], text=code[pc], pc=pc))
            lines.append(code[pc])
        blocks.append(dict(id=i, function='_dscan_image_cfg', instructions=ins,
                           oldStart=low//4, words=(high-low)//4))
    starts[len(blocks)] = len(lines)
    suffix = []
    for pc in range(4*original['codeWords'], 4*len(old), 4):
        suffix += [f'L{pc:x}:', f'.long 0x{old[pc//4]:08x}']
    # ADR byte targets need not be word aligned.
    for text in code.values():
        if op(text) == 'adr':
            t = int(target(text)[1:], 16)
            if t % 4:
                suffix.append(f'.set L{t:x}, L{t-t%4:x}+{t%4}')
    asm = ['.text', '.p2align 2', '.globl _experiment_image', '_experiment_image:']
    rebuilt = write_asm('dscan-roundtrip', asm + lines + suffix +
                        ['.globl _experiment_image_end', '_experiment_image_end:'])
    assert rebuilt == pack(old), 'disassembly round trip must preserve every word'
    save('source-blocks.json', blocks)
    save('source-lines.json', dict(lines=lines, starts=starts, suffix=suffix))
    export('dscan', original, pack(old), original['codeWords'])
    planner = HERE / 'raw/pmu/experiments.py'
    shutil.copy2(planner, RAW / 'planner.source.txt')
    save('input-pins.json', dict(words=PIN, wordsFile=sha(IMAGE / 'lexer-image.words'),
         manifest=sha(IMAGE / 'lexer-image.json'), planner=sha(planner),
         devAccepted=sha(CORPUS / 'dev-accepted.cat'),
         sourceFiles={str(p.relative_to(ROOT)): sha(p) for p in
                      [HERE / 'layout3.py', HERE / 'instrument.py', HERE / 'gap_driver.rs',
                       HERE / 'gap_usage.c', ROOT / 'showcase/lexer/common/src/lib.rs']}))
    print(f'{len(old)} words; {len(blocks)} blocks; exact round trip', flush=True)


def profile():
    blocks, source = read('source-blocks.json'), read('source-lines.json')
    lines = ['.text', '.p2align 2', '.globl _experiment_image', '_experiment_image:']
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
            if op(text) in ['tbz', 'tbnz']:
                args = text.split(None, 1)[1].rsplit(',', 1)[0]
                skip = 'Lcount_skip_' + str(ins['pc'])
                lines += [f'{INVERSE[op(text)]} {args}, {skip}', 'b ' + target(text), skip + ':']
            else:
                lines.append(text)
    lines += source['suffix'] + ['.globl _experiment_image_end', '_experiment_image_end:',
              f'.zerofill __DATA,__bss,_gap_counts,{8*len(blocks)},3', '.globl _gap_counts']
    write_asm('dscan-count', lines)
    run(['rustc', '--edition=2021', '--crate-type=rlib', '--crate-name=lexer_common',
         '-C', 'opt-level=3', '-C', 'target-cpu=native',
         ROOT / 'showcase/lexer/common/src/lib.rs', '-o', RAW / 'liblexer_common.rlib'],
        'profile-common')
    driver = (HERE / 'gap_driver.rs').read_text()
    driver = driver.replace('#[path = "../src/digest.rs"]',
                            '#[path = ' + json.dumps(str(HERE.parent / 'src/digest.rs')) + ']')
    driver = driver.replace('src.resize(n + 64, 0)', "src.resize(n + 64, b'\\n')")
    (RAW / 'count-driver.rs').write_text(driver)
    run(['clang', '-O3', '-Wall', '-Wextra', '-Werror', '-c', HERE / 'gap_usage.c',
         '-o', RAW / 'usage.o'], 'profile-usage')
    run(['rustc', '--edition=2021', '-C', 'opt-level=3', '-C', 'target-cpu=native',
         '--cfg', 'gap_private', '--cfg', 'gap_counts', '--extern',
         f'lexer_common={RAW / "liblexer_common.rlib"}',
         '-C', f'link-arg={RAW / "dscan-count.o"}', '-C', f'link-arg={RAW / "usage.o"}',
         '-C', 'link-arg=-lm', RAW / 'count-driver.rs', '-o', RAW / 'bin/dscan-count'],
        'profile-link', extra={'GAP_BLOCKS': str(len(blocks))})
    result = run([RAW / 'bin/dscan-count', '--counts', CORPUS / 'dev-accepted.cat'],
                 'profile-dev')
    counts = {int(a): int(b) for a, b in re.findall(r'^(\d+) (\d+)$', result, re.M)}
    assert set(counts) == set(range(len(blocks)))
    assert 'tokens=259741 refusals=0 consumed=1451061' in result
    save('dev-counts.json', counts)


def constrained_layout(blocks, text, starts, baseline, undecodable):
    """Keep the pinned planner's flow weights and greedy rule; join holes first.

    The frozen decoder supplies the holes, independently of LLVM's disassembly.
    The dscan checker accepts them only as whole, unchanged opaque blocks.
    """
    assert undecodable['oldSha256'] == PIN
    holes = set(undecodable['words'])
    opaque = [b['id'] for b in blocks if holes.intersection(
        range(b['oldStart'], b['oldStart']+b['words']))]
    for n in opaque:
        b = blocks[n]
        assert set(range(b['oldStart'], b['oldStart']+b['words'])) <= holes
        assert n+1 < len(blocks), 'opaque block needs its old fallthrough successor'
    weights = {(e['source'], e['target']): e['visits'] for e in baseline['edges']}
    chains = [[b['id']] for b in blocks]
    chain_of = {b['id']: chain for b, chain in zip(blocks, chains)}

    def join(source, target):
        left, right = chain_of[source], chain_of[target]
        if left is right or left[-1] != source or right[0] != target or right[0] == 0:
            return False
        left.extend(right)
        for node in right:
            chain_of[node] = left
        chains.remove(right)
        return True

    for n in opaque:
        assert join(n, n+1)
    for (source, target), visits in sorted(weights.items(), key=lambda x: -x[1]):
        if visits:
            join(source, target)
    entry = chain_of[0]
    rest = sorted([c for c in chains if c is not entry],
                  key=lambda c: (-sum(blocks[n]['visits'] for n in c), c[0]))
    order = [n for c in [entry]+rest for n in c]
    assert sorted(order) == list(range(len(blocks))) and order[0] == 0
    assert all(order[order.index(n)+1] == n+1 for n in opaque)
    changes = {**baseline, 'order': order, 'opaqueBlocks': opaque,
               'removedStaticBranches': 0, 'addedStaticBranches': 0,
               'invertedStaticBranches': 0, 'dynamicInstructionDelta': 0,
               'takenBefore': 0, 'takenAfter': 0,
               'chainHeads': sorted(c[0] for c in [entry]+rest
                                    if blocks[c[0]]['visits'] >= 100000)}
    labels = {label: b['id'] for b in blocks for ins in b['instructions']
              for label in ins['labels']}
    lines = []
    for j, node in enumerate(order):
        b = blocks[node]
        following = order[j+1] if j+1 < len(order) else None
        lines.append(f'Lpmu_layout_{node}:')
        chunk = text[starts[node]:starts[node+1]]
        last = b['instructions'][-1]['line']-starts[node]
        mnemonic, *args = chunk[last].split(None, 1)
        if mnemonic == 'b':
            changes['takenBefore'] += b['visits']
            changes['takenAfter'] += b['visits']
            if labels[args[0].strip()] == following:
                chunk[last] = ''
                changes['removedStaticBranches'] += 1
                changes['dynamicInstructionDelta'] -= b['visits']
                changes['takenAfter'] -= b['visits']
        elif mnemonic in INVERSE:
            target = labels[args[0].rsplit(',', 1)[-1].strip()]
            changes['takenBefore'] += weights[(node, target)]
            changes['takenAfter'] += weights[(node, target)]
            if following == target:
                operands = args[0].rsplit(',', 1)
                operands[-1] = f'Lpmu_layout_{node+1}'
                chunk[last] = INVERSE[mnemonic]+' '+','.join(operands)
                changes['invertedStaticBranches'] += 1
                changes['takenAfter'] += weights[(node, node+1)]-weights[(node, target)]
            elif following != node+1:
                chunk.insert(last+1, f'b Lpmu_layout_{node+1}')
                changes['addedStaticBranches'] += 1
                changes['dynamicInstructionDelta'] += weights[(node, node+1)]
                changes['takenAfter'] += weights[(node, node+1)]
        elif mnemonic != 'ret' and following != node+1:
            chunk.insert(last+1, f'b Lpmu_layout_{node+1}')
            changes['addedStaticBranches'] += 1
            changes['dynamicInstructionDelta'] += b['visits']
            changes['takenAfter'] += b['visits']
        lines.extend(chunk)
    return lines, changes


def layout():
    assert not (RAW / 'frozen.json').exists()
    spec = importlib.util.spec_from_file_location('layout2_planner', HERE / 'raw/pmu/experiments.py')
    planner = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(planner)
    assert sha(HERE / 'raw/pmu/experiments.py') == read('input-pins.json')['planner']
    blocks, source, counts = read('source-blocks.json'), read('source-lines.json'), read('dev-counts.json')
    for b in blocks:
        b['visits'] = counts[str(b['id'])]
    body, changes = planner.layout_function(blocks, source['lines'],
                         {int(k): v for k, v in source['starts'].items()}, INVERSE)
    assert changes['unresolvedEdgeWeights'] == 0, changes['unresolvedEdgeWeights']
    if V2:
        body, changes = constrained_layout(blocks, source['lines'],
                         {int(k): v for k, v in source['starts'].items()},
                         changes, read('undecodable.json'))
    # Emit all ordinary words literally, retaining only branch/ADR assembly.
    # Round-trip identity was checked before instrumentation or planning.
    old = words(json.loads((IMAGE / 'lexer-image.json').read_text()))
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
            assert node is not None
            actual[node].append(line)
            relocated.append(line if control(line) or op(line) == 'adr'
                             else f'.long 0x{by_label[old_label]:08x}')
            address += 4
    new_code = address//4
    data = write_asm('dscan-layout', ['.text', '.p2align 2', '.globl _experiment_image',
             '_experiment_image:'] + relocated + source['suffix'] +
             ['.globl _experiment_image_end', '_experiment_image_end:'])
    original = json.loads((IMAGE / 'lexer-image.json').read_text())
    assert data[4*new_code:] == pack(old)[4*original['codeWords']:]
    export('dscan-layout', original, data, new_code)
    rows, positions = [], [0]*len(blocks)
    for i, n in enumerate(changes['order']):
        positions[n] = i
    for b in blocks:
        before, after = [i['text'] for i in b['instructions']], actual[b['id']]
        old_op = op(before[-1])
        if len(after) == len(before)-1:
            edit = 'deleteJump'
        elif len(after) == len(before)+1:
            edit = 'insertJump'
        else:
            assert len(after) == len(before)
            edit = 'complement' if old_op != op(after[-1]) else 'unchanged'
        if b['id'] in changes.get('opaqueBlocks', []):
            assert edit == 'unchanged' and after == before
        rows.append(dict(id=b['id'], oldStart=b['oldStart'], words=b['words'],
                    newStart=labels[f'Lpmu_layout_{b["id"]}']//4, edit=edit,
                    terminatorBefore=before[-1], terminatorAfter=after[len(before)-1:]
                    if edit != 'deleteJump' else [], visits=b['visits']))
    certificate = dict(format='laser-layout-map-v1', status='UNPROVED', addressUnit='word32',
         oldSha256=PIN, newSha256=hashlib.sha256(data).hexdigest(),
         oldCodeWords=original['codeWords'], newCodeWords=new_code,
         oldEntry=0, newEntry=0, blocks=rows, order=changes['order'], positions=positions)
    # One block per line, with header and order on their own lines.
    header = {k: v for k, v in certificate.items() if k not in ['blocks', 'order', 'positions']}
    text = json.dumps(header)[:-1] + ',\n"blocks":[\n'
    text += ',\n'.join(json.dumps(row, separators=(',', ':')) for row in rows)
    text += '\n],\n"order":' + json.dumps(changes['order'])
    text += ',\n"positions":' + json.dumps(positions) + '\n}\n'
    (RAW / 'block-map.json').write_text(text)
    save('layout-accounting.json', changes)
    save('layout-assembly.json', dict(labels=labels, blocks=actual))
    save('frozen.json', {name: sha(RAW / name) for name in
         ['dscan.words', 'dscan-layout.words', 'dscan-layout.bin', 'block-map.json']})
    if V2:
        save('freeze-context.json', dict(utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
             profileSha256=sha(RAW / 'dev-counts.json'),
             decoderSha256=sha(RAW / 'undecodable.json'),
             sourceSha256=sha(HERE / 'layout3.py'),
             devAcceptedSha256=sha(CORPUS / 'dev-accepted.cat')))
    print(json.dumps({k: v for k, v in changes.items() if k not in ['edges', 'order', 'chainHeads']}, indent=2))


def build():
    # Both dscan images use the same regular adapter's explicit unproved path.
    for name in ['dscan', 'dscan-layout']:
        run(['cargo', 'build', '--offline', '--release', '--manifest-path',
             HERE.parent / 'Cargo.toml', '--bin', 'arm-d'], 'build-' + name,
            extra={'RUSTFLAGS': '-C target-cpu=native',
                   'ARM_D_UNPROVED_EXPERIMENT': '1',
                   'ARM_D_IMAGE': str(RAW / (name + '.json')),
                   'ARM_D_WORDS': str(RAW / (name + '.words')),
                   'CARGO_TARGET_DIR': str(RAW / 'd-target')})
        shutil.copy2(RAW / 'd-target/release/arm-d', RAW / 'bin' / name)
        run([RAW / 'bin' / name, '--image-info'], 'image-info-' + name)
    control_build()
    if V2:
        shutil.copy2(RAW / 'bin/dscan-layout', RAW.parent / 'bin/dscan-layout2')
    save('binaries.json', hashes())


def control_build():
    # Recompile the warm emitted C, with the current shared timing harness.
    warm = WARM / 'showcase/lexer/arm-c'
    sources = sorted((ROOT / 'showcase/lexer/arm-c/laser').rglob('*.lsr'))
    assert all(p.read_bytes() == (WARM / p.relative_to(ROOT)).read_bytes() for p in sources)
    candidates = [p.parent for p in (warm / 'target/release/build').glob('*/out/commands.txt')
                  if '"-mcpu=native"' in p.read_text()]
    assert len(candidates) == 1
    out = candidates[0]
    run(['clang', '-std=c11', '-O3', '-ffp-contract=off', '-mcpu=native', '-g', '-w',
         '-fno-strict-aliasing', '-DLSR_COUNT_ALLOC', '-c', out / 'bridge-O3.c',
         '-o', RAW / 'c.o'], 'control-clang')
    driver = '''use lexer_common::{LexOut, Token, Refusal};
extern "C" { fn arm_c_O3(src: *const u8, n: usize, t: *mut Token, cap: usize, r: *mut Refusal) -> LexOut; }
unsafe fn lex(src: *const u8, n: usize, t: *mut Token, cap: usize, r: *mut Refusal) -> LexOut { arm_c_O3(src,n,t,cap,r) }
fn main() { lexer_common::harness_main("arm-c-O3", lex) }
'''
    (RAW / 'c-driver.rs').write_text(driver)
    run(['rustc', '--edition=2021', '-C', 'opt-level=3', '-C', 'debuginfo=1',
         '-C', 'target-cpu=native', '--extern', f'lexer_common={RAW / "liblexer_common.rlib"}',
         '-C', f'link-arg={RAW / "c.o"}', '-C', 'link-arg=-lm',
         RAW / 'c-driver.rs', '-o', RAW / 'bin/c'], 'control-rustc')
    save('c-control.json', dict(source=str(out), executableSha256=sha(RAW / 'bin/c'),
         emittedC={str(p): sha(p) for p in [out / 'main.c', out / 'bridge-O3.c', out / 'commands.txt']},
         sourceHashes={str(p.relative_to(ROOT)): sha(p) for p in sources}))


def hashes():
    names = ['c', 'dscan', 'dscan-layout'] + (['dscan-layout-v1'] if V2 else [])
    return {n: sha(RAW / 'bin' / n) for n in names}


def equality(split):
    assert read('binaries.json') == hashes()
    args = ['node', ROOT / 'showcase/lexer/bench/same-spans.mjs',
            *[RAW / 'bin' / n for n in hashes()]]
    run([*args, '--split', split, '--corpus', CORPUS], 'equal-' + split)
    run([*args, '--input', CORPUS / (split + '.cat'), '--input',
         CORPUS / (split + '-accepted.cat')], 'equal-' + split + '-cats')
    if split == 'dev':
        for n in [n for n in hashes() if n != 'c']:
            run([RAW / 'bin' / n, '--goldens', ROOT / 'ladder/02-lexer/fixtures'], 'goldens-' + n)
        fixtures = sorted((ROOT / 'ladder/02-lexer/fixtures').glob('*/*.exact'))
        assert len(fixtures) == 32
        run([*args, *[x for p in fixtures for x in ['--input', p]]], 'equal-goldens')
        if not V2:
            run(['node', ROOT / 'showcase/lexer/bench/same-spans.mjs',
                 RAW / 'bin/c', RAW / 'bin/dscan-count', '--input', CORPUS / 'dev-accepted.cat'],
                'equal-profile-cat')
    save('checked-' + split + '.json', hashes())


def bench(session):
    for split in ['dev', 'heldout']:
        assert read('checked-' + split + '.json') == hashes()
    assert read('binaries.json') == hashes()
    names = ['c', 'dscan-layout-v1' if V2 else 'dscan', 'dscan-layout']
    if session == 2:
        names.reverse()
    out = RAW / f'session-{session}.jsonl'
    assert not out.exists() and not out.is_symlink()
    run(['node', ROOT / 'showcase/lexer/bench/run.mjs', *[RAW / 'bin' / n for n in names],
         '--input', CORPUS / 'dev-accepted.cat', '--input', CORPUS / 'heldout-accepted.cat',
         '--rounds', '9', '--iters', '50', '--warmup', '5', '--unofficial', '--out', out],
        f'session-{session}')


def summary():
    result = {}
    base = 'dscan-layout-v1' if V2 else 'dscan'
    for session in ([1] if V2 else [1, 2]):
        rows = [json.loads(s) for s in (RAW / f'session-{session}.jsonl').read_text().splitlines()]
        assert len(rows) == 54
        names = ['c', base, 'dscan-layout'] if session == 1 else ['dscan-layout', base, 'c']
        for i, row in enumerate(rows):
            assert 'error' not in row and row['official'] is False and row['batch'] == 1
            r = i//6
            assert row['round'] == r+1
            assert Path(row['binary']).name == names[(r+i%3)%3]
            assert row['iters'] == 50 and row['refusals'] == 0
            assert row['bytes'] == row['bytes_consumed']
            if Path(row['binary']).name != 'c':
                n = Path(row['binary']).name
                assert 'executableSha256=' + hashes()[n] in row['audit_stderr']
                assert 'imageSha256=' + read(n + '.json')['wordsSha256'] in row['audit_stderr']
        table = {}
        for split in ['dev', 'heldout']:
            group = [r for r in rows if Path(r['input']).name == split + '-accepted.cat']
            assert len({(r['tokens'], r['refusals'], r['bytes_consumed']) for r in group}) == 1
            ms = {n: [r['ns_median']/1e6 for r in group if Path(r['binary']).name == n]
                  for n in names}
            assert all(len(v) == 9 for v in ms.values())
            med = {n: statistics.median(v) for n, v in ms.items()}
            paired = [next(r['ns_median'] for r in group if r['round'] == k and
                           Path(r['binary']).name == 'dscan-layout') /
                      next(r['ns_median'] for r in group if r['round'] == k and
                           Path(r['binary']).name == base) for k in range(1, 10)]
            table[split] = dict(mediansMs=med, minMaxMs={n: [min(v), max(v)] for n, v in ms.items()},
                 baseOverC=med[base]/med['c'], layoutOverC=med['dscan-layout']/med['c'],
                 layoutOverBase=med['dscan-layout']/med[base], pairedLayoutOverBase=statistics.median(paired),
                 reductionPercent=100*(1-med['dscan-layout']/med[base]),
                 tokens=group[0]['tokens'], consumed=group[0]['bytes_consumed'])
        result[str(session)] = dict(table=table, first=rows[0]['timestamp_utc'],
              last=rows[-1]['timestamp_utc'], load1MinMax=[min(r['load_avg'][0] for r in rows),
              max(r['load_avg'][0] for r in rows)], successfulRows=len(rows))
    save('results.json', result)
    print(json.dumps(result, indent=2))


def main():
    global RAW, V2
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=['prepare', 'profile', 'layout', 'build', 'control', 'dev',
                                          'heldout', 'time', 'summary'])
    parser.add_argument('--session', type=int, choices=[1, 2])
    version = parser.add_mutually_exclusive_group()
    version.add_argument('--v1', action='store_true', help='replay the archived unconstrained experiment')
    version.add_argument('--v2', action='store_true', help='use the current constrained experiment (default)')
    args = parser.parse_args()
    if not args.v1:
        V2, RAW = True, RAW / 'v2'
    if args.action == 'control':
        control_build()
        save('binaries.json', hashes())
    elif args.action in ['dev', 'heldout']:
        equality(args.action)
    elif args.action == 'time':
        assert args.session
        bench(args.session)
    else:
        globals()[args.action]()


if __name__ == '__main__':
    main()
