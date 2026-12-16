"""Run the group in a disposable copy. The checkout supplies read-only inputs."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from linker import configure


def main():
    root = Path.cwd()
    work = Path(tempfile.mkdtemp(prefix="grid-place-", dir=os.environ["CARGO_TARGET_DIR"]))
    stage = work / "place"
    shutil.copytree(root, stage)
    shutil.copyfile(root.parent / "shared.lsrk", work / "shared.lsrk")
    shutil.copytree(root.parent / "shared", work / "shared")
    args = sys.argv[1:]
    # The parent supplies the timing module and the arena Wasm runner.
    # Stage the latter for the default suite as well as the JS driver it invokes.
    (work / "oracle").mkdir()
    for name in ("bench.py", "arena_replay.py", "table.js"):
        shutil.copyfile(root.parent / "oracle" / name, work / "oracle" / name)
    abi = work / "bindings"
    abi.mkdir()
    external = os.environ.get("GRID_STAGE")
    os.environ["GRID_STAGE"] = str(abi)
    os.chdir(stage)
    print("Placement results in", stage, flush=True)

    def invoke(script, *options):
        subprocess.run([sys.executable, "oracle/" + script, *options], check=True)

    if not args or args == ["audit"]:
        linker = configure(work)
        print("Wasm linker", linker, flush=True)
    if args == ["audit"]:
        invoke("check.py", "owner")
        data = {}
    else:
        (stage / "evidence.json").unlink(missing_ok=True)
        invoke("check.py", *args)
        if args:
            return
        original = (root / "oracle/vectors.txt").read_bytes()
        if Path("oracle/vectors.txt").read_bytes() != original:
            raise ValueError("fresh Rust answers differ from committed vectors")
        data = json.loads(Path("evidence.json").read_text())
        data["vectors_sha256"] = hashlib.sha256(original).hexdigest()

    data["wasm_linker"] = linker
    invoke("stock/check_stock.py")
    data["fixtures"] = json.loads(Path("oracle/stock/evidence.json").read_text())
    invoke("stock/calls.py", str(abi))
    data["adapter"] = json.loads(Path("oracle/stock/calls.json").read_text())
    invoke("stock/retire.py", "--output", "oracle/stock/retirement.json")
    data["retirement"] = json.loads(Path("oracle/stock/retirement.json").read_text())
    invoke("stock/mutations.py", "--output", "oracle/stock/mutations.tsv")
    rows = Path("oracle/stock/mutations.tsv").read_text().splitlines()
    assert len(rows) == 5 and all(row.endswith("\trefused") for row in rows)
    data["retirement"]["rejected"] = rows
    assert data["fixtures"]["compiler"] == os.environ["K_PIN"]
    if not args:
        assert data["compiler"] == data["fixtures"]["compiler"]
        assert data["rustc"] == data["fixtures"]["rustc"]
        assert data["rung3"]["exact-layout-grid"]["passed"] == data["fixtures"]["harvest"]["tests"]
    if external:
        for name in ("libplace.a", "place.rs", "libcells.a", "cells.rs"):
            shutil.copyfile(abi / name, Path(external) / name)
    artifact = work / "evidence.json"
    artifact.write_text(json.dumps(data, indent=2) + "\n")
    print("Placement evidence", artifact, flush=True)


if __name__ == "__main__":
    main()
