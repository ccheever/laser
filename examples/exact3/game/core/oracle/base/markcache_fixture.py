"""Use Store's actual two-way merge and effective presence logic."""
from pathlib import Path
import os

src = (Path(os.environ['RUST_TREE'])/'game/store/src/marks.rs').read_text()
Path('markcache_def.rs').write_text(src[src.index("struct MergeMarked<'a"):])
