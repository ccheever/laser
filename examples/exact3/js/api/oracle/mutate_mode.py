"""Run every execution-mode oracle vector in the kmutate copy."""
from pathlib import Path
import json, os, re, subprocess, sys

vectors = Path("oracle/vectors.txt").read_text()
cases = [v for v in vectors.split("@export_abi") if v.startswith("\npub fn test_ja_mode_")]
assert cases
cases.append(Path("oracle/mode_cases.lsrk").read_text())
if sys.argv[1:]==["fast"]:
    names=[re.search(r"pub fn (test_\w+)",v)[1] for v in cases]
    cases.append("@export_abi\npub fn ja_quick() -> u32:\n\tfacets no_gc, fuel\n"+
                 "".join(f"\tif not {n}(): return 0\n" for n in names)+"\treturn 1\n")
path = Path(os.environ.get("KMUTATE_ROOT","."))/"joined.lsrk"
path.write_text(Path("execution_mode.lsrk").read_text() + "\n".join(cases))
if sys.argv[1:]==["fast"]:
    output=subprocess.check_output([os.environ["LASER"],"run",path,"--entry","ja_quick"],text=True)
    assert output.strip()=="1"
    sys.exit(0)
run = subprocess.run([os.environ["LASER"],"test",path,"--json"],capture_output=True,check=True)
stats = json.loads(run.stdout)
assert stats["ok"] and stats["passed"] == len(cases)
