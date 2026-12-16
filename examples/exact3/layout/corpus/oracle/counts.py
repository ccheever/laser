"""Refresh tables of handwritten scaffolding and current file-level claims."""
import csv
from collections import Counter
from pathlib import Path


def read(path,sep=','):
    return list(csv.DictReader(Path(path).read_text().splitlines(),delimiter=sep))


def insert(path,start,end,value):
    p=Path(path)
    s=p.read_text()
    p.write_text(s[:s.index(start)]+value.rstrip()+'\n\n'+s[s.index(end,s.index(start)):])


groups=read('GROUPS.tsv','\t')
rows=[]
for g in [*groups, {'group': 'shared'}]:
    name=g['group']
    path=Path('.') if name=='frames' else Path(name)
    if name == 'shared':
        sources = [path/'check.sh', path/'mutate.sh', *(path/'tests').rglob('*.lsrk')]
    elif (path/'coverage.csv').exists():
        sources = [path/'check.sh', *(path/'oracle').rglob('*')]
    else:
        continue
    counts=Counter()
    for source in sources:
        if source.suffix not in ['.sh','.js','.mjs','.py','.rs','.lsrk']: continue
        cat='scripts'
        if source.suffix=='.lsrk': cat='replay'
        if source.suffix=='.rs':
            cat='Rust oracle'
            if source.stem.endswith('_adapter') or 'adapter' in source.parts or source.stem in ['adapter','legacy_adapter','solve','project','pack','ranges','tree','viewport','gutter','margins']:
                cat='Rust bridge'
        counts[cat]+=len(source.read_bytes().splitlines())
    rows.append(f"| {name} | {counts['Rust bridge']:,} | {counts['Rust oracle']:,} | {counts['replay']:,} | {counts['scripts']:,} |")
insert('README.md','## Scaffolding','The full command also runs',"""## Scaffolding

Physical lines under each oracle directory and its launcher follow. The
frames scripts include the root driver. The shared row counts sibling
tests and both shared launchers. Rust packing code is counted once with
the bridge. Scripts include inline Rust probe strings. Generated
bindings and vector data are excluded. No harness lines earn port credit.
Run `python3 -B oracle/counts.py` from this directory to refresh both tables.

| Group | Rust bridge | Rust oracle | K replay | Scripts |
|---|---:|---:|---:|---:|
"""+'\n'.join(rows))
from scope import coverage
result=coverage(groups)
rows=[]
for rung,c in result['rungs'].items():
    rows.append(f"| {rung} | {c['files']} | {c['lines']:,} |")
tot=sum(row['lines'] for row in result['rungs'].values())
rows.append(f"| Total | {result['scope']} | {tot:,} |")
summary=', '.join(f"{row['files']} {name} ({row['lines']:,} lines)" for name,row in sorted(result['status'].items()))
insert('REPORT.md','| Highest rung','## Group results',"""| Highest rung | Files | Rust lines |
|---|---:|---:|
"""+'\n'.join(rows)+'\n\nCoverage by status includes '+summary+'.\n\nEach source or test appears in one group only. The root coverage table\ncontains frames. Every other table is under the named directory. Rung 2\non a partial row applies to the described behavior only.')
