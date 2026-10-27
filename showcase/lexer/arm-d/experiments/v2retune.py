#!/usr/bin/env python3
"""Retune the exact V2 words, without Lean, receipts, new pools or an allocator.

@ref LLP 0002.003#118-s4-the-route — decision 7 keeps the canonical pool.
@ref LLP 0002.003.001#7-the-unproved-parity-screen — decision 15 measures V2 first.
All generated data lives in ignored raw/v2retune; every timed binary is checked.
"""
import argparse
import collections
import hashlib
import json
from pathlib import Path
import re
import shutil
import statistics
import struct
import subprocess

import gap_analyze
import image
import instrument
import parity
import parity_cache
import parity_recipes as recipes
import parity_schedule

HERE, ROOT, OLD = image.HERE, image.ROOT, image.RAW
RAW = OLD / 'v2retune'
PIN = 'f2821ad4d1a0ba8bc2c304db3b90a34c610c00fdf5e5c9f6ee9ae92b56d7c7cf'
STEPS = ['v2', 'routing', 'newline', 'addresses', 'state', 'flags', 'immediates', 'loop-cache']
TIMED = ['arm-c', 'v2-reference', *STEPS, 'parity-loop-cache']
parity.RAW = RAW


def write(name, value):
    (RAW / name).write_text(json.dumps(value, indent=2)+'\n')


def frames():
    return {f['name']: f for f in json.loads((RAW / 'v2-frames.json').read_text())['frames']}


def pool_check(name):
    with parity.raw_at(RAW):
        m, code, fs = instrument.load_generated('gap-'+name)
    data = instrument.object_text(RAW / f'gap-{name}-count-source.o')
    pin = json.loads((HERE.parent / 'image/s4v2/lexer-image.json').read_text())
    original = struct.pack('<8324I', *[int(w, 0) if isinstance(w, str) else w for w in pin['words']])
    pool = original[pin['codeWords']*4:]
    assert len(pool) == 312 and data[m['codeWords']*4:] == pool, name
    assert all(image.target(pc, t) < len(data) for pc, t in code.items()
               if image.mnemonic(t) == 'adr'), name
    (RAW / (name+'.bin')).write_bytes(data)
    record = dict(codeWords=m['codeWords'], words=len(data)//4,
                  imageSha256=hashlib.sha256(data).hexdigest(),
                  poolSha256=hashlib.sha256(pool).hexdigest(), poolBytes=309, paddingBytes=3,
                  functions=fs)
    write(name+'-image.json', record)
    return data


