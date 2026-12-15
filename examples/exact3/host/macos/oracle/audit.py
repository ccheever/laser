"""Join native K return markers to unmodified libtest cases by unique name."""
from collections import Counter, defaultdict
import csv
from pathlib import Path
import re
import sys


def audit(rust, work, log):
    raw = work / 'k-calls.tsv'
    if not raw.exists():
        return {'trace': 'no recorded completions'}
    calls = defaultdict(Counter)
    for line in raw.read_text().splitlines():
        case, op = line.split('\t')
        calls[case][op] += 1
    ran = re.findall(r'^test ([\w:]+) \.\.\. ok\s*$', log.read_text(errors='replace'), re.M)
    names = defaultdict(list)
    for name in ran:
        names[name.split('::')[-1]].append(name)
    rows = list(csv.DictReader(Path('coverage.csv').open()))
    cases = {}
    for row in rows:
        if row['kind'] != 'test':
            continue
        path = row['rust_path']
        source = (rust/path).read_text()
        cases[path] = re.findall(r'#\[test\]\s*(?:#\[[^\n]*\]\s*)*(?:pub )?fn (\w+)\(',source)
        assert len(cases[path])==source.count('#[test]'), path
    duplicates = Counter(name for group in cases.values() for name in group)
    lines = ['rust_path\tcase\tcompleted_calls']
    seen = 0
    complete = []
    for path, functions in cases.items():
        count = 0
        for fn in functions:
            entry = {}
            if len(names[fn])==1 and duplicates[fn]==1:
                entry = calls.get(names[fn][0],{})
            if entry:
                seen += 1
                count += 1
            detail = ' '.join(f'{op}={n}' for op,n in sorted(entry.items()))
            if not detail: detail = '""'
            lines.append(f'{path}\t{fn}\t{detail}')
        if functions and count==len(functions):
            complete.append(path)
    Path('oracle/cases.tsv').write_text('\n'.join(lines)+'\n')
    return dict(cases=len(lines)-1, observed=seen, all_observed=complete)


if __name__ == '__main__':
    print(audit(*map(Path,sys.argv[1:])))
