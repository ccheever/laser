"""Reproduce the two original owners' committed replay suites separately."""
from pathlib import Path
from laser_test import report as test_report
import json
import os
import platform
import shutil
import subprocess
import sys
from sources import MODULES, SURFACE, focused, implementation, read

name = sys.argv[1]
assert name in ("reload", "surface")
tmp = Path(os.environ["TMPDIR"])
shutil.copyfile("types.lsrk", tmp / "types.lsrk")
data = dict(group=name,compiler=os.environ["K_PIN"], rust=os.environ["EXACT3_PIN"],
            rustc=subprocess.check_output(["rustc","--version"],text=True).strip(),
            host=platform.platform(), combined="../evidence.json", replay=[])
for key in MODULES:
    if (key in SURFACE) != (name=="surface"):
        continue
    prior, cases = focused(key, read("oracle/vectors.txt"))
    path = tmp / f"{key}.lsrk"
    path.write_text(prior + read(implementation(key)) + cases)
    r = test_report(subprocess.check_output([os.environ["LASER"], "test", path, "--json"]), path)
    assert r["ok"] and r["passed"] > 0 and len(r["arms"]) == 3 and not r["fuel_exhausted"]
    print(key, r["passed"], r["arms"])
    data["replay"].append(dict(command=f"laser test $TMPDIR/{key}.lsrk --json",
                               per_arm=r["passed"],arms=r["arms"]))
if name == "reload":
    import reload_units
    data["units"] = reload_units.verify(tmp/"units")
else:
    import surface_units
    data["units"] = surface_units.verify(tmp/"units")
import unit_samples
if name == "surface":
    name = "controllers"
    data["group"] = name
data["mutation_samples"] = unit_samples.verify(name, reload_units if name == "reload" else surface_units)
Path(name,"evidence.json").write_text(json.dumps(data,indent=2)+"\n")
