"""Build only the K operations, fixtures and tests of one changed file."""
import json
import os
from pathlib import Path
import struct
import subprocess
import sys

def run(folder, name, fast):
    folder=folder.resolve()
    root=folder.parent
    work=Path(os.environ["TMPDIR"])
    work.mkdir(parents=True,exist_ok=True)
    if name=="sets":
        (work/"nodes.lsrk").write_bytes((root/"shared/nodes.lsrk").read_bytes())
    raw=b"".join(struct.pack("<I",int(v)) for v in (folder/"oracle"/(name+".txt")).read_text().split())
    const='const AH_SET_VECTORS: Slice[u8]=b"'+''.join(f'\\x{v:02x}' for v in raw)+'"\n'
    body=(folder/(name+".lsrk")).read_text()
    test=(folder/"oracle"/(name+"_test.lsrk")).read_text()
    if name=="input":
        body=(root/"vendor/scene/bytes.lsrk").read_text()+"\n"+(folder/"vendor/scene/read.lsrk").read_text()+"\n"+body
        parts=(folder/"oracle/replay.lsrk").read_text().splitlines(True)
        case="".join(parts[15:30]+parts[65:169]+parts[261:282])
        case="".join(t for t in case.splitlines(True)
                     if not t.startswith(("\tif tag==30:", "\tif tag==31:", "\tif tag<=2:")))
        trace=bytearray()
        for row in (folder/"oracle/vectors.txt").read_text().splitlines():
            tag,a,b=row.split()
            if int(tag) not in (3,32,33,*range(11,21)): continue
            x,y=[bytes.fromhex(t) if t not in ("!","-") else b"" for t in [a,b]]
            trace.extend(struct.pack("<3I",int(tag),len(x),len(y))+x+y)
        const+='const AH_TRACES: Slice[u8]=b"'+''.join(f'\\x{v:02x}' for v in trace)+'"\n'
        test+=case+(root/"oracle/group.lsrk").read_text().replace("GROUP","session").replace("test_ah_session_trace","test_ah_input_trace")
    (work/"focused.lsrk").write_text(body+"\n"+const+test)
    laser=os.environ["LASER"]
    if fast:
        subprocess.run([laser,"build","focused.lsrk","--target=wasm32","--release","--lean",
                        "-o","cases.wasm"],cwd=work,check=True)
        subprocess.run(["node",root/"oracle/group.js",name,"all"],cwd=work,check=True)
    else:
        info=json.loads(subprocess.check_output([laser,"test","focused.lsrk","--json"],cwd=work))
        assert info["ok"] and info["passed"]>0 and len(info["entries"])==1
        assert info["entries"][0]["status"]=="complete"
        return info["passed"]

if __name__=="__main__":
    run(Path("session"),sys.argv[1],sys.argv[2]=="fast")
