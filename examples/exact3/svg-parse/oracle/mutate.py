"""Run one source edit at a time. A compile error never kills a mutant."""
import os
from pathlib import Path
import subprocess
import sys

d = Path(os.environ["D"])
failures = []
lines = Path("oracle/mutations.txt").read_text().splitlines()
for i, line in enumerate(lines, 1):
    label, before, after = line.split("|")
    if len(sys.argv)>1 and label not in sys.argv[1:]:
        continue
    stem = "schema_test" if label=="schema" else "replay"
    source = (d / (stem+".lsrk")).read_text()
    assert before in source and before!=after
    f = d/"mutant.lsrk"
    f.write_text(source.replace(before,after,1))
    result = subprocess.run([os.environ["LASER"],"test",str(f),"--target=native64"],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (d/f"mutation-{i}.log").write_text(result.stdout)
    refused = [x for x in result.stdout.splitlines() if "FAIL test_svg_" in x]
    if result.returncode==0 or not refused:
        failures.append(label)
        print(i, label, result.stdout[:500],flush=True)
    else:
        print(i, label, len(refused), refused[0][:95],flush=True)
if failures:
    raise SystemExit(f"unconfirmed mutations {failures}")
print("all selected mutations rejected")
