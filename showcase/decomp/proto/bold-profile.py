#!/usr/bin/env python3
"""Parity-only B1 path counts and raw-reference copy-ablation analysis."""
import argparse
from collections import Counter
import hashlib
import json
import math
from pathlib import Path
import struct

HERE = Path(__file__).resolve().parents[1]


def counts():
    base = HERE / 'bench/raw/generated'
    manifest = json.loads((base / 'manifest.json').read_text())
    rows = []
    for entry in manifest['entries']:
        if entry['set'] != 'parity':
            continue
        data = (base / Path(entry['path']).name).read_bytes()
        assert hashlib.sha256(data).hexdigest() == entry['sha256']
        cursor, count = 8, Counter()
        for _ in range(struct.unpack_from('<I', data, 4)[0]):
            n, cap = struct.unpack_from('<II', data, cursor)
            cursor += 8
            src = data[cursor:cursor+n]
            cursor += n
            pos = out = 0
            while pos < n:
                token = src[pos]
                pos += 1
                lit = token >> 4
                count['tokens'] += 1
                shortcut = lit < 15 and pos <= max(n-17, 0) and out < max(cap-32, 0)
                if lit == 15:
                    count['literal_extensions'] += 1
                    while True:
                        byte = src[pos]
                        pos += 1
                        lit += byte
                        count['literal_extension_bytes'] += 1
                        if byte != 255:
                            break
                pos += lit
                out += lit
                count['literal_bytes'] += lit
                if pos == n:
                    count['final_tokens'] += 1
                    break
                off = int.from_bytes(src[pos:pos+2], 'little')
                pos += 2
                length = (token & 15) + 4
                if length == 19:
                    count['match_extensions'] += 1
                    while True:
                        byte = src[pos]
                        pos += 1
                        length += byte
                        count['match_extension_bytes'] += 1
                        if byte != 255:
                            break
                assert 0 < off <= out and out + length <= cap
                count['match_bytes'] += length
                count['small_matches' if off < 16 else 'wide_matches'] += 1
                count['shortcut_literal' if shortcut else 'generic_literal'] += 1
                if shortcut and length < 19 and off >= 8:
                    count['shortcut_complete'] += 1
                elif cap-out-length >= 32 and off >= 16:
                    count['match_wild32'] += 1
                    count['match_wild32_iterations'] += (length+31)//32
                elif cap-out-length >= 16 and off < 16:
                    count[f'small_offset_{off}'] += 1
                else:
                    count['match_exact'] += 1
                count['match_length_lt19' if length < 19 else 'match_length_ge19'] += 1
                out += length
            assert pos == n and out == cap
        assert cursor == len(data)
        rows.append({**{k: entry[k] for k in ['name', 'file', 'level', 'block', 'sha256']},
                     'counts': dict(count)})
    return rows


def analyze(paths):
    rows = [json.loads(line) for path in paths for line in path.read_text().splitlines()]
    assert any(row['type'] == 'complete' and row['failures'] == 0 for row in rows)
    summary = [row for row in rows if row['type'] == 'summary']
    assert summary and all(row['set'] == 'parity' for row in summary)
    gm = lambda xs: math.exp(sum(math.log(x) for x in xs)/len(xs))
    tables = []
    for level in ['fast', 'hc9']:
        for block in ['all', '64k', 'whole']:
            group = [r for r in summary if r['level'] == level and
                     (block == 'all' or r['block'] == block)]
            ratios, shares, controls = [], [], []
            for name in sorted({r['name'] for r in group}):
                times = {r['arm']: r['ns_median'] for r in group if r['name'] == name}
                ratios.append(times['d-words']/times['b-safe'])
                t = [times[f'b-mask{i}'] for i in range(8)]
                share = [t[0]/t[7]]
                for bit in range(3):
                    share.append(sum((1/6 if bin(mask).count('1') == 1 else 1/3) *
                                     (t[mask | 1 << bit]-t[mask]) for mask in range(8)
                                     if not mask & 1 << bit)/t[7])
                shares.append(share)
                controls.append(t[7]/times['b-safe'])
            tables.append(dict(level=level, block=block, words_over_safe=gm(ratios),
                               shares=[sum(s[i] for s in shares)/len(shares) for i in range(4)],
                               fullmask_over_safe=gm(controls)))
    return tables


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=['count', 'analyze'])
    parser.add_argument('inputs', nargs='*', type=Path)
    parser.add_argument('--out', required=True, type=Path)
    args = parser.parse_args()
    if args.mode == 'count':
        assert not args.inputs
        result = counts()
    else:
        assert args.inputs
        result = analyze(args.inputs)
    args.out.write_text(json.dumps(result, indent=2) + '\n')


if __name__ == '__main__':
    main()
