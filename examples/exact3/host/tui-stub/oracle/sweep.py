"""One fixed-vector K replay per mutation. Build Wasm only for survivors."""
from pathlib import Path
import csv
import shutil
import subprocess


def run(folder, file, entry, command, report):
    # Both commands run in the individual fault's private project.
    # The replay uses the same fixed answers as the positive test.
    shutil.copyfile(Path(__file__).with_name("wasm.js"), folder / "sweep-wasm.js")
    setup = 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh" || exit 1; fi; '
    fast = setup + command
    full = (fast + f' && "$LASER" build {entry} --release --lean --target=wasm32 -o sweep.wasm'
            ' && node sweep-wasm.js sweep.wasm')
    report.unlink(missing_ok=True)
    job = subprocess.run(["kmutate", file, "--root", ".", "--max", "40", "--jobs", "2",
                          "--fast", fast, "--run", full, "--out", report], cwd=folder)
    assert job.returncode in (0, 1)
    with report.open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    assert 0 < len(rows) <= 40
    assert all(r["file"] == file and r["result"] in ("refused", "SURVIVED") for r in rows)
    return rows
