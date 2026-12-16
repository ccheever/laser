"""Join local K and the needed definitions from unchanged vendor snapshots."""
from pathlib import Path
from collections import Counter
import re, sys

dst = Path(sys.argv[1])
prefix = 'pt' if Path('api.lsrk').is_file() else 'dg'
local = '\n'.join(p.read_text() for p in sorted(Path('.').glob('*.lsrk')))
# Only include reachable declarations. The shared UTF-8 module also holds
# unrelated Unicode case tables. Keep their large constants out of Pilot.
definitions = {}
names = r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)'
for path in sorted([*Path('vendor').rglob('*.lsrk'), *Path('shared-toml').glob('*.lsrk')]):
    k = re.sub(r'^(?:@export_abi|from .*?)\n', '', path.read_text(), flags=re.M)
    k = re.sub(r'^( +)', lambda m: '\t'*(len(m[1])//2), k, flags=re.M)
    starts = list(re.finditer(names,k,re.M))
    for i, m in enumerate(starts):
        assert m[1] not in definitions, m[1]
        end = starts[i+1].start() if i+1<len(starts) else len(k)
        definitions[m[1]] = k[m.start():end].replace('pub record ', 'record ')
pending = set(re.findall(r'\w+', local)) & definitions.keys()
used = set()
while pending:
    n = pending.pop()
    used.add(n)
    pending |= (set(re.findall(r'\w+',definitions[n])) & definitions.keys()) - used
src = ''.join(v+'\n' for k,v in definitions.items() if k in used)+local+'\n'
(dst/'port.lsrk').write_text(src)
src += Path('oracle/replay.lsrk').read_text()
for path in sorted(Path('oracle/private').glob('*.lsrk')):
    src += '\n' + path.read_text()
for i,call in enumerate(Path('oracle/vectors').read_text().splitlines()):
    src+=f'\npub fn test_{prefix}_vector_{i:03}() -> bool:\n\tfacets no_gc, fuel\n\treturn {call}\n'
duplicates = [n for n,c in Counter(re.findall(names,src,re.M)).items() if c>1]
assert not duplicates, duplicates
(dst/'replay.lsrk').write_text(src)
