"""Record real Cargo dependents, suite membership, and the tested ABI."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

root=Path("jni")
work=Path(os.environ["TMPDIR"])
source=Path(os.environ["RUST_TREE"])
evidence=root/"evidence.json"
data=json.loads(evidence.read_text())
with (root/"coverage.csv").open() as stream:
    rows=list(csv.DictReader(stream))
assert len({r["rust_path"] for r in rows})==len(rows)
source_hashes=json.loads((root/"oracle/sources.json").read_text())
assert set(source_hashes)=={r["rust_path"] for r in rows}
for row in rows:
    file=row["rust_path"]
    assert source_hashes[file]==hashlib.sha256((source/file).read_bytes()).hexdigest(),file
    assert len((source/row["rust_path"]).read_text().splitlines())==int(row["rust_lines"])
    for name in row["k_paths"].split():
        assert (root/name).is_file()
cmd=["cargo","metadata","--offline","--locked","--format-version","1","--no-deps"]
packages=json.loads(subprocess.check_output(cmd,cwd=source))["packages"]
assert any(p["name"]=="exact-android" for p in packages)
data["commands"].append(" ".join(cmd))
data["source_hashes"]="oracle/sources.json"
data["workspace"]=dict(packages=len(packages),dependents=sorted(p["name"] for p in packages
    if any(d["name"]=="exact-android" for d in p["dependencies"])))
streams={"regions":"ah_generated_regions"}
data["generated_streams"]={}
for key, case in streams.items():
    for phase in ("capture","integrated"):
        assert re.search(r"^test [^ ]*::"+case+r" \.\.\. ok$",(work/(phase+".log")).read_text(),re.M)
    data["generated_streams"][key]=dict(count=1000000,bytes=(work/(key+".bin")).stat().st_size)
assert (root/"oracle/focused/dispatch.lsrk").read_bytes().startswith((root/"../vendor/scene/bytes.lsrk").read_bytes())
data["maximum_probe"]=(work/"maximum.txt").read_text().splitlines()
original_cases={}
for phase,name in [("capture","reference"),("integrated","adapter")]:
    log=(work/f"{phase}.log").read_text()
    ran=re.findall(r"^test (\S+) \.\.\. ok$",log,re.M)
    extra=[test for test in ran if test.split("::")[-1].startswith("ah_")]
    assert len(ran)==data[name]["passed"]
    labels=sorted((n,r) for n,r in re.findall(r"^test (\S+) \.\.\. (ok|ignored)",log,re.M)
                  if n not in extra)
    original_cases[name]=labels
    data[name]["case_sha256"]=hashlib.sha256(json.dumps(labels).encode()).hexdigest()
    data[name]["additional_tests"]=extra
    data[name]["original_passed"]=len(ran)-len(extra)
    data[name]["skipped"]=re.findall(r"^test (\S+) \.\.\. ignored",log,re.M)
assert original_cases["reference"]==original_cases["adapter"]
selected=set(name.partition("@")[0] for name in data["adapter"]["bypass_refused"])
exports=set(re.findall(r"@export_abi\npub fn (ah_\w+)\(",(work/"hybrid.lsrk").read_text()))
vendor_calls=set(re.findall(r"k::(motion_\w+)\(",(root/"oracle/adapter/convert.rs").read_text()))
exports.update(vendor_calls)
import seams
delegated=seams.imports()-selected
assert exports==selected|delegated, (exports-selected-delegated,selected-exports)
owned=set(re.findall(r"@export_abi\npub fn (ah_\w+)\(","\n".join(f.read_text() for f in root.glob("*.lsrk"))))
assert owned<=selected
joined=json.loads((work.parents[1]/"joined.json").read_text())
assert set(joined["bypass_refused"])==(set(" ".join(seams.providers.values()).split())|seams.layout_calls)
data["joined"]=joined
data["adapter"]["provider_exports"]=sorted(delegated)
exports=selected
data["adapter"]["exports"]=len(exports)
# Run the matching original Rust fixture under each fault selection too.
# The bypass gate requires a failing test. An adapter returning the Rust
# answer independently will pass that fixture and must be rejected.
restored = {}
for cmd in data["commands"]:
    if not cmd.startswith("AH_SKIP="):
        continue
    key, target, test = cmd.split()
    entry=key.split("=")[1]
    assert target=="exact_android" and entry not in restored
    out=subprocess.check_output([work/"original-tests",test],env=dict(os.environ,AH_SKIP=entry),text=True)
    cases=re.findall(r"^test (\S+) \.\.\. ok$",out,re.M)
    failures=re.findall(r"^test (\S+) \.\.\. FAILED$",(work/("bypass_"+entry+".log")).read_text(),re.M)
    assert cases and failures and set(failures)<=set(cases),entry
    restored[entry]=cases
assert set(restored)==set(data["adapter"]["bypass_refused"])
data["adapter"]["stock_controls"]=restored
data["mechanical"]["fresh"]=False
data["mechanical"]["hashes"]=["oracle/sweep.sha256","oracle/original-sweep.json","oracle/sweeps.json"]
data["commands"].append("python3 jni/oracle/sweep.py"+(" refresh" if sys.argv[1]=="audit" else ""))
evidence.write_text(json.dumps(data,indent=2)+"\n")
print("Checked",len(rows),"coverage rows and",len(exports),"ABI entries")
