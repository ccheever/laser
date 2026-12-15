"""Combine independent replay and integration runs of an identical library."""
import hashlib
import json
from pathlib import Path
import sys


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write(replay, integrated):
    here = Path(__file__).resolve().parent
    receipt = json.loads((replay / "replay.json").read_text())
    for name in ("tree.lsrk", "abi/tree.rs", "libtree.a"):
        assert digest(replay / name) == digest(integrated / name), name
    assert receipt["joined_sha256"] == digest(integrated / "tree.lsrk")
    assert receipt["rung2"]["vectors_sha256"] == digest(here / "vectors.txt")
    assert receipt["rung2"]["test_join_sha256"] == digest(replay / "tests.lsrk")
    results = json.loads((integrated / "integration.json").read_text())
    assert results["matching_hierarchy_cases"] == receipt["rung2"]["reference_cases"]
    results["library_sha256"] = digest(integrated / "libtree.a")
    results["driver"] = "python3 oracle/adapter/run.py"
    receipt["rung3"] = results
    print(json.dumps(results, indent=2))
    (here.parent / "evidence.json").write_text(json.dumps(receipt, indent=2) + "\n")


if __name__ == "__main__":
    write(Path(sys.argv[1]), Path(sys.argv[2]))
