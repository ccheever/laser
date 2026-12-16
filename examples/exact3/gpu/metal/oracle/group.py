"""Common driver for Metal groups. Run from the directory containing join.txt."""
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys

group = Path.cwd().name
sys.path.insert(0, str(Path("oracle").resolve()))
import spec

work = Path(os.environ["TMPDIR"]).resolve()
laser = os.environ["LASER"]
mode = sys.argv[1] if len(sys.argv)>1 else "check"
assert mode in ("check", "verify-seeds", "seed", "build", "replay", "record", "harvest")
commands = []


def run(args, log, negative=False):
    p = subprocess.run(args, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (work/log).write_text(p.stdout)
    name = " ".join(map(str,args)).replace(str(work),"$TMPDIR").replace(laser,"$LASER")
    commands.append(dict(command=name, exit=p.returncode))
    if bool(p.returncode)!=negative:
        print(p.stdout[-3000:],file=sys.stderr)
        sys.exit(f"{name} exited {p.returncode}")
    return p.stdout


def test(negative=False):
    data=json.loads(run([laser,"test",work/"cases.lsrk","--json"],"replay.log",negative))
    from test_report import completed
    completed(data,work/"cases.lsrk",negative=negative)
    if negative:
        assert data["failed"]>0
        return data["failed"]
    assert data["ok"] and data["passed"]>0
    return {k:data[k] for k in ["arms","passed","failed"]}


def generate():
    expressions=Path("oracle/vectors").read_text().splitlines()
    rows=[Path("oracle/replay.lsrk").read_text()]
    if group=="archive":
        stream=Path("oracle/stream_test.lsrk").read_text()
        if mode=="replay" and os.environ.get("GM_FOCUS")=="stream":
            expressions=[x for x in expressions if x.startswith(("gm_test_stream(","gm_test_header(","gm_stream_"))]
            rows=[stream]
        else:
            imports,*body=stream.splitlines()
            rows=[imports,rows[0],*body]
    chunk=getattr(spec,"batch",10)
    for i in range(0,len(expressions),chunk):
        rows += [f"pub fn test_gm_{group}_{i}() -> bool:", "\tfacets fuel"]
        rows += getattr(spec,"prelude",[])
        rows += [f"\tif not ({e}): return false" for e in expressions[i:i+chunk]]
        rows.append("\treturn true")
    (work/"cases.lsrk").write_text("\n".join(rows)+"\n")
    return len(expressions)


def mutations():
    import seeded

    def prepare(name):
        generate()
        vectors=[Path("oracle/vectors"),Path("oracle/replay.lsrk")]
        if group=="archive":
            vectors.append(Path("oracle/stream_test.lsrk"))
        return work/"cases.lsrk",vectors

    edits=[(module.name,*edit) for edit in spec.faults]+getattr(spec,"extra_faults",[])
    labelled=[(name,a+" -> "+b,a,b) for name,a,b in edits]
    return seeded.check(group,work,labelled,prepare,test,mode=="seed")


module=work/("gm_"+group+".lsrk")
for path in [Path("../shared.lsrk"),Path("../vendor/base/007/digest.lsrk"),Path("../reports/duration.lsrk"),
             *(Path("../shared",s) for s in getattr(spec,"shared",[])),
             *(Path(s) for s in Path("join.txt").read_text().splitlines())]:
    shutil.copyfile(path,work/path.name)
if group=="archive":
    import archive_digest
    archive_digest.stage("..",work)
entry=module
if getattr(spec,"link",False):
    entry=work/"link.lsrk"
    shutil.copyfile("link.lsrk",entry)
if mode in ("verify-seeds","seed"):
    mutations()
    sys.exit()
if mode=="replay":
    generate()
    print(test())
    sys.exit()
out=run([laser,"build",entry,"--release","--lean","--emit-abi",work/"abi",
         "--static-lib",work/"libcandidate.a"],"build.log")
sites=re.search(r"(?:LEAN )?(\d+)/(\d+)(?: CheckIr sites approved by Lean|[)])",out)
if sites:
    approved,total=map(int,sites.groups())
else:
    assert "no sites" in out,out
    approved=total=0
if mode=="build": sys.exit()
root=Path(os.environ["RUST_TREE"])/"gpu/metal"
(work/"original.rs").write_text(spec.source(root))
if group=="archive":
    shutil.copyfile("oracle/adapter/wide.rs",work/"wide.rs")
for source in Path("oracle").glob("*.rs"):
    shutil.copyfile(source, work/source.name)
run(["rustc","--edition=2024","-O",*getattr(spec,"flags",[]),work/"reference.rs","-L",work,"-lstatic=candidate",
     "-o",work/"reference"],"rustc.log")
observed=run([work/"reference"],"observed")
saved=Path("oracle/vectors")
if mode in ("record","harvest") and not (hasattr(spec,"host_filter") and platform.system()!="Darwin"): saved.write_text(observed)
expected=saved.read_text()
skipped=[]
if hasattr(spec,"host_filter") and platform.system()!="Darwin":
    if mode in ("record","harvest"):
        sys.exit("Seeded Apple callback fixtures must be recorded on macOS")
    expected=spec.host_filter(expected)
    skipped.append("Apple-only test seed ResumeKeepsGeneration (K fixture replayed)")
    print(skipped, flush=True)
assert observed==expected,"Rust observations differ from oracle/vectors"
if mode=="harvest": sys.exit()
n=generate()
tests=test()
print(group,n,tests,flush=True)
generated={}
if getattr(spec,"generated",False):
    generated=json.loads(run([work/"reference","generated"],"generated.log"))
    print(generated,flush=True)
ownership=spec.ownership(work,laser,run) if hasattr(spec,"ownership") else None
faults=mutations()
report=dict(host=[platform.system(),platform.machine()],compiler=os.environ["K_PIN"],
            exact3=os.environ["EXACT3_PIN"],rustc=run(["rustc","--version"],"version.log").strip(),
            commands=commands,rung1=dict(approved=approved,residual=total-approved),
            rung2=dict(vectors={group:n},generated=generated,refused=faults,seeded="verified",**tests))
if ownership: report["rung2"]["adapter_controls"]=ownership
if skipped: report["rung2"]["skipped"]=skipped
Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
