"""Compile the Store table with the actual private Scope fields."""
from pathlib import Path
import os

game = Path(os.environ["RUST_TREE"])/"game"
core = game/"core/src"
read = (core/"read.rs").read_text()
deps = read[read.index("#[derive", read.index("/// A dependency outside")):read.index("impl Dependencies {")]
present = (core/"present/scopes.rs").read_text()
scope = present[present.index("#[derive"):present.index("/// The scopes one")]
Path("scopetable_def.rs").write_text(deps + scope)
Path("scopetable_store.rs").write_bytes((game/"store/src/sparse.rs").read_bytes())
