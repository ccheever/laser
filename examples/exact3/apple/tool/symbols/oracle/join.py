"""Optional combined check. Assemble via the lead's graph in writer order."""
import os, re, sys, json, shutil, subprocess, hashlib
from pathlib import Path

root=Path.cwd()
folder=Path(os.environ["TMPDIR"])/"joined"
folder.mkdir(exist_ok=True)
os.environ["AT_WORK"]=str(folder)
os.chdir(root.parent)
sys.path.insert(0,str(Path("oracle").resolve()))
import combined

groups=[row["group"] for row in combined.manifest() if list(combined.sources(row["group"]))]
source,paths=combined.graph(groups)
# PLAN permits normalization only in the scratch join. In particular the
# shared digest module uses two spaces and controls uses tabs.
source=re.sub(r"^(?:  )+",lambda m:"\t"*(len(m.group())//2),source,flags=re.M)
shutil.copyfile("types.lsrk",folder/"types.lsrk")
(folder/"apple_join.lsrk").write_text(source)
cmd=["build","apple_join.lsrk","--release","--lean","--static-lib","libjoin.a"]
result=subprocess.run([os.environ["LASER"],*cmd],cwd=folder,capture_output=True,text=True)
log=result.stdout+result.stderr
(folder/"joined.log").write_text(log)
print(groups,log[:1000])
if result.returncode: raise SystemExit(result.returncode)
a,b=map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
(root/"joined.json").write_text(json.dumps(dict(command="laser "+" ".join(cmd),compiler_pin=os.environ["K_PIN"],
    groups=groups,sources=len(paths),sha256=hashlib.sha256(source.encode()).hexdigest(),approved=a,residual=b-a),indent=2)+"\n")
