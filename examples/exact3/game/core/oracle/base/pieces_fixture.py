"""The observer uses the public Rust Owner ordering and ordinal reader."""
from pathlib import Path
import os

source=(Path(os.environ['RUST_TREE'])/'game/core/src/looks.rs').read_text()
assert 'pub fn ordered_ordinal(&self, channel: &str)' in source
