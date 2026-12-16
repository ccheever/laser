"""Project the actual development variant order used by Frames."""
from pathlib import Path
import os

core = Path(os.environ["RUST_TREE"])/"game/core/src"
read = (core/"read.rs").read_text()
deps = read[read.index("#[derive", read.index("/// A dependency outside")):read.index("impl Dependency {")]
Path("depusers_def.rs").write_text(deps)
assert ".range_from(&(dep, 0))" in (core/"present/targets.rs").read_text()
assert ".range_from(&(start, 0))" in (core/"present/scopes.rs").read_text()
