"""Check sweep provenance against each implementation and survivor note."""
from collections import Counter
import csv
from pathlib import Path

root = Path(__file__).resolve().parent
group = root.parent

def rows(path):
    with path.open(newline='') as stream:
        return list(csv.DictReader(stream, delimiter='\t'))

def key(row):
    return tuple(row[field] for field in ('file','line','was','became'))

def verify(directory):
    notes = rows(group / 'mutation-survivors.tsv')
    assert all(row['reason'].strip() for row in notes)
    accepted = Counter()
    totals = Counter()
    for filename in (group / 'sources.txt').read_text().split():
        source = (group / filename).read_text().splitlines()
        ledger = rows(directory / Path(filename).with_suffix('.tsv'))
        assert len(ledger) == (20 if filename == 'names.lsrk' else 40), filename
        for row in ledger:
            line = source[int(row['line'])-1].strip()
            assert row['file'] == filename and row['source'] == line, row
            assert row['was'] in line and row['result'] in ('refused','SURVIVED'), row
            totals[row['result']] += 1
            if row['result'] == 'SURVIVED':
                accepted[key(row)] += 1
    assert accepted == Counter(map(key, notes)), (accepted, notes)
    print(f"{sum(totals.values())} mutations, {totals['refused']} refused, {len(notes)} equivalent")

if __name__ == '__main__':
    verify(root / 'mutations')
