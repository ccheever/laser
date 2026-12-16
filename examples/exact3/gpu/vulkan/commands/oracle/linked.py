"""Call the uninstrumented full archive and Wasm exports on the same Rust words."""
import hashlib, json, os, re, sys
from pathlib import Path
sys.path.insert(0,str(Path("../oracle").resolve()))
import group as g
import graph

target=Path(os.environ["CARGO_TARGET_DIR"])/"vulkan_join"
out=g.S/"linked"
out.mkdir(exist_ok=True)
if os.environ.get("GV_REBUILD_JOIN")=="1":graph.build()
rows=[]
for path in ("oracle/vectors","oracle/extended-vectors"):
    rows.extend(map(json.loads,Path(path).read_text().splitlines()))
names=sorted({row[0] for row in rows})
assert all(re.fullmatch("gv_[a-z_]+",s) for s in names)
exports=set(re.findall(r"@export_abi\npub fn (gv_\w+)", "\n".join(Path(p).read_text() for p in Path("join.txt").read_text().splitlines())))
assert exports|{"gv_preflight_begin"}==set(names)
with (out/"rows").open("w") as f:
    for name,q,expected,code in rows:
        assert len(q)==len(expected)
        print(name,code,len(q),*q,*expected,file=f)
(out/"calls.rs").write_text("match name {\n"+"".join(f'    "{name}" => k::{name}(&mut q),\n' for name in names)+'    _=>panic!()\n}\n')
args=["rustc","--edition=2024","-O","oracle/linked.rs","-L",f"native={target}","-lstatic=vulkan","-o",out/"native"]
g.run(args,"linked-build",env={"GV_INTERFACE":str(target/"abi/vulkan.rs"),"GV_CALLS":str(out/"calls.rs")})
report=json.loads((target/"build.json").read_text())["joined"]
providers=report["providers_sha256"]
assert providers and all(hashlib.sha256((target/name).read_bytes()).hexdigest()==h for name,h in providers.items())
assert hashlib.sha256((target/"vulkan.lsrk").read_bytes()).hexdigest()==report["sha256"]
data={"compiler":os.environ["K_PIN"],"exact3":os.environ["EXACT3_PIN"],"entries":names,
      "sha256":{name:hashlib.sha256((target/name).read_bytes()).hexdigest() for name in ("vulkan.lsrk",*sorted(providers))}}
for arm,cmd in [("native64",[out/"native"]),("wasm32",["node","oracle/linked.cjs",target/"vulkan.wasm"])]:
    data[arm]=int(g.run([*cmd,out/"rows"],"joined-"+arm))
    assert data[arm]==len(rows)
data["commands"]=g.commands
for row in g.commands:
    row["command"]=row["command"].replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR")
Path("oracle/joined.json").write_text(json.dumps(data,indent=2)+"\n")
print("Joined archive and Wasm",len(rows),"rows each",len(names),"entries")
