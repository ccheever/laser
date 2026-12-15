"""Verify shared sources and audit the actual joined program, including test drivers."""
import collections, json, os, re
from pathlib import Path
out=Path(os.environ['S'])
snapshots=sorted(p for p in Path('../../base/snapshot').iterdir() if p.is_dir() and p.name.isdigit())
matches={}
for path in Path('vendor/base').rglob('*.lsrk'):
    relative=path.relative_to('vendor/base')
    versions=[p.name for p in snapshots if (p/relative).exists() and (p/relative).read_bytes()==path.read_bytes()]
    print(path, 'snapshot', versions)
    assert snapshots[-1].name in versions, path
    matches[str(path)]=versions[-1]
assert matches
(out/'snapshots.json').write_text(json.dumps(matches))
for program in ['collection','wide']:
    code=(out/(program+'.lsrk')).read_text()
    names=collections.Counter(re.findall(r'^(?:pub )?(?:fn|record|const) (\w+)',code,re.M))
    assert names and all(n==1 for n in names.values()),names.most_common(5)
    assert not re.search(r'\bf32\b|Slice\[i64\]',code)
