"""Resolve the exact libraries reported by this invocation of Cargo."""
import json
from pathlib import Path
artifacts = {}
for line in Path('cargo.jsonl').read_text().splitlines():
    obj = json.loads(line)
    if obj['reason'] != 'compiler-artifact':
        continue
    for name in obj['filenames']:
        if name.endswith('.rlib'):
            artifacts[obj['target']['name']] = Path(name)
for name in ['exact_motion', 'contract_syntax']:
    Path(name+'.path').write_text(str(artifacts[name]))
for directory in sorted({p.parent for p in artifacts.values()}):
    print(directory)
