"""Refuse value mutations with the numerical vectors first."""
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys

here = Path(__file__).resolve().parent
root = here.parents[2]
work = Path(os.environ["KMUTATE_ROOT"])
calc = runpy.run_path(str(here.parent / "run.py"))
import test_report

src = work / "value_replay.lsrk"
extra = (here / "replay.lsrk").read_text()
laser = os.environ["LASER"]
if sys.argv[1:] == ["--fast"]:
    from focus import focus
    # Keep the original record dispatcher and only the reached helpers.
    # Large unrelated stack tests run in the full stage.
    records = [bytes.fromhex(line.split()[1]) for line in
               (here.parent / "vectors.txt").read_text().splitlines()]
    picked = [r for r in records if r[0] in (1, 2, 5)]
    assert {r[0] for r in picked} == {1, 2, 5}
    tests = extra
    for i in range(0, len(picked), 24):
        payload = "".join("\\x%02x" % b for b in b"".join(picked[i:i+24]))
        tests += f'\n@export_abi\nfn test_batch_{i}() -> bool:\n\tfacets fuel\n\treturn ks_replay_calc(b"{payload}")\n'
    joined = calc["core"]() + (here.parent / "replay.lsrk").read_text() + tests
    src.write_text(focus(joined, tests, ""))
    wasm = src.with_suffix(".wasm")
    subprocess.run([laser,"build",src,"--target=wasm32","-o",wasm,"--json"],
                   check=True,stdout=subprocess.DEVNULL)
    subprocess.run(["node",root/"oracle/wasm.mjs",wasm],check=True)
else:
    src.write_text(calc["code"]() + calc["tests"]() + extra +
                   (here.parent / "actions/replay.lsrk").read_text())
    r = subprocess.run([laser,"test",src,"--json"],stdout=subprocess.PIPE)
    data = json.loads(r.stdout)
    test_report.complete(data,[src],r.returncode!=0)
    assert data["arms"] == ["native-o3","native-asan-ubsan","pilot"]
    sys.exit(r.returncode)
