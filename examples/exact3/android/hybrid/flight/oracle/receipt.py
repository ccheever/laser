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
receipt.write_text(json.dumps(data, indent=2)+"\n")
