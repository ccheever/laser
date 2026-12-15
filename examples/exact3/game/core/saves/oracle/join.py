from pathlib import Path
import os
import sys

here = Path.cwd()
core = Path(os.environ.get("SAVES_CORE", here.parent))
with Path(sys.argv[1]).open('w') as dst:
    for root, manifest in [(core, 'base/join'), (core, 'base/data.join'), (core / 'events', 'join'), (here, 'join')]:
        for part in (root / manifest).read_text().splitlines():
            if part and not part.startswith('#'):
                print((root / part).read_text().rstrip(), file=dst)
