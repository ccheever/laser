#!/usr/bin/env python3
"""Independent block/CFG, deployed-byte, pool, original-layout and guard checks.

@ref LLP 0002.003#36-benchmark-discipline — check the ordinary artifacts before handoff.
"""
import importlib.util
import json
from pathlib import Path
import re
import struct
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
RAW = HERE.parent
ROOT = HERE.parents[5]
sys.path.insert(0, str(HERE.parents[1]))
import instrument


def run(argv):
    result = subprocess.run(list(map(str, argv)), cwd=ROOT, capture_output=True, text=True)
    assert result.returncode == 0, (argv, result.stdout, result.stderr)
    return result.stdout


def symbols(path):
    return {fields[2]: int(fields[0], 16) for line in run(['nm', '-n', path]).splitlines()
            if len(fields := line.split()) == 3 and re.fullmatch('[0-9a-f]+', fields[0])}


def linked_bytes(path):
    labels = symbols(path)
    start, end = labels['_experiment_image'], labels['_experiment_image_end']
    data, pos = path.read_bytes(), 32
    assert struct.unpack_from('<I', data)[0] == 0xfeedfacf
    for _ in range(struct.unpack_from('<I', data, 16)[0]):
        kind, size = struct.unpack_from('<II', data, pos)
        if kind == 0x19:
            for j in range(struct.unpack_from('<I', data, pos+64)[0]):
                section = pos+72+80*j
                address, length, offset = struct.unpack_from('<QQI', data, section+32)
                if address <= start < end <= address+length:
                    return data[offset+start-address:offset+end-address]
        pos += size
    raise AssertionError('no complete linked core')


def instructions(lines):
    return [re.sub(r'\s+', ' ', line.strip()) for line in lines
            if re.match(r'^[a-z][a-z0-9.]*($|\s)', line.strip())]


def is_branch(text):
    op = text.split()[0]
    return op in ['b', 'bl', 'blr', 'br', 'ret', 'cbz', 'cbnz', 'tbz', 'tbnz'] or op.startswith('b.')


def check_blocks(row):
    source = RAW / ('v2promo' if row['base'] == 'v2-copy' else 'regstate')
    base = 'v2' if row['base'] == 'v2-copy' else row['base']
    blocks = json.loads((source / ('gap-'+base+'-blocks.json')).read_text())
    labels = {label: b['id'] for b in blocks for ins in b['instructions'] for label in ins['labels']}
    labels.update({'Lpmu_layout_'+str(b['id']): b['id'] for b in blocks})
    chunks = re.split(r'^Lpmu_layout_(\d+):\n', (HERE/(row['name']+'.s')).read_text(), flags=re.M)
    actual = {int(chunks[i]): instructions(chunks[i+1].splitlines()) for i in range(1, len(chunks), 2)}
    assert set(actual) == {b['id'] for b in blocks}
    physical = {node: (f['order'][i+1] if i+1 < len(f['order']) else None)
                for f in row['change']['functions'] for i, node in enumerate(f['order'])}
    inverse = {'b.eq': 'b.ne', 'b.ne': 'b.eq', 'b.hs': 'b.lo', 'b.lo': 'b.hs',
               'b.hi': 'b.ls', 'b.ls': 'b.hi', 'b.ge': 'b.lt', 'b.lt': 'b.ge',
               'b.gt': 'b.le', 'b.le': 'b.gt', 'cbz': 'cbnz', 'cbnz': 'cbz',
               'tbz': 'tbnz', 'tbnz': 'tbz'}
    def target(text):
        return labels[text.split(None, 1)[1].rsplit(',', 1)[-1].strip()]
    def destination(tail, node):
        if tail:
            assert len(tail) == 1 and tail[0].split()[0] == 'b'
            return target(tail[0])
        return physical[node]
    for b in blocks:
        node = b['id']
        before = [i['text'] for i in b['instructions']]
        after = actual[node]
        assert [s for s in before if not is_branch(s)] == [s for s in after if not is_branch(s)], node
        control = [s for s in after if is_branch(s)]
        last = before[-1]
        op = last.split()[0]
        if op in inverse:
            new_op = control[0].split()[0]
            assert new_op in [op, inverse[op]]
            assert control[0].split(None, 1)[1].rsplit(',', 1)[0] == last.split(None, 1)[1].rsplit(',', 1)[0] or op.startswith('b.')
            observed = (target(control[0]), destination(control[1:], node))
            expected = (target(last), node+1)
            assert observed == (expected if new_op == op else expected[::-1]), (node, observed, expected)
        elif op == 'b':
            assert destination(control, node) == target(last)
        elif op in ['bl', 'ret']:
            assert control[0] == last
            if op == 'bl':
                assert destination(control[1:], node) == node+1
            else:
                assert len(control) == 1
        else:
            assert destination(control, node) == node+1
    return len(blocks)


