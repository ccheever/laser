"""Run every execution-mode oracle vector in the kmutate copy."""
from pathlib import Path
import json, os, subprocess

vectors = Path("oracle/vectors.txt").read_text()
cases = [v for v in vectors.split("@export_abi") if v.startswith("\npub fn test_ja_mode_")]
assert len(cases) == 41
path = Path("joined.lsrk")
path.write_text(Path("execution_mode.lsrk").read_text() + "\n".join(cases))
run = subprocess.run([os.environ["LASER"],"test",path,"--json"],capture_output=True,check=True)
stats = json.loads(run.stdout)
assert stats["ok"] and stats["passed"] == len(cases)
