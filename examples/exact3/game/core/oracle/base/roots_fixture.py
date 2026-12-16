"""The checkpoint fixture uses the public crate unmodified."""
from pathlib import Path
import os

src=Path(os.environ['RUST_TREE'])/'game/core/src/checkpoints.rs'
for method in ('checkpoint','open','tick','release_inputs'):
    assert 'pub fn '+method+'(' in src.read_text()
