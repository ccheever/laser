"""Use the named Scratch wrappers and real clear bodies in Core's tests."""
from pathlib import Path
import os

tests = Path(os.environ["RUST_TREE"])/"game/core/tests"
s = (tests/"scratch.rs").read_text()
b = (tests/"scratch_boundaries.rs").read_text()
Path("slot_types.rs").write_text(
    s[s.index("#[derive(Default)]"):s.index("#[derive(Clone, Copy")] +
    b[b.index("#[derive(Default)]\nstruct Panics"):b.index("#[test]\nfn caught_callback")])
