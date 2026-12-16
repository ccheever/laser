"""Keep only the direct K tests that reach this file, plus its stock vectors."""
from pathlib import Path
import sys
from group import definition, calls
from join import join

name=sys.argv[1]
source=''.join(join())
affected={m[1] for m in definition.finditer(Path(name).read_text())}
refs={m[1]:set(calls.findall(m[0])) for m in definition.finditer(source)}
while True:
    more={key for key,args in refs.items() if args & affected}-affected
    if not more: break
    affected.update(more)
def keep(m):
    if m[1].startswith('test_') and m[1] not in affected: return ''
    return m[0]
Path('scan.lsrk').write_text(definition.sub(keep,source))
