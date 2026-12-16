"""Reconcile the saved per-file samples, source lines and survivor explanations."""
from collections import Counter, defaultdict
import csv
import hashlib
from pathlib import Path
from runpy import run_path


def read(file):
    with file.open(newline='') as stream:
        yield from csv.DictReader(stream, delimiter='\t')


def storage_samples(root):
    # Storage validates the old ledger as well as its replacement files
    # and checks the full input chain before naming the active samples.
    driver = root/'storage/oracle/collect_sweep.py'
    return run_path(str(driver))['verify']()


def review(root):
    from sweep_inputs import verify
    print('Verified fast samples',verify(root))
    groups = [root / row['group'] for row in read(root / 'GROUPS.tsv')]
    sources = {p for folder in groups for p in folder.glob('*.lsrk')}
    imports = root/'storage/imports.lsrk'
    if imports.is_file():
        assert all(line.startswith('from "') for line in imports.read_text().splitlines())
        sources.remove(imports)
    sources.update(p for p in (root / 'shared').rglob('*.lsrk') if p.name != 'probe.lsrk')
    pins = {root / row['file']: row for row in read(root / 'oracle/sweep-pins.tsv')}
    assert pins.keys() == sources, pins.keys() ^ sources
    records = defaultdict(Counter)
    survivors = Counter()
    notes = Counter()

    def key(row):
        return tuple(row[k] for k in ('file', 'line', 'was', 'became'))

    for folder in [root, *groups]:
        file = folder / 'mutation-survivors.tsv'
        if file.exists():
            for row in read(file):
                assert row['reason'].strip(), key(row)
                notes[key(row)] += 1
    sweeps = [p / 'oracle/mutation-sweep.tsv' for p in [root, *groups]]
    storage = storage_samples(root)
    historical = root/'storage/oracle/mutation-sweep.tsv'
    sweeps.extend(sorted((root/'storage/oracle/samples').glob('*.tsv')))
    sweeps.extend((root / 'shared').rglob('mutation-sweep.tsv'))
    for file in sweeps:
        if not file.exists():
            continue
        for row in read(file):
            source = root / row['file']
            if file == historical and source.stem in storage['refreshed']:
                continue
            line = int(row['line'])
            assert source in pins and line > 0, key(row)
            text = source.read_text().splitlines()[line - 1].strip()
            assert text == row['source'].strip(), key(row)
            if row['result'] == 'SURVIVED':
                survivors[key(row)] += 1
            else:
                assert row['result'] == 'refused', key(row)
            records[source][row['result']] += 1
    for stem, count in storage['samples'].items():
        source = root/'storage'/(stem+'.lsrk')
        assert sum(records[source].values()) == count, source
        assert pins[source]['compiler'] == storage['compiler'], source
    assert survivors == notes, (survivors - notes, notes - survivors)
    for source, row in pins.items():
        assert hashlib.sha256(source.read_bytes()).hexdigest() == row['source_sha256'], source
        assert len(row['compiler']) == 40 and int(row['compiler'], 16), source
        assert source in records, source
        assert records[source]['refused'] == int(row['refused']), source
        assert records[source]['SURVIVED'] == int(row['survived']), source
    print('K source files', len(pins), 'sample outcomes', dict(sum(records.values(), Counter())))


if __name__ == '__main__':
    review(Path(__file__).resolve().parents[1])
