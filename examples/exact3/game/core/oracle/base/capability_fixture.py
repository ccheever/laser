"""Compile the original Tally and both Counter registrations in separate modules."""
from pathlib import Path
import os
tests=Path(os.environ['RUST_TREE'])/'game/core/tests'
src=(tests/'poison.rs').read_text()
Path('tally.rs').write_text(src[src.index('use exact_game_core::*;'):src.index('fn said(')])
src=(tests/'save_loading.rs').read_text()
Path('counter.rs').write_text(src[:src.index('fn made()')])
