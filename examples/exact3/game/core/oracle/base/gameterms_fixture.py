"""Check the exact tuple and write marker surface used by the game."""
from pathlib import Path
import os

r = (Path(os.environ["RUST_TREE"])/"game/core/src/registry.rs").read_text()
assert "impl GameBundle for ()" in r
assert "impl<C: Writable> GameBundle for C" in r
for item in ["impl<C: Stored> GameQuery for &C", "impl<C: Stored> GameQuery for Option<&C>",
             "impl<C: Writable> GameQuery for &mut C"]:
    assert item in r
for query, high in [("",8),("query ",6)]:
    for size in range(1,high+2):
        declaration = "tuples!(" + query + ", ".join("ABCDEFGHI"[:size]) + ");"
        assert (declaration in r) == (size<=high)
