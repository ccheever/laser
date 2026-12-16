"""Compile the original Probe, Dropper, Hooked registration and observation helper."""
from pathlib import Path
import os
src=(Path(os.environ['RUST_TREE'])/'game/core/tests/boundary.rs').read_text()
Path('hooked.rs').write_text(src[src.index('use exact_game_core::data'):src.index('#[test]')])
