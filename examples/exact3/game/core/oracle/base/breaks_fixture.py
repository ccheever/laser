"""Compile PendingBreaks directly from present.rs."""
from pathlib import Path
import os

src = (Path(os.environ['RUST_TREE'])/'game/core/src/present.rs').read_text()
i = src.index('pub(crate) struct PendingBreaks')
Path('break_index.rs').write_text(src[src.rindex('#[derive',0,i):src.index('/// The person',i)])
