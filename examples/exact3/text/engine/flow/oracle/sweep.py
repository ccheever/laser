"""Replay the exact pinned vectors from check.sh against one mutated file."""
from pathlib import Path
import os
import re
import subprocess
import sys

flow = Path(__file__).resolve().parents[1]
scratch = Path(os.environ["TMPDIR"]).resolve()
units = {
    "access": "access_tests", "whitespace": "flow_tests", "items": "flow_tests", "index": "index_cases",
    "paragraph": "paragraph_tests", "views": "view_tests", "publish": "publish_tests",
    "store": "store_cases", "item_owner": "store", "owner": "paragraph",
}


def replay(name):
    unit = units[name]
    original = Path(os.environ["FLOW_REFERENCE"])
    source = (scratch / (unit + ".lsrk")).read_text()

    def fragment(root):
        body = (root / (name + ".lsrk")).read_text()
        body = re.sub(r'^from "[^"]+" import .+$', '', body, flags=re.M)
        if unit not in ("flow_tests", "index_cases", "access_tests"):
            body = re.sub("^@export_abi\n", "", body, flags=re.M).replace("pub fn ", "fn ")
        return body

    old = fragment(original)
    assert source.count(old) == 1, name
    path = Path(unit + ".lsrk")
    path.write_text(source.replace(old, fragment(flow)))
    laser = os.environ["LASER"]
    if unit not in ("store", "paragraph"):
        subprocess.run([laser, "test", path, "--target=native64", "--native-timeout-ms", "15000"], check=True)
        return
    owner = "TeItemsOwner" if unit == "store" else "TeFlowOwner"
    subprocess.run([laser, "build", path, "--owner", owner, "--lean", "--release",
                    "--emit-abi", unit, "--static-lib", "lib" + unit + ".a"], check=True)
    for driver in (["store"] if unit == "store" else ["owner", "pages"]):
        subprocess.run(["rustc", "--edition=2021", "-O", "-L", "native=.", "-l", "static=" + unit,
                        flow / "oracle" / (driver + ".rs"), "-o", "driver"],
                       env=dict(os.environ, TMPDIR=str(Path.cwd())), check=True)
        subprocess.run([Path.cwd() / "driver"], cwd=scratch, check=True)


if os.environ.get("KMUTATE_ROOT"):
    replay(sys.argv[1])
else:
    failed = []
    for name in sys.argv[1:] or units:
        assert name in units
        command = 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/sweep.py ' + name
        proc = subprocess.run(["kmutate", name + ".lsrk", "--root", ".", "--run", command,
                        "--seed", "1", "--out", scratch / ("sweep-" + name + ".tsv")],
                       cwd=flow, env=dict(os.environ, FLOW_REFERENCE=str(flow)))
        if proc.returncode:
            failed.append(name)
    if failed:
        raise SystemExit("Check the mutation reports for " + ", ".join(failed))
