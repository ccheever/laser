#!/usr/bin/env python3
"""Map existing block inventories to linked PCs using zero-byte assembler labels.

@ref LLP 0002.003#36-benchmark-discipline — use deployed addresses, not stale labels.
"""
import bisect
from collections import defaultdict
import json
from pathlib import Path
import re
import subprocess

HERE = Path(__file__).resolve().parent
SOURCE = HERE.parent / 'regstate'


def command(argv):
    with (HERE / 'attribution-commands.jsonl').open('a') as stream:
        stream.write(json.dumps(list(map(str, argv))) + '\n')
    with (HERE / 'attribution-stderr.log').open('a') as errors:
        return subprocess.check_output(list(map(str, argv)), text=True, stderr=errors)


def text_bytes(path):
    text = command(['otool', '-s', '__TEXT', '__text', path])
    return ''.join(''.join(line.split()[1:]) for line in text.splitlines()
                   if re.match(r'^[0-9a-f]{16}\s', line))


def block_map(image):
    source = SOURCE / ('gap-' + image + '.s')
    blocks = json.loads((SOURCE / ('gap-' + image + '-blocks.json')).read_text())
    starts = {b['instructions'][0]['line']: b['id'] for b in blocks}
    assembly = HERE / (image + '-block-map3.s')
    lines = []
    for line, text in enumerate(source.read_text().splitlines()):
        if line in starts:
            lines.append(f'Lpmu_block_{starts[line]}:')
        lines.append(text)
    for block in blocks:
        lines.append(f'.globl _pmu_block_{block["id"]}\n.set _pmu_block_{block["id"]},Lpmu_block_{block["id"]}')
    content = '\n'.join(lines) + '\n'
    if assembly.exists():
        assert assembly.read_text() == content
    else:
        with assembly.open('x') as stream:
            stream.write(content)
    obj = assembly.with_suffix('.o')
    command(['clang', '-c', assembly, '-o', obj])
    original = SOURCE / ('gap-' + image + '.o')
    if image == 'arm-c':
        original = HERE.parent / 'gap-arm-c.o'
    elif image == 'parity-ranges':
        original = HERE.parent / 'v2promo/gap-parity-ranges.o'
    assert text_bytes(obj) == text_bytes(original), image + ': label insertion changed words'
    symbols = {}
    for line in command(['nm', '-n', obj]).splitlines():
        match = re.fullmatch(r'([0-9a-f]+) [tT] (\S+)', line)
        if match:
            symbols[match[2]] = int(match[1], 16)
    anchor = '_f_lex_spans' if image == 'arm-c' else '_experiment_image'
    linked = next(int(line.split()[0], 16) for line in (HERE / (image+'-symbols.txt')).read_text().splitlines()
                  if re.fullmatch(r'[0-9a-f]+ [tT] ' + anchor, line))
    delta = linked - symbols[anchor]
    for block in blocks:
        block['address'] = symbols['_pmu_block_' + str(block['id'])] + delta
    counts = dict(map(lambda s: map(int, s.split()), (SOURCE / ('gap-'+image+'-counts.txt')).read_text().splitlines()))
    for block in blocks:
        block['visits'] = counts[block['id']]
    blocks.sort(key=lambda b: b['address'])
    return blocks


def main():
    rows = json.loads((HERE / 'analysis-r1.json').read_text())
    maps = {image: block_map(image) for image in ['arm-c', 'tables-scavenge', 'ranges-predicates', 'parity-ranges']}
    with (HERE / 'block-maps.json').open('x') as stream:
        json.dump(maps, stream, indent=2)
    results = []
    for row in rows:
        blocks = maps[row['image']]
        addresses = [b['address'] for b in blocks]
        sums = defaultdict(lambda: defaultdict(int))
        for address, values in row['pcs'].items():
            pc = int(address, 16)
            index = bisect.bisect_right(addresses, pc) - 1
            if index < 0:
                continue
            block = blocks[index]
            if pc >= block['address'] + 4 * len(block['instructions']):
                continue
            for event, value in values.items():
                sums[block['id']][event] += value
        top = sorted(sums, key=lambda b: -sums[b]['Cycles'])
        block_ids = {b['id']: b for b in blocks}
        result = dict(run=row['run'], image=row['image'], group=row['group'],
                      blocks=[dict(block_ids[b], counters=dict(sums[b]),
                          cycle_share=sums[b]['Cycles']/row['totals']['Cycles']) for b in top])
        results.append(result)
        if row['group'] == 'dispatch':
            print(row['run'])
            for b in result['blocks'][:12]:
                print(' block',b['id'], hex(b['address']), 'cycles%',round(100*b['cycle_share'],2),
                      'visits',b['visits'],b['instructions'][0]['labels'])
                print('  ' + '; '.join(i['text'] for i in b['instructions'])[:500])
    with (HERE / 'attribution-r1.json').open('x') as stream:
        json.dump(results, stream, indent=2)


if __name__ == '__main__':
    main()
