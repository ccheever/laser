"""Attach the separately executed package and product comparisons."""
from pathlib import Path
import json
import os
import sys

work = Path(os.environ["TMPDIR"])
receipt = Path("flight/evidence.json")
data = json.loads(receipt.read_text())
data["products"] = json.loads((work / "products.json").read_text())
integration = json.loads((work / "integrated.json").read_text())
data["rung3"] = dict(established=False, package=integration,
                     reason="No downstream Cargo package" if not integration["dependents"]
                     else "Dependent tests still required")
data["mechanical"].update(fresh=sys.argv[1] == "audit", hashes="oracle/sweep.json",
                          command='kmutate flight/FILE.lsrk --root . --run \'CARGO_TARGET_DIR="$KMUTATE_ROOT/target" ./flight/check.sh mutant\' --jobs 2 --max 40')

if sys.argv[1] == "audit":
    data["mechanical"]["command"] = (
        "kmutate flight/FILE.lsrk --root . "
        """--fast 'CARGO_TARGET_DIR="$KMUTATE_ROOT/target" ./flight/check.sh mutant' """
        """--run 'CARGO_TARGET_DIR="$KMUTATE_ROOT/target" ./flight/check.sh replay' --jobs 2 --max 40""")
else:
    data["mechanical"]["integration_inputs"] = "oracle/seam-inputs.json"

sys.path.insert(0, str(Path("flight/oracle/probes").resolve()))
import run
import sweep

data["portable"] = {}
for name in ["assistive","paint"]:
    audit = sweep.sweep(name, renew=sys.argv[1]=="audit")
    info = run.check(name, 1_000_000)
    pending = run.command([run.laser, "test", str(Path("flight/repro",name+".lsrk").resolve())], work)
    assert "1/1 passed" in pending and "Native -O3 == ASan/UBSan == Pilot" in pending
    data["portable"][name] = dict(info, mechanical=audit, device_replayed=False)
receipt.write_text(json.dumps(data, indent=2)+"\n")
