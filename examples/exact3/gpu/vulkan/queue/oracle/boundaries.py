"""Verify that each reported boundary is reachable. No native Vulkan credit."""
from pathlib import Path
import json,os,subprocess,shutil,sys
root=Path(os.environ["S"])/"boundaries"
root.mkdir(exist_ok=True)
(root/"queue_steps.lsrk").write_text("\n".join(Path(name+".lsrk").read_text()
    for name in ["generation","register","submit","poll"]))
shutil.copyfile("../present/present.lsrk",root/"present.lsrk")
paths=sorted(Path("repro").glob("*.lsrk"))
assert len(paths)==7
for p in paths: shutil.copyfile(p,root/p.name)
names=[p.name for p in paths]
cmd=["test",*names,"--json"]
r=subprocess.run([os.environ["LASER"],*cmd],cwd=root,text=True,capture_output=True)
if r.returncode: print(r.stdout[-3000:],r.stderr[-1000:])
r.check_returncode()
report=json.loads(r.stdout)
assert report["ok"] and report["test_report_version"]==2 and report["entry_errors"]==0
assert report["arms"]==["native-o3","native-asan-ubsan","pilot"]
assert [e["path"] for e in report["entries"]]==names
for e in report["entries"]:
    assert e["status"]=="complete" and e["tests"] and all(t["status"]=="passed" for t in e["tests"])
assert report["passed"]==sum(len(e["tests"]) for e in report["entries"])
print("repro boundaries",report["passed"],flush=True)
if "test" not in sys.argv[1:]:
    p=Path("evidence.json")
    d=json.loads(p.read_text())
    d["boundaries"]=dict(command=["$LASER",*cmd],arms=report["arms"],passed=report["passed"])
    p.write_text(json.dumps(d,indent=2)+"\n")
