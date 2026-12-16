"""Validate a fresh kmutate sweep against the reviewed equivalent edits."""
from collections import Counter
import os
import re
from pathlib import Path
import sys

out = Path(os.environ['EA_BUILD']) / 'scan'
files = Path('order').read_text().splitlines() + ['oracle/matrix.lsrk']
if sys.argv[1:]:
    assert set(sys.argv[1:]) <= set(files)
    files = sys.argv[1:]

def read(path):
    return [line.split('\t') for line in path.read_text().splitlines()[1:]]

expected = Counter()
for name, line, old, new, occurrence, reason in read(Path('mutation-survivors.tsv')):
    if name in files:
        assert reason
        expected[name, line, old, new, occurrence] += 1

actual = Counter()
summary = ['file\tseeded\trefused\ttimeout\tsurvived']
total = Counter()
for name in files:
    src = Path(name).read_text().splitlines()
    counts = Counter()
    edits = Counter()
    for row in read(out / (name.replace('/', '_') + '.tsv')):
        file, line, _, old, new, result, seconds, *source = row
        assert file == name and '\t'.join(source) == src[int(line)-1].strip(), row[:7]
        assert result in ('refused', 'SURVIVED'), row[:7]
        counts[result] += 1
        if result == 'SURVIVED':
            key = (file, line, old, new)
            edits[key] += 1
            actual[(*key, str(edits[key]))] += 1
    n = sum(counts.values())
    # kmutate enumerates candidates before sampling. Small modules have
    # fewer than 40 edits. Require every candidate in that case.
    log = (out / (name.replace('/', '_') + '.log')).read_text()
    m = re.search(r'(\d+) possible faults, trying (\d+); unchanged copy passed',log)
    assert m and n == int(m[2]) == min(40,int(m[1])), (name, counts)
    assert f'{n} seeded, {counts["refused"]} refused, 0 timed out, {counts["SURVIVED"]} SURVIVED' in log, name
    total.update(counts)
    summary.append(f"{name}\t{n}\t{counts['refused']}\t0\t{counts['SURVIVED']}")

report = '\n'.join(summary)+'\n'
(out/'mutation-results.tsv').write_text(report)
print(len(files), 'files', sum(total.values()), 'faults', dict(total))
assert actual == expected, ('unreviewed',actual-expected,'missing',expected-actual)
if not sys.argv[1:]:
    assert report == Path('mutation-results.tsv').read_text()
