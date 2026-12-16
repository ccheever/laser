"""Stage the units K module and its siblings for a fault build: python3 oracle/stage.py DIR."""
from pathlib import Path
import shutil
import sys

dest = Path(sys.argv[1])
paths = [Path(s) for s in Path('order').read_text().splitlines()]
lines = [line for p in paths for line in p.read_text().splitlines(keepends=True)]
BASE = [Path('../vendor/base', n) for n in ('fields.lsrk','number.lsrk','text.lsrk')] + \
       [Path('../vendor/toml', n+'.lsrk') for n in ('reader','position','diagnostic','render','projection','map')]
imports = {}
for line in lines:
    if line.startswith('from "'):
        prefix, names = line.split(' import ')
        group = imports.setdefault(prefix, [])
        for name in names.split(','):
            if name.strip() not in group:
                group.append(name.strip())
joined = []
for prefix in list(imports):
    if prefix[len('from "'):-1] in {b.name for b in BASE}:
        joined += [n for n in imports.pop(prefix) if n not in joined]
imports['from "base.lsrk"'] = joined
source = ''.join(prefix+' import '+', '.join(names)+'\n' for prefix, names in imports.items())
source += ''.join(line for line in lines if not line.startswith('from "'))
(dest/'units.lsrk').write_text(source)
(dest/'base.lsrk').write_text(''.join(line for b in BASE for line in b.read_text().splitlines(keepends=True)
                                       if not line.startswith('from "')))
shutil.copy('../types.lsrk', dest)
shutil.copy('../shared/unit_catalog.lsrk', dest)
shutil.copy('../shared/unit_load.lsrk', dest)
shutil.copy('../shared/unit_owner.lsrk', dest)
shutil.copy('../shared/process_output.lsrk', dest)
shutil.copy('../schedule/admission.lsrk', dest/'schedule.lsrk')
policy = Path('../process/policy.lsrk').read_text().splitlines(keepends=True)
assert policy[0].startswith('from "text.lsrk" import ')
(dest/'process.lsrk').write_text(''.join(policy[1:]))
