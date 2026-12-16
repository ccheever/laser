"""Check the real save reader and writer still use Data sections."""
from pathlib import Path
import os

save = (Path(os.environ["RUST_TREE"])/"game/core/src/save.rs").read_text()
assert "let raw = r.bytes()?;" in save
assert "let allocator = r.bytes()?;" in save
assert "w.section(|w| world.store.encode_allocator(w, at));" in save
