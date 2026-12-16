"""Use the acceptance fixture's capability to borrow an actual EngineKey."""
from pathlib import Path
import os

src = (Path(os.environ['RUST_TREE'])/'game/core/tests/games/mod.rs').read_text()
Path('spatial_door.rs').write_text(src[src.index('pub struct Door('):src.index('/// The fixture with a door.')])
