"""Only the changed files are swept. A fast replay never invokes Cargo."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from render import replay,journal,live
from providers import stage


def focus(name,all_cases):
    host=Path("oracle/hosts.lsrk").read_text()
    a=host.index("@export_abi\npub fn test_ses_host_releases")
    b=host.index("@export_abi\npub fn test_ses_host_wait")
    if name=="releases.lsrk":
        return host[a:b]
    if name=="hosts.lsrk":
        return host[:a]+host[b:]
    if name=="replay.lsrk":
        return all_cases.split(host)[0]
    if name=="journal.lsrk":
        return journal()+"\n"+live()
    return Path("oracle",name).read_text()


def sweep(name):
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
        d=Path(tmp)
        stage(d)
        shutil.copy("../types.lsrk",d)
        shutil.copy("oracle/wasm.js",d)
        names=[]
        for f in Path("sources.order").read_text().split():
            if not f.startswith("vendor/"):
                shutil.copy(f,d)
                names.append(Path(f).name)
        cases=replay()
        (d/"vectors.lsrk").write_text("\n"+cases)
        selected=focus(name,cases)
        assert "pub fn test_ses_" in selected
        (d/"focused.lsrk").write_text("\n"+selected)
        minimal={
            "releases.lsrk":'from "types.lsrk" import SesCapability, SesReleaseKey\nconst SES_HOST_NONE: u32=4294967295\n',
            "replay.lsrk":'from "types.lsrk" import SesRequest, SesCompletion\n',
            "names.lsrk":"",
        }
        files=names
        if name in minimal:
            (d/"header.lsrk").write_text(minimal[name])
            files=["header.lsrk",name]
        fast=('cat '+" ".join(files)+' focused.lsrk > fast.lsrk && '
              '"$LASER" build fast.lsrk --release --target=wasm32 -o fast.wasm && '
              'node wasm.js fast.wasm')
        command=('cat '+" ".join(names)+' vectors.lsrk > cases.lsrk && '
                 '"$LASER" test cases.lsrk --pilot-fuel 200000000 --json')
        limit=int(os.getenv("SWEEP_LIMIT","40"))
        assert 0<limit<=40
        path=Path("oracle",name+".tsv")
        result=subprocess.run(["kmutate",str(d/name),"--root",tmp,"--fast",fast,
                               "--run",command,"--jobs","2","--max",str(limit),
                               "--out",str(path.resolve())])
        if result.returncode==0:
            from mutations import save
            save(name)
        return result.returncode


if __name__=="__main__":
    if len(sys.argv)<2:
        sys.exit("name each changed .lsrk file to sweep")
    for source in sys.argv[1:]:
        status=sweep(source)
        if status:
            sys.exit(status)
