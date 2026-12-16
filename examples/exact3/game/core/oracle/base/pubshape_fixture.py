"""Reuse the actual game's publications, including the type change at tick 1."""
from pathlib import Path
import os

src = (Path(os.environ['RUST_TREE'])/'game/core/tests/publications.rs').read_text()
Path('pubshape_def.rs').write_text(src[:src.index('#[test]')])
