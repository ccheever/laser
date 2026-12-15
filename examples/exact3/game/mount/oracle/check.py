from harvest import ledger
import build, native, workspace, evidence, seeds, suite
import os, sys, subprocess as sp, json
from pathlib import Path
root=Path.cwd()
tmp=Path(os.environ["TMPDIR"])
mode=sys.argv[1]
laser=os.environ["LASER"]
def run(*args, cwd=tmp, **opts):
    print(*args, flush=True)
    return sp.run(args,cwd=cwd,check=True,text=True,stdout=sp.PIPE,**opts).stdout
def oracle():
    tree=Path(os.environ["RUST_TREE"]).resolve()
    logs=run("cargo","build","--offline","--locked","--release","--message-format=json","-p","exact-game-mount",cwd=workspace.stock(tmp))
    flags=native.artifact_flags(logs)
    run("rustc","--edition=2021","-O",root/"oracle/forecast.rs",*flags)
    actual=run("./forecast")
    (tmp/"forecast.txt").write_text(actual)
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

def main():
    assert mode in ("k","bench","all","oracle")
    print("scratch",tmp,flush=True)
    if mode=="k":
        print(suite.check(tmp))
        return
    tools=evidence.versions()
    (tmp/"tools.json").write_text(json.dumps(tools))
    (tmp/"api.lsrk").write_text(build.api())
    print(run(laser,"build","api.lsrk","--release","--lean","--emit-abi","abi","--static-lib","libmount.a")[:400])
    oracle()
    if mode=="oracle": return
    (tmp/"suite.json").write_text(json.dumps(suite.check(tmp)))
    outcomes=seeds.mutations(tmp)
    assert outcomes and not any(outcomes.values()),outcomes
    native.check(tmp)
    evidence.record(tmp,tmp,tmp,tmp,tmp,tools)

if __name__=="__main__": main()
