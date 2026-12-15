from harvest import ledger,ledger_cases
import os, sys, subprocess as sp, platform, json, re
from pathlib import Path
root=Path.cwd()
tmp=Path(os.environ["TMPDIR"])
mode=sys.argv[1]
laser=os.environ["LASER"]
def run(*args, cwd=tmp, **opts):
    print(*args, flush=True)
    return sp.run(args,cwd=cwd,check=True,text=True,stdout=sp.PIPE,**opts).stdout
def pin(name):
    f=Path(os.getenv("KPORT","."))/(name+"-pin")
    return f.read_text().strip() if f.exists() else os.environ[name.upper()+"_PIN"]
def oracle():
    tree=Path(os.environ["RUST_TREE"]).resolve()
    logs=run("cargo","build","--offline","--locked","--release","--message-format=json","-p","exact-game-mount",cwd=tree/"game")
    libs={}
    for line in logs.splitlines():
        msg=json.loads(line)
        for f in msg.get("filenames",[]):
            if f.endswith(".rlib"): libs[msg["target"]["name"]]=f
    flags=[]
    for name,f in libs.items(): flags.extend(["--extern",name+"="+f,"-L","dependency="+str(Path(f).parent)])
    run("rustc","--edition=2021","-O",root/"oracle/forecast.rs",*flags)
    actual=run("./forecast")
    run("rustc","--edition=2021","-O",root/"oracle/endpoints.rs",*flags)
    endpoints=run("./endpoints")
    (tmp/"endpoints.txt").write_text(endpoints)
    assert endpoints==(root/"oracle/endpoints.txt").read_text()
    rows=ledger(root,tmp,tree,run,flags)
    (tmp/"ledger.txt").write_text(rows)
    assert rows==(root/"oracle/ledger.txt").read_text()
    if mode=="bench":
        (tmp/"bench.rs").write_text((root/"oracle/bench.rs").read_text())
        run("rustc","--edition=2021","-O","bench.rs","-L.","-lstatic=mount",*flags)
        print(run("./bench"))
        sys.exit()
    assert actual==(root/"oracle/forecast.txt").read_text()
from vectors import forecast
import build
api=build.api()
(tmp/"api.lsrk").write_text(api)
if mode!="k":
    print(run(laser,"build","api.lsrk","--release","--lean","--emit-abi","abi","--static-lib","libmount.a")[:400])
    oracle()
(tmp/"suite.lsrk").write_text(api+(root/"oracle/endpoints.lsrk").read_text()+"".join(forecast(root))+"".join(ledger_cases(root/"oracle")))
v=json.loads(run(laser,"verify","suite.lsrk","--lean","--json"))
assert v["ok"] and v["lean_certify_ok"]
log=run(laser,"test","suite.lsrk")
print(log[-300:])
count,total=map(int,re.search(r"(\d+)/(\d+) passed",log).groups())
assert count==total and count>0
if mode!="k":
    evidence=dict(host=platform.platform(), rustc=run("rustc","-V").strip(),compiler=pin("compiler"),exact3=pin("exact3"),
      lean=dict(command="laser verify suite.lsrk --lean --json",approved=v["lean_approved_sites"],residual=v["lean_total_sites"]-v["lean_approved_sites"]),
      differential=dict(command="cargo build --offline --locked --release -p exact-game-mount + rustc oracle/forecast.rs + laser test suite.lsrk",tests=count))
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
