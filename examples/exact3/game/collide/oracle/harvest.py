import os, re
from pathlib import Path
parts = Path(os.environ['LANE_ROOT'],'rust/game/collide/tests/collide/parts.rs').read_text()
Path(os.environ['S'],'cells.rs').write_text(re.search(r'const CELLS:.*?\n\];',parts,re.S)[0])
