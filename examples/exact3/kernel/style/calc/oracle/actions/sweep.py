"""Run only the combined-operation fixture on the kmutate copy."""
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys

root=Path(__file__).resolve().parents[3]
here=Path(__file__).resolve().parent
calc=runpy.run_path(str(here.parent/"run.py"))
work=Path(os.environ["KMUTATE_ROOT"])
src=work/"actions.lsrk"
src.write_text(calc["code"]()+(here/"replay.lsrk").read_text()+(here.parent/"linked/replay.lsrk").read_text())
laser=os.environ["LASER"]
if sys.argv[1:]==["--fast"]:
    wasm=work/"actions.wasm"
    subprocess.run([laser,"build",src,"--target=wasm32","-o",wasm,"--json"],
                   check=True,stdout=subprocess.DEVNULL)
    subprocess.run(["node",root/"oracle/wasm.mjs",wasm],check=True)
else:
    import test_report
    r=subprocess.run([laser,"test",src,"--json"],stdout=subprocess.PIPE)
    data=json.loads(r.stdout)
    test_report.complete(data,[src],r.returncode!=0)
    assert data["arms"]==["native-o3","native-asan-ubsan","pilot"]
    sys.exit(r.returncode)
