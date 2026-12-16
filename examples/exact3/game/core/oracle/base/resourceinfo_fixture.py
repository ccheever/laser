"""Use unmodified component and resource lists and the derive from Core's tests."""
from pathlib import Path
import os

tests = Path(os.environ['RUST_TREE'])/'game/core/tests'
src = (tests/'data.rs').read_text()
Path('table.rs').write_text(src[src.index('use exact_game_core::data'):src.index('fn fighter()')])
src = (tests/'content_initialisers.rs').read_text()
Path('resource_blob.rs').write_text(src[:src.index('fn resolve(')])
