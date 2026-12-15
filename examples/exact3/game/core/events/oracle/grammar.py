"""Expose the pinned private decoders to the standalone differential."""
from pathlib import Path
import os

out = Path(os.environ["TMPDIR"])
source = (Path(os.environ["RUST_TREE"])/"game/core/src/input.rs").read_text()
# Compile verbatim Rust items with the oracle crate's own Data derive.
types = source[source.index("mod contacts;"):source.index("impl Pending {")]
read = source[source.index("    pub(crate) fn read("):source.index("    pub(crate) fn hash_encode(")]
(out/"grammar.rs").write_text(types+"impl Pending {\n"+read+"}\n")
