"""Verify fixed-vector mutation evidence against exactly the inputs used."""
import argparse
import csv
import hashlib
import json
from pathlib import Path
import re
import shutil

core = Path(__file__).resolve().parents[1]
ledger = core/'shared/sweeps'


def client(name):
    """One Wasm test driver and its vectors, independent of unrelated clients."""
    source = (core/'shared/wasm.mjs').read_text()
    head = source[:source.index("if (name === '")]
    start = source.index(f"if (name === '{name}')")
    end = source.index('\n}\n', start) + 3
    return (head + source[start:end]).encode()


def inputs(out, name):
    """Read the actual generated siblings, including transitive imports."""
    files = {'shared/check.mjs': client(name)}
    for suffix in ['.txt', '-input.txt']:
        file = 'oracle/base/' + name + suffix
        files[file] = (core/file).read_bytes()
    queue = [name + '_test.lsrk']
    while queue:
        file = 'shared/' + queue.pop()
        if file in files:
            continue
        data = (out/file).read_bytes()
        files[file] = data
        queue.extend(re.findall(r'^from "(\w+\.lsrk)" import ', data.decode(), re.M))
    assert f'shared/{name}.lsrk' in files
    return files


def fingerprints(out, name):
    material = inputs(out, name)
    for f in ['compiler-pin', 'compiler-pair']:
        material[f] = (out/f).read_bytes()
    return {f: hashlib.sha256(data).hexdigest() for f, data in material.items()}


def prepare(out, name, job):
    for file, data in inputs(out, name).items():
        target = job/'source'/file
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
    for file in ['compiler-pin', 'compiler-pair']:
        shutil.copyfile(out/file, job/file)


def record(out, name, job):
    for file, data in inputs(out, name).items():
        assert (job/'source'/file).read_bytes() == data, file
    for f in ['compiler-pin', 'compiler-pair']:
        assert (job/f).read_bytes() == (out/f).read_bytes(), f
    log = (job/'run.log').read_text()
    assert 'unchanged copy passed' in log
    with (job/'audit.tsv').open() as stream:
        rows = list(csv.DictReader(stream, delimiter='\t'))
    assert 0 < len(rows) <= 40
    assert f'{len(rows)} seeded,' in log and '0 timed out' in log
    edits = []
    for row in rows:
        assert Path(row['file']).name == name + '.lsrk'
        assert row['result'] in ('refused', 'SURVIVED'), row
        edits.append([int(row['line']),row['was'],row['became'],row['result']])
    receipt = {'inputs': fingerprints(out, name),
               'audit_sha256': hashlib.sha256((job/'audit.tsv').read_bytes()).hexdigest()}
    ledger.mkdir(exist_ok=True)
    header = json.dumps(receipt, sort_keys=True, indent=2)
    body = ',\n'.join('    '+json.dumps(row) for row in edits)
    (ledger/(name+'.json')).write_text(header[:-2] + ',\n  "edits": [\n' + body + '\n  ]\n}\n')


def verify(out, name):
    receipt = json.loads((ledger/(name+'.json')).read_text())
    actual = fingerprints(out, name)
    if actual != receipt['inputs']:
        changed = sorted(k for k in actual.keys() | receipt['inputs'].keys()
                         if actual.get(k) != receipt['inputs'].get(k))
        raise SystemExit(f'Stale sweep for {name}: {changed}')
    lines = (out/'shared'/(name+'.lsrk')).read_text().splitlines()
    notes = (core/'shared/mutation-survivors.tsv').read_text().splitlines()
    refused = 0
    edits = receipt['edits']
    assert edits
    for line, old, new, result in edits:
        assert 1 <= line <= len(lines) and old in lines[line-1], (line,old)
        if result == 'refused':
            refused += 1
        else:
            assert result == 'SURVIVED'
            key = f'{name}.lsrk\t{line}\t{old}\t{new}\t'
            assert any(n.startswith(key) and n[len(key):].strip() for n in notes), key
    print(f'{name} fixed-vector sweep verified, {refused}/{len(edits)} refused, '
          f'{len(edits)-refused} documented')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('out', type=Path)
    actions = parser.add_mutually_exclusive_group()
    actions.add_argument('--prepare', nargs=2, metavar=('NAME','JOB'))
    actions.add_argument('--record', nargs=2, metavar=('NAME','JOB'))
    args = parser.parse_args()
    if args.prepare:
        name, job = args.prepare
        prepare(args.out, name, Path(job))
    elif args.record:
        name, job = args.record
        record(args.out, name, Path(job))
        verify(args.out, name)
    else:
        receipts = sorted(ledger.glob('*.json'))
        assert receipts, 'missing shared mutation receipts'
        for path in receipts:
            verify(args.out, path.stem)
