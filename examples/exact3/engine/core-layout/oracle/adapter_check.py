"""Keep failed integrated checks visible in the receipt and exit status."""
import json
import os
from pathlib import Path
import subprocess
import sys

work = Path(os.environ["work"])
path = Path("evidence.json")
receipt = json.loads(path.read_text())
output = work / "integration.json"
output.unlink(missing_ok=True)
p = subprocess.run([sys.executable, "oracle/integrate.py"])
integration = json.loads(output.read_text())
assert integration["digest"] == receipt["k_sha256"]
receipt["rungs"]["3"] = dict(command="python3 oracle/integrate.py",
                              packages=integration["results"],
                              complete=False)
path.write_text(json.dumps(receipt, indent=2)+"\n")
sys.exit(p.returncode)
