#!/usr/bin/env python3
"""[inferred] Sample exact uninstrumented words using the existing profiler.

Samples are descriptive PC occupancy, not additive causal timing shares.
"""
import bisect
from collections import Counter
import json
import struct
import sys

import dscan

# [observed] Function boundaries recovered from shape's saved-link stores;
# names follow the frozen frame order (root is physically first).
FUNCTIONS = [(0, 'lex_spans'), (0x109c, 'trimmed_end'), (0x1390, 'space'),
             (0x13cc, 'at'), (0x1408, 'letter'), (0x148c, 'digit'),
             (0x14c8, 'declaration'), (0x1ac8, 'emit'), (0x1bb0, 'word'),
             (0x1c90, 'ident_end'), (0x1d98, 'vendor_end'),
             (0x2470, 'threshold_digit'), (0x24ac, 'number_overflows'),
             (0x28e4, 'frame'), (0x2958, 'template_end'), (0x2e54, 'hex'),
             (0x2f1c, 'punct'), (0x3200, 'scan_line')]


def group(pc):
    for low, high, name in [(0x130, 0x150, 'LF scan'),
                            (0x4420, 0x4460, 'LF scan'),
                            (0x1ca0, 0x1d84, 'identifier scans'),
                            (0x3480, 0x35d8, 'identifier scans'),
                            (0x3954, 0x3a1c, 'quote scan/escapes'),
                            (0x44a0, 0x451c, 'quote scan/escapes')]:
        if low <= pc < high:
            return name
    assert 0 <= pc < 4359*4, pc
    name = FUNCTIONS[bisect.bisect_right([p for p, _ in FUNCTIONS], pc)-1][1]
    return {'lex_spans': 'root remainder', 'scan_line': 'scan_line remainder'}.get(name, name)


def detail(pc):
    for low, high, name in [
        (0x3200, 0x337c, 'scan entry/spaces/comments/column'),
        (0x337c, 0x3478, 'identifier dispatch/vendor caller'),
        (0x35e8, 0x3940, 'numbers/overflow caller'),
        (0x3a40, 0x3b30, 'template caller'),
        (0x3b30, 0x3dfc, 'hex colors'),
        (0x3dfc, 0x42e4, 'punctuation/brackets'),
        (0x42e4, 0x4338, 'first/second token bookkeeping'),
        (0x4338, 0x4404, 'record emission/addresses/count'),
        (0x4404, 0x441c, 'scan loop/return')]:
        if low <= pc < high:
            return name
    return group(pc)


def summarize():
    result = {}
    for name in ['shape', 'dscan-all']:
        totals, details = Counter(), Counter()
        runs = []
        for i in range(3):
            text = (dscan.RAW / f'profile-{name}-{i}.log').read_text()
            assert '259741 tokens, 0 refusals, 1451061 consumed' in text
            assert 'failures=0' in text
            counts = Counter()
            for line in text.splitlines():
                fields = line.split()
                if len(fields) == 2 and all(f.isdigit() for f in fields):
                    pc, count = map(int, fields)
                    counts[group(pc)] += count
                    details[detail(pc)] += count
            totals.update(counts)
            runs.append(counts)
        result[name] = dict(samples=sum(totals.values()), counts=totals, runs=runs,
                            fractions={k: v/sum(totals.values()) for k, v in totals.items()},
                            details=details,
                            detail_fractions={k: v/sum(totals.values()) for k, v in details.items()})
        print(name, json.dumps(result[name], indent=2))
    dscan.write('profile-summary.json', result)


def main():
    if sys.argv[1:] == ['summary']:
        summarize()
        return
    for name in ['shape', 'dscan-all']:
        words = struct.unpack('<6105I', (dscan.RAW / (name + '.bin')).read_bytes())
        asm = '.text\n.p2align 2\n.globl _experiment_image\n_experiment_image:\n'
        asm += ''.join(f'.long 0x{w:08x}\n' for w in words)
        asm += '.globl _experiment_image_end\n_experiment_image_end:\n'
        path = dscan.RAW / (name + '-profile.s')
        path.write_text(asm)
        dscan.run(['cargo', 'build', '--offline', '--release', '--manifest-path',
                   dscan.HERE / 'Cargo.toml'], 'profile-build-' + name,
                  environment={'EXPERIMENT_ASM': str(path),
                               'CARGO_TARGET_DIR': str(dscan.RAW / 'profile-target')})
        binary = dscan.RAW / 'profile-target/release/arm-d-experiment'
        assert binary.read_bytes().count((dscan.RAW / (name + '.bin')).read_bytes()) == 1
        for i in range(3):
            label = f'profile-{name}-{i}'
            dscan.run([binary, '--profile', dscan.BENCH / 'raw/dev-accepted.cat'], label)
    summarize()


if __name__ == '__main__':
    main()
