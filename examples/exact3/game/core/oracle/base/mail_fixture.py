"""Test Outbox independently of its private Sim Lifetime."""
from pathlib import Path
import os

src = (Path(os.environ['RUST_TREE'])/'game/core/src/outbox.rs').read_text()
Path('emitted.rs').write_text(src[src.index('/// A message to the app'):src.index('/// Which ticks')])
