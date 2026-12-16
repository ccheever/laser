"""Compare the whole public projection of each generated tree."""
from pathlib import Path
import hashlib
import itertools
import shutil


def compare(cargo, work, env):
    def stream(folder, flags):
        examples = work / folder / "kernel/style/examples"
        shutil.copy(Path(__file__).with_suffix(".rs"), examples / "tree_sessions.rs")
        return cargo(folder, "run", "-p", "exact-kernel-style",
                     "--example", "tree_sessions", env=flags)

    stock = stream("stock", None)
    actual = stream("integrated", env)
    if stock != actual:
        header = None
        for a, b in itertools.zip_longest(stock.splitlines(True), actual.splitlines(True)):
            if a and a.startswith("tree "):
                header = a
            if a != b:
                raise AssertionError(("tree session", header, a, b))
        raise AssertionError("tree session output differs")
    trees = stock.count("tree ")
    queries = stock.count("\n") - trees - 1
    assert trees == 4352 and queries == trees * 256
    assert stock.endswith(f"end {queries} 81d566f8a9dcafb1\n")
    return dict(trees=trees, queries=queries, seed="e711b8405136f3b9",
                sha256=hashlib.sha256(stock.encode()).hexdigest())
