"""Extract the Source, Member and Answer declarations from the original test."""
from pathlib import Path
import os

src = (Path(os.environ['RUST_TREE'])/'game/core/src/present/shared.rs').read_text()
Path('summary_game.rs').write_text(src[src.index('    #[derive(Clone, Copy, Data)]'):src.index('    struct Field<const')])
