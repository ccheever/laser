"""Use Cargo's current artifacts, irrespective of the target directory layout."""
import json, os, sys
from pathlib import Path
artifacts={}
for line in Path('artifacts.jsonl').read_text().splitlines():
    msg=json.loads(line)
    if msg['reason']!='compiler-artifact': continue
    for name in msg['filenames']:
        if name.endswith('.rlib'):
            artifacts[msg['target']['name']]=Path(name).resolve(strict=True)
assert 'contract_syntax' in artifacts and 'exact_motion' in artifacts
flags=[]
for directory in sorted({p.parent for p in artifacts.values()}):
    flags.extend(['-L',f'dependency={directory}'])
for key in ('contract_syntax','exact_motion'):
    flags.extend(['--extern',f'{key}={artifacts[key]}'])
# A NUL-separated argument stream preserves spaces on Bash 3 and later.
for arg in flags:
    sys.stdout.buffer.write(os.fsencode(arg)+b'\0')
