#!/usr/bin/env python3
"""A table-removal control on PARITY, adding no table to any candidate.

@ref LLP 0002.003#118-s4-the-route — decision 7 retains canonical pool bytes.
This isolates one scalar range implementation's penalty on the same PARITY
shape/lowering. It is not an exact causal decomposition of V2's different code.
"""
import re
import struct

import image
import instrument
import optimize
import parity
import parity_recipes as recipes
import v2retune


def build(name='parity-ranges'):
    with parity.raw_at(parity.RAW):
        m, code, fs = instrument.load_generated('gap-parity-loop-cache')
    sites = {0x1944: ('word', 'ldrb w13, [x1, x12]', 13, 12),
             0x19b4: ('letter', 'ldrb w3, [x1, x14]', 3, 14),
             0x2f8c: ('word', 'ldrb w3, [x1, x7]', 3, 7),
             0x3070: ('letter', 'ldrb w3, [x1, x3]', 3, 3)}
    live, _ = optimize.liveness(code)
    changes = {}
    for pc, (kind, expected, dst, src) in sites.items():
        assert code[pc] == expected, (pc, code[pc])
        assert 32 not in live[pc+4], pc
        prefix = f'Lv2ranges_{pc:x}_'
        ranges = [(65, 90), (97, 122)]+([(48, 57)] if kind == 'word' else [])
        body = []
        for i, (low, high) in enumerate(ranges):
            body += [f'cmp x{src}, #{low}', f'b.lo {prefix}next{i}',
                     f'cmp x{src}, #{high}', f'b.ls {prefix}yes', f'{prefix}next{i}:']
        body += ([f'cmp x{src}, #95', f'cset x{dst}, eq'] if kind == 'word' else [f'mov x{dst}, #0'])
        body += [f'b {prefix}done', f'{prefix}yes:', f'mov x{dst}, #1', f'{prefix}done:']
        changes[pc] = body
    with parity.raw_at(parity.RAW):
        image.emit(m, code, fs, name+'-expanded', changes)
        m, code, fs = instrument.load_generated(name+'-expanded')
    original = dict(code)
    recipes.cleanup(code, fs, True)
    # Delete the two old identifier tables, retaining only the original bytes.
    pool_start = m['codeWords']*4
    data = struct.pack('<%dI' % len(m['words']), *[int(w, 0) for w in m['words']])
    canonical = (parity.RAW / 'v2.bin').read_bytes()[-312:]
    assert data[pool_start:pool_start+312] == canonical
    assert all(image.target(pc, t) < pool_start+312 for pc, t in code.items()
               if image.mnemonic(t) == 'adr'), 'live identifier-table address'
    for pc, text in list(original.items()):
        if image.mnemonic(text) == 'adr' and image.target(pc, text) >= pool_start+312:
            assert not code[pc]
            original[pc] = ''  # Do not emit byte-label aliases for deleted tables.
    m['words'] = m['words'][:m['codeWords']+78]
    recipes.emit(name, code, original, m, fs)
    v2retune.pool_check(name)
    (parity.RAW / (name+'-sites.json')).write_text(__import__('json').dumps(sites, indent=2)+'\n')
