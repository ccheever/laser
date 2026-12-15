"""Consolidate kmutate output, refusing timeouts and unexplained survivors."""
from pathlib import Path
import sys


root = Path(sys.argv[1])
known = set()
for line in Path('mutation-survivors.tsv').read_text().splitlines()[1:]:
    file, num, old, new, reason = line.split('\t')
    assert reason
    known.add((file, num, old, new))

trials = []
survivors = []
for file in Path('join').read_text().splitlines():
    table = root / (Path(file).stem + '.tsv')
    header, *rows = table.read_text().splitlines()
    assert rows or 'fn ' not in Path(file).read_text(), file
    for line in rows:
        path, num, _, old, new, result, _, src = line.split('\t', 7)
        assert path == file and src == Path(path).read_text().splitlines()[int(num)-1].strip()
        assert result in ('refused', 'SURVIVED'), line
        if result == 'SURVIVED':
            assert (file, num, old, new) in known, line
            survivors.append(line)
        trials.append(line)
(root / 'mutation-audit.tsv').write_text('\n'.join([header, *trials]) + '\n')
print(f'{len(trials)} seeded, {len(trials)-len(survivors)} refused, {len(survivors)} explained')
