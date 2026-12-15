"""Generate the store hold stack with its own freestanding accessors."""
from pathlib import Path
import runpy

root = Path(__file__).resolve().parents[2] / 'vendor/game/store'
convert = runpy.run_path(str(root / 'oracle/bounded.py'))['storage']
print((root / 'holds/bounded.lsrk').read_text())
print(convert((root / 'holds/stack.lsrk').read_text()), end='')
