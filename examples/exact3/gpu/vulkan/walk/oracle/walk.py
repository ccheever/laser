"""Run the present owner's fixed corpus, the walk probes and a portable overlay."""
import json
import os
import platform
import re
import sys
from pathlib import Path

here = Path.cwd()
sys.path.append(str(here.parent / "oracle"))
# The shared checker binds a group's name and paths at import time.
os.chdir(here.parent / "present")
bench = sys.argv[1:] == ["bench"]
if bench:
    sys.argv.pop()

import group as g
import fault_run
import driver
import faults
import idle
import integrate
import model
import walk_bench


def present_sweep():
    # Match the lead's history against our own generated input files.
    files = fault_run.original("present", "present", g.S)
    key = "present/present"
    saved = json.loads(Path("../oracle/previous-sweeps.json").read_text())[key]
    if fault_run.historical(key, saved, files):
        return {**saved["results"], "compiler": saved["compiler"],
                "inputs_sha256": saved["inputs_sha256"]}
    from sweeps import recipe
    files, cmds = recipe("present", "present", files)
    result, bad = fault_run.campaign("walk/present", "present.lsrk", files, cmds)
    assert not bad, bad
    return result


def present(data):
    data["lean"], entries = g.build()
    data["native"] = g.native(entries)
    src = (g.rust / "gpu/vulkan/tests/presentation.rs").read_text()
    names = re.findall(r"(?m)^#\[test\]\n(?:#\[.*?\]\n)*fn (\w+)\(", src)
    actual = [case for case in data["native"]["cases"] if "::" not in case]
    assert names and sorted(names) == sorted(actual), (names, actual)
    data["top_level"] = actual
    build = (g.S / "cargo.log").read_text()
    binary = next(a["executable"] for a in map(json.loads, build.splitlines())
                  if a.get("executable") and a["target"]["name"] == "gv_present")
    for entry in ("gv_present_queued", "gv_present_extent"):
        g.run([binary, "--exact", "blocking_presentation_sample", "--test-threads=1", "--nocapture"],
              "control-"+entry, (85,), {"GV_BYPASS":entry, "GV_FATAL_DIFF":"1"})
        assert "differential "+entry in (g.S / ("control-"+entry+".log")).read_text()
    data["replay"] = g.replay(entries)
    data["mutations"] = present_sweep()
    data["driver"] = driver.driver(g, here)


def main():
    assert g.mode == "check"
    if bench:
        return walk_bench.benchmark(g, here)
    version = g.run([g.laser, "--version"], "compiler").strip()
    assert "git=" + os.environ["K_PIN"] in version
    data = dict(compiler=os.environ["K_PIN"], exact3=os.environ["EXACT3_PIN"],
                host=platform.system()+" "+platform.machine(), laser=version,
                rustc=g.run(["rustc","--version"], "rustc").strip())
    present(data)
    os.chdir(here)
    data["model"] = model.run(g, here, os.environ.get("GV_RECORD") == "1")
    data["idle"] = idle.run(g)
    data["portable_overlay"] = integrate.run(g)
    data["wasm"] = faults.wasm(g, data["model"]["replay"])
    data["row_mutations"] = faults.campaign(g)
    data["commands"] = g.commands
    (here / "evidence.json").write_text(json.dumps(data, indent=2)+"\n")


if __name__ == "__main__":
    main()
