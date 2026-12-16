"""The component declarations and original Fighter from the Core data tests."""
from pathlib import Path
import os

src = (Path(os.environ['RUST_TREE'])/'game/core/tests/data.rs').read_text()
Path('stagebatch_game.rs').write_text(src[src.index('use exact_game_core::data'):src.index('#[test]')])
