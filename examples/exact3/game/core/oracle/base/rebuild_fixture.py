"""Use the original scratch-boundary Game and Cache rebuild."""
import os
from pathlib import Path
src=(Path(os.environ['RUST_TREE'])/'game/core/tests/scratch_boundaries.rs').read_text()
Path('cache.rs').write_text(src[:src.index('#[test]')])
