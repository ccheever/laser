"""Check saved samples against this exact set of implementation files."""
import csv
from collections import Counter
from pathlib import Path


def sample():
    rows = []
    sizes=set()
    files = sorted(Path('.').glob('*.lsrk'))
    for src in files:
        lines = src.read_text().splitlines()
        with (Path('oracle/sweep') / src.with_suffix('.tsv')).open() as stream:
            faults = list(csv.DictReader(stream, delimiter='\t'))
        assert faults
        sizes.add(len(faults))
        for fault in faults:
            assert fault['file'] == src.name
            assert lines[int(fault['line']) - 1].strip().startswith(fault['source']), fault
            assert fault['result'] in ('refused','SURVIVED'), fault
        rows.extend(faults)
    def key(r):
        return r['file'],r['line'],r['was'],r['became']
    with open('mutation-survivors.tsv') as stream:
        explained=[key(r) for r in csv.DictReader(stream,delimiter='\t') if r['reason'].strip()]
    assert explained == [key(r) for r in rows if r['result']=='SURVIVED']
    assert len(sizes)==1
    return dict(explained=len(explained),command='bash oracle/sweep.sh ' + ' '.join(p.stem for p in files),
                sample_per_file=sizes.pop(), seed=41, files=len(files),
                seeded=len(rows), results=Counter(r['result'] for r in rows))


def coverage(tree):
    with open('coverage.csv') as stream:
        ledger = list(csv.DictReader(stream))
    with open('../GROUPS.tsv') as stream:
        owner, = [r for r in csv.DictReader(stream, delimiter='\t') if r['group']=='policy']
    assert sorted(owner['paths'].split(',')) == sorted(r['rust_path'] for r in ledger)
    counts = {}
    for row in ledger:
        n = len((tree / row['rust_path']).read_bytes().splitlines())
        assert n == int(row['rust_lines']) and int(row['rung']) <= 2
        group = counts.setdefault(row['rung'], dict(files=0, lines=0))
        group['files'] += 1
        group['lines'] += n
    return counts