def init():
    (RAW / 'bins').mkdir(parents=True, exist_ok=True)
    parity.stamp('START 2026-10-27T07:23:59Z (date -u); hard stop 12:23:59Z')
    for src, dst in [('arm-b', 'arm-b'), ('gap-arm-c', 'arm-c'),
                     ('gap-arm-c-count', 'arm-c-count')]:
        shutil.copy2(OLD / 'bins' / src, RAW / 'bins' / dst)
    for suffix in ('.s', '-blocks.json', '-counts.txt', '-counts.err', '-dynamic.json'):
        shutil.copy2(OLD / f'gap-arm-c{suffix}', RAW / f'gap-arm-c{suffix}')
    sibling = ROOT.parent / 'sc-s4meas/showcase/lexer/arm-d/experiments/raw/lite'
    if not (RAW / 'v2-frames.json').exists():
        shutil.copy2(sibling / 'v2-recipe.json', RAW / 'v2-frames.json')
    if not (RAW / 'bins/v2-reference').exists():
        shutil.copy2(sibling / 'bins/v2-recipe', RAW / 'bins/v2-reference')
    # Rebuild the core from the deployed pin; borrowed metadata supplies labels
    # and home names only. It never supplies the candidate instruction words.
    pin = json.loads((HERE.parent / 'image/s4v2/lexer-image.json').read_text())
    words = [int(w, 0) if isinstance(w, str) else w for w in pin['words']]
    packed = struct.pack('<8324I', *words)
    assert len(words) == 8324 and pin['codeWords'] == 8246
    assert hashlib.sha256(packed).hexdigest() == PIN
    fs = frames()
    labels = {f['start']: f['name'] for f in fs.values()}
    assert len(labels) == 18 and labels[0] == 'lex_spans'
    out = ['.text', '.p2align 2', '.globl _experiment_image', '_experiment_image:']
    for i, word in enumerate(words):
        if i*4 in labels:
            label = '_ir_'+labels[i*4]
            out += ['.globl '+label, label+':']
        if i == pin['codeWords']:
            out += ['.globl _experiment_code_end', '_experiment_code_end:']
        out.append(f'.long {word}')
    out += ['.globl _experiment_image_end', '_experiment_image_end:']
    (RAW / 'gap-v2.s').write_text('\n'.join(out)+'\n')
    assert pool_check('v2') == packed
    # Also test round-trip disassembly/relocation, the path used by rewrites.
    with parity.raw_at(RAW):
        m, code, positions = instrument.load_generated('gap-v2')
        for f in positions:
            assert f['name'] in fs and fs[f['name']]['start'] == f['start']
            link = 'str x30, [x6, #0x%x]' % fs[f['name']]['link']
            sites = [pc for pc in range(f['start'], f['end'], 4) if code[pc] == link]
            assert sites == ([28] if f['name'] == 'lex_spans' else [f['start']]), f
        image.emit(m, code, positions, 'gap-v2-roundtrip', {})
    assert pool_check('v2-roundtrip') == packed
    shutil.copy2(RAW / 'gap-v2.s', RAW / 'v2-pinned-words.s')
    shutil.copy2(RAW / 'gap-v2-roundtrip.s', RAW / 'gap-v2.s')
    write('inputs.json', dict(inputSha256=parity.digest(parity.CAT), inputBytes=parity.CAT.stat().st_size,
          head=subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip(),
          sourceImageSha256=PIN, framesSha256=parity.digest(RAW / 'v2-frames.json'),
          metadataSource=str(sibling / 'v2-recipe.json'), referenceSource=str(sibling / 'bins/v2-recipe')))
    # Preserve PARITY's exact ordinary/counter control for same-session comparison.
    for suffix in ('', '-count'):
        shutil.copy2(OLD / 'parity/bins' / ('loop-cache'+suffix), RAW / 'bins' / ('parity-loop-cache'+suffix))
    for suffix in ('.s', '-blocks.json', '-counts.txt', '-counts.err', '-dynamic.json'):
        shutil.copy2(OLD / 'parity' / ('gap-loop-cache'+suffix), RAW / ('gap-parity-loop-cache'+suffix))
    parity.stamp('exact V2 words and disassemble/reassemble round trip match '+PIN)


def build(names):
    for name in names:
        pool_check(name)
        parity.build(name)
        linked_check(name)


def linked_check(name):
    """Compare the executable's complete core extent with the assembled words."""
    binary = RAW / 'bins' / name
    symbols = {}
    for line in image.run(['nm', '-n', str(binary)]).splitlines():
        fields = line.split()
        if len(fields) == 3 and fields[2] in ('_experiment_image', '_experiment_image_end'):
            symbols[fields[2]] = int(fields[0], 16)
    start, end = symbols['_experiment_image'], symbols['_experiment_image_end']
    data = binary.read_bytes()
    assert struct.unpack_from('<I', data)[0] == 0xfeedfacf
    pos = 32
    for _ in range(struct.unpack_from('<I', data, 16)[0]):
        kind, size = struct.unpack_from('<II', data, pos)
        if kind == 0x19:
            for j in range(struct.unpack_from('<I', data, pos+64)[0]):
                sec = pos+72+80*j
                address, length, offset = struct.unpack_from('<QQI', data, sec+32)
                if address <= start < end <= address+length:
                    extent = data[offset+start-address:offset+end-address]
                    expected = (RAW / ('v2' if name == 'v2-reference' else name)).with_suffix('.bin').read_bytes()
                    assert extent == expected, name
                    write(name+'-linked.json', dict(executableSha256=parity.digest(binary),
                          imageSha256=hashlib.sha256(extent).hexdigest(), bytes=len(extent)))
                    print(name+': complete linked core matches assembled words', flush=True)
                    return
        pos += size
    raise ValueError('no section contains the complete core')


def load(name):
    with parity.raw_at(RAW):
        return instrument.load_generated('gap-'+name)


def route():
    m, original, fs = load('v2')
    code = dict(original)
    recipes.cleanup(code, fs, True)
    recipes.emit('routing', code, original, m, fs)


def newline():
    import v2retune_recipes as port
    m, original, fs = load('v2')
    code = dict(original)
    port.newline(code, fs)
    recipes.cleanup(code, fs, True)
    recipes.emit('newline', code, original, m, fs)


def addresses():
    import v2retune_recipes as port
    m, original, fs = load('newline')
    code = dict(original)
    print('shared emit payloads', port.output_address(code, fs))
    for _ in range(4):
        print('indexed addressing folds', port.indexed_addresses(code, fs))
        recipes.cleanup(code, fs, True)
    recipes.emit('addresses', code, original, m, fs)


