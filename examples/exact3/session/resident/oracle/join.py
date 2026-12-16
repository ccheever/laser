"""Link with the lead's published groups, then replay resident on the joint graph."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from render import replay
from join_stage import stage, RESIDENT

here = Path.cwd()
session = here.parent
sys.path.insert(0, str(session / "oracle"))
from combined import assemble, joined

groups = json.loads((session/"joined.json").read_text())["groups"]
for name in ("history","selection","resident"):
    if name not in groups:
        groups.append(name)
focused = sys.argv[1:] == ["resident"]
assert focused or not sys.argv[1:]
if focused:
    groups = [name for name in groups if name in RESIDENT]
    assert set(groups) == RESIDENT
tests = replay() + "\n" + (session/"oracle/registry_replay.lsrk").read_text()
for name in ("history", "selection", "notes"):
    tests += "\n"+Path(f"repro/{name}.lsrk").read_text()
laser = os.environ["LASER"]
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as tmp:
    root, providers = stage(session, tmp, groups, focused)
    try:
        os.chdir(root)
        report = joined(groups)
        report["scratch_providers"]=providers
        report["scope"]="resident" if focused else "lead"
        assert report["ok"], report.get("error")
        work = Path(tmp)/"replay"
        work.mkdir()
        graph = {}
        assemble(groups, work, graph)
        assert report["sha256"] == graph["sha256"]
        with (work/"session.lsrk").open("a") as root:
            root.write("\n"+tests)
        def run(*args):
            report["commands"].append(" ".join(map(str, args)).replace(laser, "$LASER").replace(str(here), "$GROUP"))
            return subprocess.check_output(args, cwd=work, text=True)
        result = json.loads(run(laser, "test", "session.lsrk", "--json", "--pilot-fuel", "300000000"))
        assert result["ok"] and result["passed"] == tests.count("pub fn test_") > 0
        assert len(result["entries"]) == 1 and result["entries"][0]["status"] == "complete"
        assert set(result["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
        run(laser, "build", "session.lsrk", "--lean", "--release", "--target=wasm32", "-o", "joined.wasm")
        n = int(run("node", here/"oracle/wasm.js", "joined.wasm"))
        assert n == result["passed"]
        report["resident"] = dict(arms=result["arms"], passed=result["passed"], wasm=n)
        print("Joined replay", report["resident"])
    finally:
        os.chdir(here)
    Path("joined.json").write_text(json.dumps(report, indent=2)+"\n")
