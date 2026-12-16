"""Combine original kmutate rows with subsequent runs of the same edits."""
import csv
import hashlib
import json
import sys
from collections import Counter
from pathlib import Path


def collect(work):
    with open('mutation-survivors.tsv') as stream:
        reasons = [r for r in csv.DictReader(stream, delimiter='\t') if r['seed']=='1']
    allowed = {(r['file'], r['line'], r['was'], r['became']) for r in reasons if r['reason'].strip()}
    assert len(allowed) == len(reasons)
    sources = {}
    edits = []
    for path in sorted(Path('.').glob('*.lsrk')):
        pin, digest = (work / path.with_suffix('.pin')).read_text().split()
        assert digest == hashlib.sha256(path.read_bytes()).hexdigest()
        with (work / path.with_suffix('.tsv')).open() as stream:
            rows = list(csv.DictReader(stream, delimiter='\t'))
        again = work / path.with_suffix('.again')
        results = {}
        if again.exists():
            for row in again.read_text().splitlines():
                idx, *statuses = row.split()
                assert int(idx) not in results and statuses
                results[int(idx)] = statuses
        assert len(rows) == 40
        counts = Counter()
        for i, row in enumerate(rows):
            assert row['file'] == path.name and row['result'] in ('refused', 'SURVIVED')
            attempts = results.pop(i, [])
            assert bool(attempts) == (row['result'] == 'SURVIVED'), (path, i)
            assert set(attempts) <= {'refused', 'rejected', 'SURVIVED'}
            key = tuple(row[field] for field in ('file', 'line', 'was', 'became'))
            if 'SURVIVED' in attempts:
                assert key in allowed, key
                allowed.remove(key)
                final = 'equivalent'
            else:
                final = 'refused'
            edits.append(dict(row, recheck=' '.join(attempts), final=final))
            counts[final] += 1
            if attempts:
                counts['rechecked'] += 1
        assert not results
        sources[path.name] = dict(compiler_pin=pin, sha256=digest, seeded=len(rows), **counts)
    assert not allowed, allowed
    with open('mutation-sweep.tsv', 'w') as stream:
        writer = csv.DictWriter(stream, fieldnames=list(edits[0]), delimiter='\t', lineterminator='\n')
        writer.writeheader()
        writer.writerows(edits)
    summary = dict(seed=1, seeded=len(edits), rechecked=sum(bool(r['recheck']) for r in edits),
                   final=Counter(r['final'] for r in edits), sources=sources)
    Path('mutation-summary.json').write_text(json.dumps(summary, indent=2)+'\n')
    print(summary['final'])


if __name__ == '__main__':
    collect(Path(sys.argv[1]))
