"""Bound the per-file sweep and reuse only a matching replay on the same compiler."""
from pathlib import Path
import hashlib,json,os,subprocess,sys
sys.path.insert(0,"oracle")
from check import build,root,laser
from join import library

group=Path("geometry")
base=build/"sweep"
source=base/"input/geometry"
work=base/"work"
env=dict(os.environ,P3_SNAPSHOT=str(root),P3_RUNNER=str(root/"oracle/sweep.py"),TMPDIR=str(work))
probe=(group/"oracle/replay.lsrk").read_text()
code=library(extra=probe,groups=["rotation","convex","mesh","geometry"])+"\n"+probe
sha=lambda buf:hashlib.sha256(buf).hexdigest()
inputs=dict(compiler=subprocess.check_output([laser,"--version"],text=True).strip(),
            replay=sha(code.encode()),vectors=sha((group/"oracle/vectors.txt").read_bytes()),
            scripts={str(p):sha(p.read_bytes()) for p in map(Path,("oracle/sweep.py","oracle/group.mjs",
                        "oracle/join.py","oracle/check.py","oracle/contact_arenas.py","geometry/oracle/providers"))})
result=dict(inputs,trials={})
names=(group/"join").read_text().split()
output=group/"sweep.json"
for path in (output,base/"sweep.json"):
    if path.exists():
        saved=json.loads(path.read_text())
        if all(saved.get(k)==v for k,v in inputs.items()):
            result["trials"].update(saved["trials"])
for name in sorted(names,key=lambda x:x not in ("dispatch.lsrk","shape.lsrk")):
    item=group/name
    digest=sha(item.read_bytes())
    if result["trials"].get(name,{}).get("source")==digest: continue
    if "verify" in sys.argv:
        raise RuntimeError(f"stale sweep for {name}, run geometry/check.sh mutate")
    source.mkdir(parents=True,exist_ok=True)
    work.mkdir(parents=True,exist_ok=True)
    (source/name).write_bytes(item.read_bytes())
    # Each worker receives a private copy, including its compiler output.
    runner='P3_BUILD="$PWD" python3 -B "$P3_RUNNER" "$P3_SNAPSHOT" '+str(item)
    cmd=["kmutate",str(item),"--root",".","--run",runner,"--jobs","2",
         "--max","10" if name in ("dispatch.lsrk","shape.lsrk") else "2","--out",str(work/"survived.tsv")]
    p=subprocess.run(cmd,cwd=source.parent,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    print(name,p.returncode,p.stdout,flush=True)
    assert p.returncode in (0,1) and (work/"survived.tsv").exists()
    result["trials"][name]=dict(source=digest,command=cmd[:-2],output=p.stdout.replace(str(work),"$BUILD"),
                               survivors=(work/"survived.tsv").read_text().replace(str(work),"$BUILD"))
    (base/"sweep.json").write_text(json.dumps(result,indent=2)+"\n")
    (source/name).unlink()
    (work/"survived.tsv").unlink()
assert set(names)==set(result["trials"])
if "verify" not in sys.argv: output.write_text(json.dumps(result,indent=2)+"\n")
print("Verified sweep inputs for",len(names),"files")
