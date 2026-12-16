"""Use the original held.rs game and pointer constructor."""
import os
from pathlib import Path
src=(Path(os.environ['RUST_TREE'])/'game/core/tests/held.rs').read_text()
Path('held.rs').write_text(src[src.index('use exact_game_core::*;'):src.index('/// What a host')])
