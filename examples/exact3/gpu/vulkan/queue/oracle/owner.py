"""Compose the queue with the shared device table and Vulkan rows."""
from pathlib import Path
import csv, json, re, sys
sys.path.insert(0,str(Path("../oracle").resolve()))
import group as g
import fault_run as faults
import laser_report

unit=sys.argv[2] if len(sys.argv)>2 else "commit"
assert unit in ("commit","frame")
source=unit+".lsrk"
g.S=g.S/unit
s=g.S
s.mkdir(exist_ok=True)
def provider(path):
    return Path(path).read_bytes()

def sources():
    files={p.name:p.read_bytes() for p in map(Path,["../shared.lsrk","../shared/objects.lsrk",
        "../vendor/device/shared/handle.lsrk","device/commit.lsrk"])}
    files["imports"]=b'from "handle.lsrk" import GdHandle, gd_handles_new, gd_handle_new, gd_handle_create, gd_handle_value\n'
    files["providers"]=b"\n".join(map(provider,["../commands/commands.lsrk","../present/present.lsrk",
                                        "generation.lsrk","submit.lsrk"]))
    files["tests"]=provider("oracle/commit_tests.lsrk")
    files["wasm.cjs"]=provider("../oracle/wasm.cjs")
    return files

if unit=="frame":
    body=provider("owner/"+source)
    files={name:provider("../"+("shared/" if name!="shared.lsrk" else "")+name)
           for name in re.findall('^from "(.+?)" import',body.decode(),re.M)}
    files.update({source:body,"tests":provider("oracle/frame_tests.lsrk"),
                  "imports":b"","providers":b"","wasm.cjs":provider("../oracle/wasm.cjs")})
else:
    files=sources()
for key,body in files.items():
    (s/key).write_bytes(body)
path=s/"trial.lsrk"
path.write_bytes(files["imports"]+files[source]+files["providers"]+files["tests"])
stats={}
for target,flag,out in [("native64","--static-lib","libtrial.a"),("wasm32","-o","trial.wasm")]:
    report=g.run([g.laser,"build",path,"--target="+target,"--release","--lean",flag,s/out],target)
    yes,total=map(int,re.search(r"LEAN (\d+)/(\d+)",report).groups())
    stats[target]=dict(approved=yes,total=total,residual=total-yes)
result=laser_report.check(json.loads(g.run([g.laser,"test",path,"--json"],"arms")),path)
wasm=int(g.run(["node",s/"wasm.cjs",s/"trial.wasm"],"wasm"))
assert result["passed"]==wasm>0
print("integration",stats,wasm,flush=True)
if g.mode=="test": sys.exit(0)
key="queue/"+unit
cmds=faults.commands(f"cat imports {source} providers tests > mutated.lsrk && ")
record=Path("oracle/owner-sweep.json" if unit=="commit" else "oracle/frame-sweep.json")
saved=json.loads(record.read_text()) if record.exists() else None
if faults.matches(key,saved,files,cmds):
    faults.reuse(key,saved)
else:
    saved,bad=faults.campaign(key,source,files,cmds)
    with open("mutation-survivors.tsv") as f:
        reasons={(r["file"],r["line"],r["was"],r["became"]):r["reason"] for r in csv.DictReader(f,delimiter="\t")}
    for r in bad:
        assert reasons.get((source,r["line"],r["was"],r["became"])),bad
    saved["equivalent"]=bad
    record.write_text(json.dumps(saved,indent=2)+"\n")
data=json.loads(Path("evidence.json").read_text())
data[unit]=dict(mutations=saved,lean=stats,arms=result["arms"],tests=wasm,wasm=wasm,commands=g.commands,files=faults.inputs(files))
Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
