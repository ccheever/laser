"""Compare each vendored base file with the published snapshots (rule R13).

Prints the snapshots each file equals byte for byte, and fails when a file
equals none or is not the newest snapshot that publishes it."""
from pathlib import Path
import sys
snapshots = Path('../../base/snapshot')
if not snapshots.is_dir():
    sys.exit('no ../../base/snapshot beside this crate; run from an Exact3 Laser checkout')
failed = False
for f in sorted(Path('vendor/base').glob('*/*.lsrk')):
    published = sorted(d.name for d in snapshots.iterdir() if (d / f.name).is_file())
    equal = [s for s in published if (snapshots / s / f.name).read_bytes() == f.read_bytes()]
    newest = published[-1] if published else None
    ok = bool(equal) and equal[-1] == newest
    print(f'{f} equals {",".join(equal) or "no snapshot"}; newest {newest}; {"ok" if ok else "STALE"}')
    failed |= not ok
sys.exit(1 if failed else 0)
