"""Verify the inputs and outcomes of the latest two independent samples."""
from collections import Counter
import csv
import hashlib
import json
from pathlib import Path

manifest = Path('oracle/sweep-manifest.json')
fresh = {'text.lsrk', 'codec.lsrk'}


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def rows(path):
    with open(path) as f:
        return list(csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE))


def snapshot(pin):
    inputs = ['modules', *Path('modules').read_text().split(), 'oracle/vectors.txt',
              'oracle/replay.lsrk', 'oracle/pins.lsrk', 'oracle/probe.py',
              'oracle/check.py', 'oracle/audit.py',
              'oracle/codec_probe.py', 'oracle/adapter/limits.rs']
    records = ['oracle/independent.tsv', 'oracle/sweep-pins.tsv',
               'oracle/sweep-inputs.tsv', 'mutation-survivors.tsv']
    return dict(compiler=pin, sampled=sorted(fresh), seed=1, maximum=40,
                inputs={p: digest(p) for p in inputs},
                records={p: digest(p) for p in records})


def verify_sweeps(pin):
    recorded = json.loads(manifest.read_text())
    actual = snapshot(pin)
    assert recorded == actual, 'independent sweep inputs or results changed'
    files = {p.name for p in Path('.').glob('*.lsrk') if p.name != 'types.lsrk'}
    pins = {r['file']: r['compiler_pins'] for r in rows('oracle/sweep-pins.tsv')}
    assert pins.keys() == files and all(pins[name] == pin for name in fresh)
    inputs = {r['file']: r for r in rows('oracle/sweep-inputs.tsv')}
    vendors = ''.join(f"{f}\t{digest(f)}\n" for f in sorted(Path('vendor').rglob('*.lsrk')))
    for name in fresh:
        entry = inputs[name]
        assert entry['compiler'] == pin and entry['implementation_sha256'] == digest(name)
        assert entry['provider_sha256'] == hashlib.sha256(vendors.encode()).hexdigest()
        columns = '\t'.join(list(entry.values())[:-1])
        assert hashlib.sha256(columns.encode()).hexdigest() == entry['input_sha256']
    results = rows('oracle/independent.tsv')
    assert Counter(r['file'] for r in results) == {name: 40 for name in files}

    def key(r):
        return tuple(r[k] for k in ('file', 'line', 'was', 'became'))

    explained = {key(r) for r in rows('mutation-survivors.tsv') if r['equivalence'].strip()}
    counts = {'current': Counter(), 'historical': Counter()}
    for row in results:
        status = row['result']
        assert status == 'refused' or (status == 'SURVIVED' and key(row) in explained), row
        group = 'current' if row['file'] in fresh else 'historical'
        counts[group][status] += 1
    return dict(manifest_sha256=digest(manifest), sampled=sorted(fresh),
                compiler_pins=pins, results=counts)
