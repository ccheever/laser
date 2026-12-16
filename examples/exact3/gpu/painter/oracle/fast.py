"""First mutation stage. Build only the reachable committed vector cases."""
from pathlib import Path
import mutations as m
import sys

body, names = m.focus(m.suite(Path(sys.argv[1]).stem))
if not m.native(body, names, False):
    sys.exit(1)
print(len(names), 'vector cases passed')
