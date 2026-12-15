"""Materialize the two importable K siblings without a Rust checkout."""
from pathlib import Path
import shutil
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parent / 'oracle'))
from join import join

def publish(dest):
    dest.mkdir(parents=True, exist_ok=True)
    (dest / 'ca_engine.lsrk').write_text(join(here.parent))
    shutil.copyfile(here / 'analysis.lsrk', dest / 'analysis.lsrk')

if __name__ == '__main__':
    if len(sys.argv) != 2:
        raise SystemExit('usage: python3 -B shared/vendor.py DEST')
    publish(Path(sys.argv[1]))
