"""Re-use Core's original registered Seen look in a real view."""
from pathlib import Path
import os

src=(Path(os.environ['RUST_TREE'])/'game/core/tests/hints.rs').read_text()
Path('seen.rs').write_text(src[src.index('use exact_game_core::*;'):src.index('/// Two entities')])
