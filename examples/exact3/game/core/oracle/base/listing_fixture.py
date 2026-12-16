"""Compile the original 64 look keys and registered components of Picture."""
from pathlib import Path
import os

src=(Path(os.environ['RUST_TREE'])/'game/core/tests/look_rows.rs').read_text()
Path('listing_picture.rs').write_text(src[src.index('use exact_game_core::*;'):src.index('struct Picture;')])
