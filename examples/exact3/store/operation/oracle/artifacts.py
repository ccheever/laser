"""Take the library and generated declarations from this Cargo invocation."""
import json
import os
from pathlib import Path

s = Path(os.environ['S'])
rows = [json.loads(line) for line in (s/'artifacts.jsonl').read_text().splitlines()]
lib, = [r for r in rows if r.get('target', {}).get('name') == 'exact_operation'
        and any(p.endswith('.rlib') for p in r['filenames'])]
rlib, = [path for path in lib['filenames'] if path.endswith('.rlib')]
out, = [r['out_dir'] for r in rows if r['reason'] == 'build-script-executed'
        and r['package_id'] == lib['package_id']]
(s/'operation.rs').write_bytes((Path(out)/'operation.rs').read_bytes())
print(rlib)
