"""Exercise two more direct seam dependents on the same integrated archive."""
import json
import os
from pathlib import Path
import re
import shlex
import subprocess

evidence = Path("evidence.json")
data = json.loads(evidence.read_text())
evidence.unlink()
work = Path(os.environ["TMPDIR"])
cmd = ["cargo", "test", "--offline", "--locked",
       "--manifest-path", str(work / "integrated/Cargo.toml"),
       "-p", "caltrain-data", "-p", "exact-plan-analysis"]
result = subprocess.run(cmd, text=True, capture_output=True)
counts = [int(n) for n in re.findall(r"test result: ok\. (\d+) passed", result.stdout)]
if result.returncode or counts != [5, 28, 0, 0]:
    print(result.stdout, result.stderr)
    raise SystemExit("Additional dependent tests failed")
data["commands"].append(shlex.join(cmd).replace(str(work), "$TMPDIR"))
data["rung3"]["additional_dependents"] = dict(packages=["caltrain-data", "exact-plan-analysis"], counts=counts)
evidence.write_text(json.dumps(data, indent=2) + "\n")
print("Additional dependents", counts)
