#!/usr/bin/env python3
"""Summarize recorded counters and samples; this never opens held-out inputs.

@ref LLP 0002.003#36-benchmark-discipline — instruction counts and time samples are distinct evidence.
"""
import collections
import json
import pathlib
import re
import statistics

import image


def profile():
    manifest, code, fs = image.load_image()
    bs = image.blocks(code, fs)
    raw = image.RAW
    counts = {int(a): int(b) for a, b in (line.split() for line in (raw / 'block-counts.txt').read_text().splitlines())}
    samples = {int(a): int(b) for a, b in (line.split() for line in (raw / 'pc-samples.txt').read_text().splitlines())}
    weights = {}
    for i, (start, end) in enumerate(bs):
        for pc in range(start, end, 4):
            weights[pc] = counts.get(i, 0)
    categories = {pc: image.classify(pc, text, next(f for f in fs if f['start'] <= pc < f['end'])) for pc, text in code.items()}
    # Recover address-materialized private slots instead of mislabelling them as public accesses.
    for pc, text in code.items():
        if text.startswith('mov x17, #') and code.get(pc+4) == 'add x17, x6, x17':
            if code.get(pc+8, '').startswith(('ldr', 'str')):
                categories[pc] = categories[pc+4] = 'private_address'
                categories[pc+8] = 'private_memory'
    result = dict(bytes=1451061, tokens=259741, code_words=manifest['codeWords'],
                  instructions=sum(weights.values()), samples=sum(samples.values()), functions=[])
    dynamic = collections.Counter()
    sampled = collections.Counter()
    static = collections.Counter()
    for f in fs:
        dc, sc, tc = collections.Counter(), collections.Counter(), collections.Counter()
        for pc in range(f['start'], f['end'], 4):
            cat = categories[pc]
            dc[cat] += weights[pc]
            sc[cat] += samples.get(pc, 0)
            tc[cat] += 1
        dynamic.update(dc)
        sampled.update(sc)
        static.update(tc)
        result['functions'].append(dict(function=f['name'], start=f['start'], end=f['end'],
            calls=weights[f['start']], instructions=sum(dc.values()), samples=sum(sc.values()),
            dynamic=dict(dc), sampled=dict(sc), static=dict(tc)))
    result.update(dynamic=dict(dynamic), sampled=dict(sampled), static=dict(static))
    (raw / 'profile-summary.json').write_text(json.dumps(result, indent=2)+'\n')
    for f in sorted(result['functions'], key=lambda f: -f['samples']):
        print(f"{f['function']:20} {f['calls']:8} calls {f['instructions']:12} instructions {100*f['instructions']/result['instructions']:5.1f}% {f['samples']:6} samples {100*f['samples']/result['samples']:5.1f}%")
    print('Causes: static / dynamic / samples')
    for cat in static:
        print(cat, static[cat], dynamic[cat], sampled[cat], f"{100*sampled[cat]/result['samples']:.1f}%")
    print('Instruction/byte', result['instructions']/result['bytes'], 'instruction/token', result['instructions']/result['tokens'])


def timings(path):
    rows = [json.loads(line) for line in path.read_text().splitlines()]
    groups = collections.defaultdict(list)
    for r in rows:
        assert r.get('official') is False and 'error' not in r
        assert (r['tokens'], r['refusals'], r['bytes_consumed']) == (259741, 0, 1451061)
        groups[pathlib.Path(r['binary']).name].append(r['ns_median']/1e6)
    for name, times in groups.items():
        print(name, 'rounds', len(times), 'median_ms', statistics.median(times), 'min_ms', min(times), 'max_ms', max(times))


def static_arms():
    result = {}
    for arm in ('arm-b', 'arm-c'):
        dis = image.run(['xcrun', 'llvm-objdump', '--macho', '--disassemble',
                         '--no-show-raw-insn', str(image.RAW / 'bins' / arm)])
        (image.RAW / f'{arm}.dis').write_text(dis)
        functions, name = {}, None
        for line in dis.splitlines():
            if line.endswith(':') and not re.match(r'^\s*[0-9a-f]+:', line):
                name = line[:-1]
                functions.setdefault(name, 0)
            elif re.match(r'^\s*[0-9a-f]+:', line) and name:
                functions[name] += 1
        if arm == 'arm-b':
            selected = {k: v for k, v in functions.items() if any(s in k for s in
                ('lexer_arm_b3lex', 'lexer_arm_b8template', 'lexer_common16number_overflows'))}
        else:
            selected = {k: v for k, v in functions.items() if k == '_arm_c_O3' or k.startswith('_f_')}
        total = sum(selected.values())
        result[arm] = dict(instructions=total, functions=selected,
                           words_per_token=total/259741, words_per_byte=total/1451061)
        print(arm, total, 'static core words')
    (image.RAW / 'bc-static.json').write_text(json.dumps(result, indent=2)+'\n')


if __name__ == '__main__':
    import sys
    if len(sys.argv) == 2 and sys.argv[1] == '--static':
        static_arms()
    elif len(sys.argv) == 2:
        timings(pathlib.Path(sys.argv[1]))
    else:
        profile()
