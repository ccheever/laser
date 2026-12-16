"""Use the lead driver. Add flight and session for the capability-door tests."""
import hashlib
import json
import os
from pathlib import Path
import re
import sys

sys.path.insert(0,str(Path.cwd()/"oracle"))
import group

# Keep the replay graph independent of the installed adapters. The
# capture is made on Rust and all three replays use only this group.
groups = ["effects", "flight", "session"]
assert [n for n in group.combined.groups() if n in groups] == groups
group.inputs = group.combined.joined(group.work,groups)
os.environ["AH_EFFECTS_JOINED"] = "1"
group.main()
evidence = group.root/"evidence.json"
result = json.loads(evidence.read_text())
assert result["compiler"] == os.environ["K_PIN"]
abi = (group.work/"abi/hybrid.rs").read_text()
assert result["compiler"][:12] in abi.splitlines()[0]

# Check each actual effect binding against the negative controls.
used = set()
for p in (group.oracle/"adapter").glob("*.rs"):
    used.update(re.findall(r"\bk::(ah_\w+)\(", p.read_text()))
assert used and used <= set(result["adapter"]["bypass_refused"]), sorted(used-set(result["adapter"]["bypass_refused"]))
result["adapter"]["effect_entries"] = sorted(used)
result["adapter"]["groups"] = groups
log = (group.work/"integrated.log").read_text()
cases = re.findall(r"^test (capability_door::\w+) \.\.\. ok$",log,re.M)
reference = Path(os.environ["RUST_TREE"])/"android/hybrid/tests/apps/capability_door.rs"
assert cases and set(cases) == {"capability_door::"+name for name in re.findall(r"#\[test\]\s*fn (\w+)",reference.read_text())}
result["adapter"]["capability_door"] = cases
probes = re.findall(r"^test ((?:\w+::)*ah_\w+) \.\.\. ok$",log,re.M)
result["adapter"]["extra_probes"] = probes
result["adapter"]["upstream_passed"] = result["adapter"]["passed"]-len(probes)
result["adapter"]["ignored_cases"] = re.findall(r"^test (\S+) \.\.\. ignored",log,re.M)
result["replay"]["inputs"] = ["effects"]
result["replay"]["sha256"] = hashlib.sha256((group.work/"cases.lsrk").read_bytes()).hexdigest()
result["rustflags"] = group.c.FLAGS
result["mechanical"]["source_and_test_key"] = hashlib.sha256(
    (result["compiler"]+result["replay"]["sha256"]).encode()+
    b"".join((group.work/s).read_bytes() for s in ("types.lsrk","text.lsrk","error.lsrk"))
).hexdigest()
evidence.write_text(json.dumps(result,indent=2)+"\n")
print("Upstream",result["adapter"]["upstream_passed"],"extra",len(probes),"ignored",result["adapter"]["ignored"])
