"""Join private helper bodies. Shared record definitions stay in a sibling."""
from pathlib import Path
import re
import shutil
import sys

out = Path(sys.argv[1])
if out.parent.resolve() != Path.cwd():
    shutil.copyfile('types.lsrk', out.with_name('types.lsrk'))
parts = []
imports = set()
for name in ['flow', 'law', 'printable', 'diagnostic', 'paragraph']:
    body = Path(name+'.lsrk').read_text()
    for names in re.findall(r'^from "types.lsrk" import (.*)$', body, re.M):
        imports.update(names.split(', '))
    parts.append(re.sub(r'^from "types.lsrk" import .*\n', '', body, flags=re.M))
text = Path('vendor/base/text.lsrk').read_text()
with out.open('w') as f:
    f.write('from "types.lsrk" import '+', '.join(sorted(imports))+'\n')
    for name in ['base_scalar', 'base_emit']:
        f.write(re.search(r'(?m)^(?:pub )?fn '+name+r'\(.*?\n\n', text, re.S)[0])
    f.write('\n'.join(parts))
