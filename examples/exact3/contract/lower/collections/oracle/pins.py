"""Verify the sampled rows and the exact replay inputs without reseeding faults."""
from collections import Counter
import hashlib
import os
from pathlib import Path
import sys
import tempfile

from join import library, lower, order, src, stage

oracle = src / 'oracle'
table = oracle / 'mutation-pins.tsv'


def digest(data):
    return hashlib.sha256(data).hexdigest()


def bundle(root, files):
    # File names are relative to the checkout or temporary staging root.
    members = [(path.relative_to(root).as_posix(), digest(path.read_bytes()))
               for path in files if path.is_file()]
    assert members
    return digest(''.join(f'{name}\0{sha}\n' for name, sha in sorted(members)).encode())


def inputs():
    scripts = [src/'check.sh', src/'sources.txt', lower/'design_rows/oracle/deps.py']
    scripts += [oracle/(name+'.py') for name in ('check','focus','join','frontend','linked','plan')]
    scripts += [lower/'oracle'/(name+'.py') for name in
                ('cli','join','shared','linked_style','parity_report')]
    # Include the bytes supplied by the lead even if only selected
    # declarations from a dependency are kept in the final join.
    opened = set()
    def observe(event, args):
        if event == 'open' and isinstance(args[0], str) and args[0].endswith('.lsrk'):
            path = Path(args[0]).resolve()
            if lower in path.parents and src not in path.parents:
                opened.add(path)
    sys.addaudithook(observe)
    with tempfile.TemporaryDirectory(dir=os.environ.get('CARGO_TARGET_DIR')) as tmp:
        work = Path(tmp)
        stage(work)
        joined = library().encode()
        shared = bundle(work, work.glob('*.lsrk'))
    return dict(vectors=bundle(src, [oracle/'vectors.jsonl',oracle/'envelopes.jsonl']),
                tests=bundle(src, oracle.glob('*.lsrk')),
                scripts=bundle(lower, scripts),
                lead=bundle(lower, opened),
                shared=shared, joined=digest(joined),
                vendor=bundle(src, (src/'vendor').rglob('*')),
                style=digest((src/'vendor/kernel/style/api.lsrk').read_bytes()))


def verify():
    common = inputs()
    header, *pins = table.read_text().splitlines()
    fields = header.split('\t')
    assert fields == ['file','sha256','compiler','sample','rows',*common]
    samples = (oracle/'mutations.tsv').read_bytes().splitlines(keepends=True)[1:]
    notes = {tuple(line.split('\t')[:4]) for line in
             (src/'mutation-survivors.tsv').read_text().splitlines()[1:]}
    counts = Counter()
    files = [module+'.lsrk' for module in order]
    assert [row.split('\t')[0] for row in pins] == files
    for line in pins:
        pin = dict(zip(fields, line.split('\t')))
        name = pin['file']
        source = (src/name).read_bytes()
        rows = [r for r in samples if r.startswith((name+'\t').encode())]
        assert 0 < len(rows) <= 40
        expected = dict(sha256=digest(source), compiler=os.environ['K_PIN'],
                        rows=digest(b''.join(rows)), **common)
        changed = [key for key, value in expected.items() if pin.get(key) != value]
        if changed:
            sys.exit(f'{name} mutation pin mismatch in {", ".join(changed)}')
        for row in rows:
            _, number, _, old, new, result, _, code = row.decode().rstrip('\n').split('\t')
            assert source.splitlines()[int(number)-1].decode().strip() == code
            assert result in ('refused','timeout','SURVIVED')
            if result == 'SURVIVED':
                assert (name,number,old,new) in notes, row
            counts[result] += 1
    assert sum(counts.values()) == len(samples)
    print('mutation pins verified',len(files),'files',len(samples),'samples',dict(counts))


if __name__ == '__main__':
    verify()
