"""Run a changed selector against the exact linked consumer with no unrelated checkout copies."""
from pathlib import Path
import os
import runpy
import shutil
import subprocess
import sys

def prepare(key,work):
    work.mkdir(parents=True,exist_ok=False)
    linked=Path("shared/linked")/(key+".lsrk")
    sys.path.insert(0,"oracle")
    vendor=runpy.run_path("shared/vendor.py")
    sys.argv=sys.argv[:1]
    import check
    body=check.production(check.prepare(work.parent,{},False))
    api=vendor["module"](body,[key]).encode()
    client=runpy.run_path("shared/oracle/clients.py")["tests"](key)
    src=linked.read_bytes()
    assert api.count(src)==1,key
    before,after=api.split(src)
    (work/"before").write_bytes(before)
    (work/"after").write_bytes(after)
    (work/linked).parent.mkdir(parents=True)
    shutil.copyfile(linked,work/linked)
    (work/"client.lsrk").write_text(client)
    shutil.copyfile("oracle/wasm.mjs",work/"wasm.mjs")
    shutil.copyfile(__file__,work/"isolated.py")
    assert api==assemble(work,key)

def assemble(work,key):
    return ((work/"before").read_bytes()+(work/"shared/linked"/(key+".lsrk")).read_bytes()
            +(work/"after").read_bytes())

def run(key,fast):
    work=Path(os.environ["KMUTATE_ROOT"])
    (work/"api.lsrk").write_bytes(assemble(work,key))
    laser=os.environ["LASER"]
    entry=work/"client.lsrk"
    if fast:
        os.execv(laser,[laser,"test",str(entry),"--json"])
    out=work/"client.wasm"
    subprocess.run([laser,"build",entry,"--release","--lean","--target=wasm32","-o",out,"--json"],check=True)
    os.execvp("node",["node",str(work/"wasm.mjs"),str(out)])

if __name__=="__main__":
    if sys.argv[1]=="prepare":
        prepare(sys.argv[2],Path(sys.argv[3]))
    else:
        assert sys.argv[1] in ("fast","wasm")
        run(sys.argv[2],sys.argv[1]=="fast")
