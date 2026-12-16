"""Isolate one shared module and its committed vectors for kmutate."""
import os
import runpy
import subprocess
import sys
from pathlib import Path
from clients import tests

name=sys.argv[1]
work=Path(os.environ["KMUTATE_ROOT"])/("import_"+name)
work.mkdir(parents=True,exist_ok=True)
vendor=runpy.run_path("shared/vendor.py")
sys.argv=[sys.argv[0]]
import check
body=check.production(check.prepare(work,{},False))
api=work/"api.lsrk"
api.write_text(vendor["module"](body,[name]))
entry=work/"client.lsrk"
entry.write_text(tests(name))
laser=check.laser
if os.environ.get("KS_SWEEP_FAST"):
    os.execv(laser,[laser,"test",str(entry),"--json"])
# The full stage replays only this consumer on the other target.
# The fast stage already checked all three native arms.
wasm=work/"client.wasm"
subprocess.run([laser,"build",entry,"--release","--lean","--target=wasm32","-o",wasm,"--json"],check=True)
subprocess.run(["node","oracle/wasm.mjs",wasm],check=True)
