import os, json, platform, subprocess, sys, re
from pathlib import Path as P
env=os.environ
name=P.cwd().name
package="exact-game-"+("web-" if name=="sounding" else "")+name
out=P(env["CARGO_TARGET_DIR"])/("port-"+name)
out.mkdir(exist_ok=True)
laser=env["LASER"]
mode=sys.argv[1] if len(sys.argv)>1 else "check"
logs=[]
def run(*args,**kw):
    cmd=list(map(str,args))
    print(" ".join(cmd),flush=True)
    logs.append(" ".join(cmd).replace(laser,"$LASER").replace(str(out),"$OUT").replace(env.get("RUST_TREE","(unset)"),"$RUST_TREE"))
    r=subprocess.run(cmd,stdout=subprocess.PIPE,text=True,**kw)
    if r.returncode:
        print(r.stdout[-3000:])
        sys.exit(1)
    return r.stdout.strip()
files=P("order").read_text().split()
src="\n".join(P(x).read_text() for x in files)
k=out/(name+".lsrk")
k.write_text(src)
def test(text):
    entry=out/"suite.lsrk"
    entry.write_text(text+"\n"+P("oracle/vectors.lsrk").read_text())
    report=json.loads(run(laser,"test",entry,"--json"))
    assert report['ok'] and report['passed'] and len(report['entries'])==1 and report["entries"][0]["status"]=="complete"
    return report["passed"]
if mode=="test":
    print(test(src))
    sys.exit()
game=P(env["RUST_TREE"])/"game"
def compile_oracle():
    arts=run("cargo","build","--offline","--locked","-p",package,"--message-format=json",cwd=game)
    libs={}
    dirs=set()
    for row in arts.splitlines():
        a=json.loads(row)
        for f in a.get("filenames",[]):
            if f.endswith((".rlib",".so",".dylib")):
                dirs.add(P(f).parent)
                if f.endswith(".rlib"): libs[a['target']['name']]=f
    args=["rustc","--edition=2021","-O","oracle/main.rs","-o",out/"reference"]
    for d in sorted(dirs): args+=["-L","dependency="+str(d)]
    for dep in P("oracle/imports").read_text().split(): args+=["--extern",dep+"="+libs[dep]]
    run(*args)
compile_oracle()
vectors=run(out/"reference")+"\n"
if mode=="record": P("oracle/vectors.lsrk").write_text(vectors)
assert vectors==P("oracle/vectors.lsrk").read_text()
def verify():
    report=run(laser,"verify",k,"--lean")
    print(report[-350:])
    yes,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',report).groups())
    return dict(approved=yes,residual=total-yes)
version=run(laser,"--version")
assert env["K_PIN"] in version
evidence=dict(host=platform.platform(),compiler=version,compiler_pin=env["K_PIN"],rust_pin=env["EXACT3_PIN"],rustc=run("rustc","--version"),lean=verify(),tests=test(src),commands=logs)
for pair in P("oracle/faults").read_text().splitlines():
    before,after=pair.split(" => ")
    assert before in src
    bad=out/"bad.lsrk"
    bad.write_text(src.replace(before,after,1)+"\n"+vectors)
    r=subprocess.run([laser,"test",bad,"--json"],capture_output=True,text=True)
    assert r.returncode==1 and json.loads(r.stdout)["failed"]>0,pair
    evidence.setdefault("refused",[]).append(pair)
P("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
