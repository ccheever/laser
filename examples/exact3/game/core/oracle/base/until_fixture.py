"""Compile the two original look declarations and Fragile's callback."""
from pathlib import Path
import os
core=Path(os.environ['RUST_TREE'])/'game/core'
src=(core/'tests/track_deadline.rs').read_text()
Path('tracks.rs').write_text(src[src.index('use exact_game_core::*;'):src.index('#[test]')])
src=(core/'src/tests/present_prepare.rs').read_text()
first=src.index('#[derive(Default)]\nstruct Control')
Path('fragile.rs').write_text(src[first:src.index('fn fragile_scene(',first)])
