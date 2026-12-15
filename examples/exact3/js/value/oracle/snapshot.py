"""Require the same base helpers as the newest numbered snapshot in this checkout."""
from pathlib import Path
import os

published = Path('../../base/snapshot')
latest = max(p for p in published.iterdir() if p.is_dir() and p.name.isdigit())
local = Path('vendor/base')
for path in sorted(p for p in local.rglob('*') if p.is_file()):
    source = latest / path.name
    if path.parent != local / latest.name or path.read_bytes() != source.read_bytes():
        raise SystemExit(f'{path} differs from {source}')
    print(f'{path} matches base {latest.name}')
(Path(os.environ['JV_OUT']) / 'snapshot').write_text(latest.name+'\n')
