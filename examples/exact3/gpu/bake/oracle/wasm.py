from pathlib import Path
import json, os, re
s=Path(os.environ['S'])
source=(s/'replay.lsrk').read_text()
names=re.findall(r'^pub fn (test_\w+)\(\) -> bool:',source,re.M)
report=json.loads((s/'tests.json').read_text())
assert names and report['ok'] and len(names)==report['passed']
with (s/'suite.lsrk').open('w') as f:
    print(source,file=f)
    print('@export_abi\npub fn gb_suite() -> u32:\n\tfacets no_gc, fuel',file=f)
    for i,name in enumerate(names):
        print(f'\tif not {name}(): return {i+1}',file=f)
    print('\treturn 0',file=f)
