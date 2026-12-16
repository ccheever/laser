"""Use the supplied content game and registration from the Rust lifecycle test."""
from pathlib import Path
import os
src = (Path(os.environ['RUST_TREE'])/'game/core/tests/content_initialisers.rs').read_text()
Path('supplied.rs').write_text(src[:src.index('macro_rules! refused')])
