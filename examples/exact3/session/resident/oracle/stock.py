from pathlib import Path
import os
import shutil
import subprocess


def prepare(target):
    tree = target / "resident-reference"
    src = Path(os.environ["RUST_TREE"]).resolve()
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(src, tree, symlinks=True, ignore=shutil.ignore_patterns(".git", "target"))
    return tree


def harvest(tree, run):
    tests = tree / "session/src/state_tests.rs"
    old = tests.read_bytes()
    result = tree / "vectors.jsonl"
    try:
        with tests.open("a") as f:
            f.write("\nmod resident_oracle {\n" + Path("oracle/reference.rs").read_text() + "\n}\n")
        os.environ["RESIDENT_VECTORS"] = str(result)
        run("cargo", "test", "--offline", "--locked", "-p", "exact-session", "--lib",
            "state::tests::resident_oracle::resident_vectors", "--", "--exact", cwd=tree)
        return result.read_bytes()
    finally:
        tests.write_bytes(old)


if __name__ == "__main__":
    tree = prepare(Path(os.environ["CARGO_TARGET_DIR"]))
    harvest(tree, lambda *args, **kw: subprocess.run(args, check=True, **kw))
