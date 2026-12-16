"""Make the private save reader visible within this oracle executable only."""
from pathlib import Path
import os

core = Path(os.environ['RUST_TREE'])/'game/core/src'
src = (core/'save.rs').read_text()
Path('parsed_impl.rs').write_text(
    src[src.index('const MAGIC:'):src.index('/// Why a save was refused.')] +
    src[src.index('/// One column or resource of a save'):src.index('fn digest(scratch:')])
Path('lz.rs').write_bytes((core/'save/lz.rs').read_bytes())
