"""Mutate just one file in scratch. All unchanged providers come from the live join."""
from pathlib import Path
import hashlib,json,os,subprocess,sys
sys.path.insert(0,"oracle")
from check import build,root,laser
from join import library

group=Path("geometry")
base=build/"sweep"
source=base/"input/geometry"
source.mkdir(parents=True,exist_ok=True)
work=base/"work"
work.mkdir(exist_ok=True)
env=dict(os.environ,P3_SNAPSHOT=str(root),P3_BUILD=str(work),P3_RUNNER=str(root/"oracle/sweep.py"),TMPDIR=str(work))
probe=(group/"oracle/replay.lsrk").read_text()
code=library(extra=probe,groups=["rotation","convex","mesh","geometry"])+"\n"+probe
sha=lambda buf:hashlib.sha256(buf).hexdigest()
result=dict(compiler=subprocess.check_output([laser,"--version"],text=True).strip(),
            replay=sha(code.encode()),vectors=sha((group/"oracle/vectors.txt").read_bytes()),trials={})
names=(group/"join").read_text().split()
for name in sorted(names,key=lambda x:x not in ("dispatch.lsrk","shape.lsrk")):
    item=group/name
    (source/name).write_bytes(item.read_bytes())
    cmd=["kmutate",str(item),"--root",".","--run",f'python3 -B "$P3_RUNNER" "$P3_SNAPSHOT" {item}',
         "--max","150" if name in ("dispatch.lsrk","shape.lsrk") else "2","--out",str(work/"survived.tsv")]
    p=subprocess.run(cmd,cwd=source.parent,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    print(name,p.returncode,p.stdout,flush=True)
    assert p.returncode in (0,1) and (work/"survived.tsv").exists()
    result["trials"][name]=dict(source=sha(item.read_bytes()),command=cmd[:-2],output=p.stdout.replace(str(work),"$BUILD"),
                               survivors=(work/"survived.tsv").read_text().replace(str(work),"$BUILD"))
    (base/"sweep.json").write_text(json.dumps(result,indent=2)+"\n")
    (source/name).unlink()
    (work/"survived.tsv").unlink()
(group/"sweep.json").write_bytes((base/"sweep.json").read_bytes())
