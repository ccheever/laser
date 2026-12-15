"""Join the range implementation and its own dependency closure in a mutant copy."""
from pathlib import Path
import json, os, re, subprocess, sys
from join import root
from ranges import replay

files = [root/p for p in (root/'order').read_text().splitlines()
         if p.startswith(('vendor/base/', 'vendor/syntax/')) or p in ('bytes.lsrk','paint_ranges.lsrk')]
files.append(root/'oracle/ranges.lsrk')
if 'repro' in sys.argv:
    files.append(root/'repro/signed_zero.lsrk')
src = Path(os.environ['TMPDIR'])/'ranges.lsrk'
lines = [line for p in files for line in p.read_text().splitlines() if not line.startswith('from "')]
rows = list(map(json.loads,(root/'oracle/shifts.jsonl').read_text().splitlines()))
src.write_text('from "types.lsrk" import WebSpan\n'+'\n'.join(re.sub(r'^\t+',lambda m:'  '*len(m.group()),line) for line in lines)+'\n'+'\n'.join(replay(rows))+'\n')
(src.parent/'types.lsrk').write_bytes(Path(os.environ.get('WEB_TYPES',root.parent/'types.lsrk')).read_bytes())
result = json.loads(subprocess.check_output([os.environ['LASER'],'test',src,'--json'],cwd=src.parent))
print(result)
assert result['ok'] and result['passed'] and len(result['arms'])==3
