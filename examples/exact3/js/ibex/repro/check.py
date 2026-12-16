"""Reach the unimplemented dependency calls and guard the normalized URL key."""
import json, os, subprocess, sys
from pathlib import Path

sys.path.insert(0, "oracle")
import audit, deps, results

api=Path("vendor/js/api")
types=(api/"types.lsrk").read_text()
faults=(api/"faults.lsrk").read_text()
dispatcher=types[types.index("record JaDispatcher:"):]
dispatcher+=faults[faults.index("pub fn ja_retires"):faults.index("\n\n",faults.index("pub fn ja_retires"))]+"\n"
dispatcher+=(api/"dispatch.lsrk").read_text()
body=Path("vendor/base/text.lsrk").read_text()+deps.crypto()+deps.origins()+dispatcher
for module in ("strings","wire","actor","capsec","capsec_carriers","carrier","local","host","intl","lib","origins","turn_host","web_events"):
    body+=Path(module+".lsrk").read_text()
tests=sorted(Path("repro").glob("*.lsrk"))
body+="".join(p.read_text() for p in tests)
# The API dispatcher's record constructor is present in the joined source.
audit.scan(body)
out=Path(os.environ["CARGO_TARGET_DIR"])/"ibx_witnesses.lsrk"
out.parent.mkdir(parents=True,exist_ok=True)
out.write_text(body)
p=subprocess.run([os.environ["LASER"],"test",out,"--json"],capture_output=True,text=True)
if p.returncode:
    sys.exit(p.stderr+p.stdout)
v=json.loads(p.stdout)
results.complete(v,out)
assert v["ok"] and v["passed"]==body.count("pub fn test_ibx_") and len(tests)==14
print(v["passed"],"boundary witnesses",v["arms"])

rows = Path("repro/limits/label_rows.lsrk")
p = subprocess.run([os.environ["LASER"], "test", rows, "--json"], capture_output=True, text=True)
if p.returncode:
    sys.exit(p.stderr + p.stdout)
v = json.loads(p.stdout)
results.complete(v, rows)
assert v["ok"] and v["passed"] == 1
print("fixed record loan", v["passed"], v["arms"])
