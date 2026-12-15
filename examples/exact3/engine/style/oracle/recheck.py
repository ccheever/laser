"""Replay the second matching operator on three ambiguous kmutate lines."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

scratch=Path(os.environ["CARGO_TARGET_DIR"]).resolve().parent / "port_style"
scratch.mkdir(exist_ok=True)
os.environ["TMPDIR"]=str(scratch)
parts=Path("order").read_text().split()+["oracle/replay.lsrk","oracle/vectors.lsrk"]
src="\n".join(line for part in parts for line in Path(part).read_text().splitlines()
              if not line.startswith("from "))
for left,right in [
    ("a==0 or b[t[a]]!=91 or t[a+2]!=a+12 or pair.len<2",
     "a==0 or b[t[a]]!=91 and t[a+2]!=a+12 or pair.len<2"),
    ("offset>4294967295 or size>4294967295","offset>4294967295 or size>=4294967295"),
    ("a==0 or a==STYLE_BAD or b[t[a]]!=123","a==0 or a==STYLE_BAD and b[t[a]]!=123"),
]:
    assert src.count(left)==1
    with tempfile.TemporaryDirectory(dir=os.environ.get("TMPDIR")) as tmp:
        path=Path(tmp)/"second.lsrk"
        path.write_text(src.replace(left,right))
        p=subprocess.run([os.environ["LASER"],"test",path,"--target=native64","--json"],
                         env=dict(os.environ, CCC_OVERRIDE_OPTIONS="x-fuse-ld=lld"),
                         cwd=tmp,capture_output=True,text=True)
        result=json.loads(p.stdout)
        print(right,result,flush=True)
        assert p.returncode and result["failed"]>0 and len(result["arms"])==3
