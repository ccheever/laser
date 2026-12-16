from pathlib import Path
import os
import sys

here = Path.cwd()
core = Path(os.environ.get("SAVES_CORE", here.parent))
sys.path.insert(0, str(core / 'oracle'))
from shared import internal
with Path(sys.argv[1]).open('w') as dst:
    # Tree owns the shared map in the aggregate build.
    for root, manifest in [(core, 'base/join'), (core, 'base/data.join'), (core / 'events', 'join'), (here, 'join')]:
        if root == here:
            for name in ('arguments.lsrk', 'payload.lsrk', 'registration.lsrk', 'argwire.lsrk', 'pending.lsrk', 'rebuild.lsrk', 'diagnostics.lsrk', 'records.lsrk', 'shapes.lsrk', 'values.lsrk', 'kind.lsrk', 'versions.lsrk', 'detached.lsrk', 'slot.lsrk', 'capability.lsrk', 'boundary.lsrk', 'capwire.lsrk'):
                print(internal(core.resolve() / 'shared' / name), file=dst)
            for part in ('tree/index_types.lsrk', 'tree/vendor/game/data/index.lsrk', 'history/vendor/game/data/wire.lsrk'):
                print((core / part).read_text().rstrip(), file=dst)
        for part in (root / manifest).read_text().splitlines():
            if part and not part.startswith('#'):
                print((root / part).read_text().rstrip(), file=dst)