def rewrite(step):
    if step == 'routing': route()
    elif step == 'newline': newline()
    elif step == 'addresses': addresses()
    elif step == 'state': parity_cache.build(frames=frames(), functions=frames().keys())
    elif step == 'flags': recipes.flags()
    elif step == 'immediates': recipes.immediates()
    elif step == 'loop-cache': parity_schedule.hoist('immediates', 'loop-cache', frames=frames())
    else: raise ValueError(step)
    pool_check(step)


def manifest():
    rows = [dict(name=n, binary=str(parity.checked(n).relative_to(ROOT)),
                 sha256=parity.digest(parity.checked(n))) for n in TIMED]
    write('binaries.json', rows)
    (RAW / 'SHA256SUMS').write_text(''.join(r['sha256']+'  '+r['binary']+'\n' for r in rows))
    path = RAW.relative_to(ROOT)
    harness = 'node showcase/lexer/bench/run.mjs '
    opts = (' --input showcase/lexer/bench/raw/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out ')
    commands = ['#!/bin/sh', 'set -eu', '# Run from repository root on quiet Studio A.',
                f'shasum -a 256 -c {path}/SHA256SUMS']
    for session, order in [(1, rows), (2, list(reversed(rows)))]:
        commands.append(harness+' '.join(r['binary'] for r in order)+opts+f'{path}/studio-a-table-{session}.jsonl')
    (RAW / 'rerun-interleaved.sh').write_text('\n'.join(commands)+'\n')
    (RAW / 'rerun-interleaved.sh').chmod(0o755)


def private_roles(name, frame_data):
    roles = {}
    for f in frame_data.values():
        for h in f['homes']:
            roles[h['offset']] = ('inout_pointer_home' if h['indirect'] else
                                  'assigned_register_home' if h['reg'] is not None else 'other_local_home')
        for offset in f['temporaries']:
            roles[offset] = 'evaluation_slot'
        for offset in range(f['frame']+8*len(f['homes']), min(f['results'] or f['temporaries']), 8):
            roles[offset] = 'buffer_descriptor'
        for offset in [*f['results'], f['link']]:
            roles[offset] = 'result_link'
    total = collections.Counter()
    functions = collections.defaultdict(collections.Counter)
    with parity.raw_at(RAW):
        blocks = gap_analyze.load(name)
    for block in blocks:
        for ins in block['instructions']:
            text = gap_analyze.normalized(ins['text'])
            match = re.search(r'\[x6(?:, #(0x[0-9a-f]+|\d+))?\]', text)
            if match and text.startswith(('ldr', 'str')):
                offset = int(match[1] or '0', 0)
                role = roles.get(offset, 'host_save' if offset < 80 else 'other')
                total[role] += block['visits']
                functions[block['function']][role] += block['visits']
    return dict(total=dict(total), functions=dict(functions))


def call_graph(name):
    with parity.raw_at(RAW):
        blocks = gap_analyze.load(name)
    labels = {label: ins['function'] for block in blocks for ins in block['instructions']
              for label in ins['labels']}
    calls = collections.defaultdict(collections.Counter)
    for block in blocks:
        for ins in block['instructions']:
            text = gap_analyze.normalized(ins['text'])
            if text.startswith('bl '):
                calls[block['function']][labels[text.split()[-1]]] += block['visits']
    return dict(calls)