def main():
    manifests = [r for p in sorted(HERE.glob('*trace-layout*-images.json')) for r in json.loads(p.read_text())]
    results = []
    for row in manifests:
        name = row['name']
        blocks = check_blocks(row)
        obj, binary = HERE/(name+'.o'), HERE/'bins'/name
        packed = instrument.object_text(obj)
        assert linked_bytes(binary) == packed
        source = RAW / ('v2promo' if row['base'] == 'v2-copy' else 'regstate')
        base = 'v2' if row['base'] == 'v2-copy' else row['base']
        pool = [int(s, 0) for s in re.findall(r'^\.long (\S+)$', (source/('gap-'+base+'.s')).read_text(), re.M)]
        code_end = symbols(obj)['_experiment_code_end']
        assert packed[code_end:] == struct.pack('<%dI' % len(pool), *pool)
        disassembly = run(['xcrun', 'llvm-objdump', '--macho', '--disassemble', '--no-show-raw-insn', obj])
        code = [m[2] for line in disassembly.splitlines() if (m := re.match(r'\s*([0-9a-f]+):\s+(.*)', line)) and int(m[1],16) < code_end]
        assert not any(re.search(r'\bsp\b', s) for s in code)
        results.append(dict(name=name, checkedBlocks=blocks, coreBytes=len(packed), poolBytes=4*len(pool), linkedExact=True, noSP=True))
        print(name, 'blocks/CFG/linked/pool/SP: PASS', blocks, 'blocks')
    assert linked_bytes(HERE/'bins/v2-copy') == instrument.object_text(HERE/'v2-copy.o')

    with tempfile.TemporaryDirectory(prefix='layout2-check-') as temporary:
        temporary = Path(temporary)
        spec = importlib.util.spec_from_file_location('pmu_experiments', RAW/'pmu/experiments.py')
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        module.OUT = temporary
        def build(base, name, lines, changes):
            assembly, obj = temporary/(name+'.s'), temporary/(name+'.o')
            assembly.write_text('\n'.join(lines)+'\n')
            run(['clang', '-c', assembly, '-o', obj])
            assert instrument.object_text(obj) == instrument.object_text(RAW/'pmu/experiments'/(name+'.o'))
            return dict(name=name, identicalOriginalPMUWords=True)
        module.build = build
        module.trace_layout()
        print('Original PMU layout regression: 2/2 byte-identical cores')
        winners = json.loads((HERE/'winners.json').read_text())
        for i, row in enumerate(winners):
            output = HERE/('studio-a-'+row['name']+'.jsonl')
            for kind in ['file', 'symlink']:
                existing = temporary/(str(i)+'-'+kind)
                if kind == 'file':
                    existing.write_text('preserved evidence\n')
                else:
                    existing.symlink_to(temporary/'absent')
                command = row['timingCommand'].replace(str(output.relative_to(ROOT)), str(existing))
                result = subprocess.run(['sh', '-c', command], cwd=ROOT, capture_output=True, text=True)
                assert result.returncode != 0 and not result.stdout and not result.stderr
                if kind == 'file':
                    assert existing.read_text() == 'preserved evidence\n'
        print('Winner overwrite guards:', 2*len(winners), 'regular-file/dangling-symlink refusals')
    with (HERE/'artifact-checks.json').open('x') as stream:
        json.dump(dict(images=results, originalPMUCores=2, guardRefusals=2*len(winners)), stream, indent=2)
        stream.write('\n')


if __name__ == '__main__':
    main()
