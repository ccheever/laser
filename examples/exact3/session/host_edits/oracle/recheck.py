"""Replay the surviving mutations with the added edge vectors."""
from pathlib import Path
import json
import os
import shutil
import subprocess
import sys
from messages import messages
from vectors import vectors

sys.path.append("../oracle")
from replay_result import complete


def recheck(file):
    dest=Path(os.environ["CARGO_TARGET_DIR"])/("recheck_"+file)
    dest.mkdir(exist_ok=True)
    laser=os.environ["LASER"]
    for name in ("text","number","fields","digest"):
        shutil.copyfile("vendor/base/"+name+".lsrk",dest/(name+".lsrk"))
    (dest/"editing.lsrk").write_text('from "text.lsrk" import base_validate, base_whitespace, base_scalar\n'+Path("../editing/lines.lsrk").read_text())
    private=Path("oracle/private.lsrk").read_text()
    a=private.index("pub fn test_ses_host_splice_edges")
    if file=="messages":
        tests=messages()+private[:a]
    else:
        tests=private[a:]+"".join("pub fn "+c for c in vectors().split("pub fn ") if c.startswith("test_ses_host_image_"))
    source=Path(file+".lsrk").read_text()
    log=[]
    path=dest/"case.lsrk"
    def one(src,mut):
        path.write_text(src+"\n"+tests)
        p=subprocess.run([laser,"test",path,"--json"],capture_output=True,text=True)
        r=complete(json.loads(p.stdout),path)
        assert not r["fuel_exhausted"] and p.returncode==int(bool(mut)) and r["ok"]!=bool(mut),(mut,r.get("failures"))
        log.append(dict(source=mut,passed=r["passed"],failed=r["failed"]))
        print(file,log[-1],flush=True)
    one(source,None)
    if file=="messages":
        one(source.replace("pos>as_i64(dst.len)","pos>=as_i64(dst.len)",1),"line 6 > to >=")
    else:
        one(source.replace("start>text.len or length","start>text.len and length"),"line 81 or to and")
        one(source.replace("if bytes<0: return -1","if false: return -1"),"line 87 bytes<0 to false")
    Path("oracle",file+"_recheck.json").write_text(json.dumps(dict(compiler=os.environ["K_PIN"],runs=log),indent=2)+"\n")


if __name__=="__main__":
    recheck(sys.argv[1])
