import json, os, subprocess as sp, sys
from pathlib import Path
sys.path.insert(0,str(Path.cwd()))
from assemble import join
work=Path(os.environ["TMPDIR"])
laser=os.environ["LASER"]
def build():
    file=work/"derive.lsrk"
    file.write_text(join(work))
    result=json.loads(sp.check_output([laser,"build",file,"--lean","--release","--emit-abi",work/"abi","--static-lib",work/"libgdr.a","--json"]))
    assert result["ok"] and result["verification_mode"]=="lean4",result
    return result