def summary():
    result = dict(timings={}, images={}, counts={}, attribution={})
    for name in STEPS:
        result['images'][name] = json.loads((RAW / (name+'-image.json')).read_text())
    for name in ['arm-c', *STEPS, 'parity-loop-cache']:
        result['counts'][name] = json.loads((RAW / ('gap-'+name+'-dynamic.json')).read_text())
        assert result['counts'][name]['executableSha256'] == parity.digest(parity.checked(name+'-count'))
        assert not any(result['counts'][name]['external'].values())
        parity.attribution(name)
        result['attribution'][name] = json.loads((RAW / (name+'-attribution.json')).read_text())
    for session in (1, 2):
        groups = collections.defaultdict(list)
        rows = list(map(json.loads, (RAW / f'table-{session}.jsonl').read_text().splitlines()))
        for row in rows:
            assert row['official'] is False and 'error' not in row and row['batch'] == 1
            assert (row['bytes_consumed'], row['tokens'], row['refusals']) == (1451061, 259741, 0)
            name = Path(row['binary']).name
            assert parity.digest(parity.checked(name)) in row['audit_stderr'], name
            groups[name].append(row['ns_median']/1e6)
        assert set(groups) == set(TIMED) and all(len(xs) == 9 for xs in groups.values())
        c = statistics.median(groups['arm-c'])
        v2 = statistics.median(groups['v2'])
        result['timings'][str(session)] = {
            n: dict(ms=statistics.median(xs), minimum=min(xs), maximum=max(xs),
                    ratio=statistics.median(xs)/c, ratioV2=statistics.median(xs)/v2)
            for n, xs in groups.items()}
    # Match GAP's arithmetic/address split for each function as well as totals.
    def categories(name, function=None):
        data = result['attribution'][name]
        if function is None:
            return data['total']
        values = dict(data['functions'].get(function, {}))
        address = data['address_slice']['functions'].get(function, 0)
        values['arithmetic'] = values.get('arithmetic', 0)-address
        values['address_arithmetic'] = address
        return values
    def difference(a, b):
        return {k: a.get(k, 0)-b.get(k, 0) for k in a.keys() | b.keys()}
    final, reference = 'loop-cache', 'parity-loop-cache'
    a, b = result['attribution'][final], result['attribution'][reference]
    result['differenceByClass'] = difference(categories(final), categories(reference))
    result['differenceByFunction'] = {
        f: difference(categories(final, f), categories(reference, f))
        for f in a['functions'].keys() | b['functions'].keys()}
    assert sum(result['differenceByClass'].values()) == sum(
        sum(v.values()) for v in result['differenceByFunction'].values())
    old_frames = {f['name']: f for f in json.loads((OLD / 'shape-all-base.json').read_text())['frames']}
    result['privateRoles'] = {final: private_roles(final, frames()), reference: private_roles(reference, old_frames)}
    result['calls'] = {n: call_graph(n) for n in (final, reference)}
    for n in (final, reference):
        assert sum(result['privateRoles'][n]['total'].values()) == result['attribution'][n]['total']['private_memory']
    result['cycles'] = {}
    for session in (1, 2):
        path = RAW / f'cycles-{session}.jsonl'
        if not path.exists():
            continue
        groups = collections.defaultdict(list)
        for row in map(json.loads, path.read_text().splitlines()):
            assert row['official'] is False and row['iterations'] == 50
            assert row['executableSha256'] == parity.digest(parity.checked(row['name']))
            assert (row['consumed'], row['tokens'], row['refusals']) == (1451061, 259741, 0)
            groups[row['name']].append(row)
        assert all(len(rows) == 9 for rows in groups.values())
        result['cycles'][str(session)] = {}
        for name, rows in groups.items():
            software = result['counts'][name]['instructions']
            result['cycles'][str(session)][name] = dict(
                cycles=statistics.median(r['cycles']/50 for r in rows),
                processInstructions=statistics.median(r['instructions']/50 for r in rows),
                ipc=statistics.median(software/(r['cycles']/50) for r in rows),
                instructionExcess=statistics.median(r['instructions']/50/software-1 for r in rows))
    write('results.json', result)
    print('| Step | Instructions | Insns/byte | Session 1 ms [range] | /c | /V2 | Session 2 ms [range] | /c | /V2 |')
    print('|---|---:|---:|---:|---:|---:|---:|---:|---:|')
    for name in TIMED:
        count = result['counts'].get(name)
        cells = [name, str(count['instructions']) if count else 'same V2',
                 f"{count['per_byte']:.4f}" if count else 'same V2']
        for session in ('1', '2'):
            t = result['timings'][session][name]
            cells.extend([f"{t['ms']:.3f} [{t['minimum']:.3f}–{t['maximum']:.3f}]",
                          f"{t['ratio']:.3f}×", f"{t['ratioV2']:.3f}×"])
        print('| '+' | '.join(cells)+' |')


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('action', choices=['init', 'rewrite', 'build', 'verify', 'count', 'bench',
                                     'manifest', 'summary', 'stamp', 'cycles', 'linked'])
    p.add_argument('names', nargs='*')
    p.add_argument('--session', type=int, default=1)
    p.add_argument('--label', default='table')
    a = p.parse_args()
    if a.action == 'init': init()
    elif a.action == 'build': build(a.names)
    elif a.action == 'verify': parity.verify(a.names)
    elif a.action == 'bench': parity.bench(a.names, a.session, a.label)
    elif a.action == 'manifest': manifest()
    elif a.action == 'summary': summary()
    elif a.action == 'stamp': parity.stamp(' '.join(a.names))
    elif a.action == 'cycles': parity.cycles(a.names, a.session)
    else:
        for name in a.names:
            {'rewrite': rewrite, 'count': parity.count, 'linked': linked_check}[a.action](name)
