"""Qualify this group with the same schemas and processor provider as the lead."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess

def build():
    out = Path(os.environ["S"])/"joined"
    out.mkdir(exist_ok=True)
    order = Path("join.txt").read_text().split()
    assert len(order)==len(set(order)) and set(order)=={p.name for p in Path(".").glob("*.lsrk")}
    for p in ("../shared.lsrk","../shared/saved_cache.lsrk","../processor/processor.lsrk",
              "../shared/processor_record.lsrk","../shared/processor_sample.lsrk","../shared/compile_turn.lsrk"):
        shutil.copy(p,out)
    # The fleet joins processor in the same root. Import it only when
    # building the group independently.
    imports, bodies = {'from "processor.lsrk"':{"gv_processor_spread"}}, []
    for name in order:
        text = Path(name).read_text()
        for line in re.findall(r'^from .*$',text,re.M):
            module,names = line.split(" import ")
            imports.setdefault(module,set()).update(names.split(", "))
        bodies.append(re.sub(r'^from .*$',"",text,flags=re.M))
    src = out/"readings.lsrk"
    lines = [m+" import "+", ".join(sorted(names)) for m,names in imports.items()]
    src.write_text("\n".join([*lines,*bodies]))
    result = dict(order=order)
    for target,opts in (("native64",["--emit-abi","abi","--static-lib","libreadings.a"]),("wasm32",["-o","readings.wasm"])):
        args = ["build",src.name,"--target="+target,"--release","--lean",*opts]
        log = subprocess.check_output([os.environ["LASER"],*args],text=True,cwd=out)
        print(log.splitlines()[0],flush=True)
        yes,total = map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
        result[target] = dict(approved=yes,total=total,residual=total-yes,
                              command="$LASER "+" ".join(args),bytes=(out/opts[-1]).stat().st_size)
    return result

if __name__=="__main__":
    print(json.dumps(build()))
