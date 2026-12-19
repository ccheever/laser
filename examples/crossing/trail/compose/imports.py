"""Check the exact Lean imports used by the client and its variants."""
# @ref LLP 0049.017.011#checking-the-k-caller
from pathlib import Path
import os
import subprocess
import sys


def check(folder, search, name, *expected):
    folder = Path(folder)
    env = dict(os.environ, LEAN_PATH=search)

    def lean(*args):
        return subprocess.check_output(["lean", *args], cwd=folder, env=env, text=True)

    prelude = Path(lean("--print-libdir").strip()) / "Init.olean"
    files = {prelude.resolve()}
    files.update((folder / (m + ".olean")).resolve(strict=True) for m in expected)
    found = {(folder / p).resolve(strict=True)
             for p in lean("--deps", name + ".lean").splitlines()}
    if found != files:
        raise ValueError((name, files - found, found - files))
    # Keep the binding directory visible, even for identically named modules.
    labels = [f"{p.parent.name}/{p.stem}" for p in found if p != prelude.resolve()]
    print(folder.resolve().name, name, *sorted(labels), flush=True)


if __name__ == "__main__":
    check(".", os.environ["LEAN_PATH"], *sys.argv[1:])
