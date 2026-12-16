"""Use the joined Game Data sources as the standalone shape provider."""
from pathlib import Path
import sys
g=Path(sys.argv[1])
files=(g/'base/join').read_text().splitlines()
data=[g/f for f in files if f == 'base/data_text.lsrk' or f.startswith('vendor/game/data/')]
data.extend(g/f for f in (g/'base/data.join').read_text().splitlines())
Path('data_shape.lsrk').write_text(''.join(f.read_text() for f in data))
