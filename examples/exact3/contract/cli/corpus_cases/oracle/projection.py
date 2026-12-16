"""Optional upstream comparison. The normal check is self-contained."""
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
owner = here.parents[3] / 'plan'
sys.path.insert(0, str(owner / 'codec/oracle'))
from source import source

expected = source((here / 'envelope.in').read_text())
actual = (here / 'collection.lsrk').read_text()
if actual != expected:
    raise SystemExit('plan collection projection changed')
print('plan collection projection matches', len(actual.splitlines()), 'lines')
