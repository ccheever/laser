"""Run one isolated K subject with only its own oracle observations."""
import json
import os
from pathlib import Path
import subprocess
import sys

laser = os.environ["LASER"]
subject = Path(sys.argv[1])
declarations = [line for line in subject.read_text().splitlines() if not line.startswith("from ")]
body = Path("prefix.inc").read_text()+"\n"+"\n".join(declarations)+"\n"+Path("tests.inc").read_text()
Path("trial.lsrk").write_text(body)
if sys.argv[2] == "fast":
    subprocess.run([laser, "build", "trial.lsrk", "--target=wasm32", "--lean", "--release",
                    "--wasm-ld-arg=-zstack-size=524288", "-o", "trial.wasm"], check=True)
    subprocess.run(["node", "trial.js"], check=True)
else:
    output = subprocess.check_output([laser, "test", "trial.lsrk", "--json",
                                      "--native-timeout-ms", "3600000", "--pilot-fuel", "200000000"])
    result = json.loads(output)
    assert result["ok"] and not result["entry_errors"] and not result["fuel_exhausted"]
    entry, = result["entries"]
    assert entry["path"] == "trial.lsrk" and entry["status"] == "complete"
    assert result["passed"] == len(entry["tests"]) > 0
    assert all(t["status"] == "passed" for t in entry["tests"])
    Path("passed.json").write_text(json.dumps(dict(arms=result["arms"],
        tests=[t["name"] for t in entry["tests"]]), indent=2)+"\n")
