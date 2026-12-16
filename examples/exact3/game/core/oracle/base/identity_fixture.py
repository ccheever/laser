"""The game used to obtain plain saves in the Core staging tests."""
from pathlib import Path
import os

src=(Path(os.environ['RUST_TREE'])/'game/core/tests/staged.rs').read_text()
Path('identity_source.rs').write_text(src[src.index('use exact_game_core::data'):src.index('fn at(')])
