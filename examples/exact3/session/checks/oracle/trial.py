"""Check only one file's committed observations in the scratch graph."""
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from stage import stage


name,mode=sys.argv[1:]
laser=os.environ["LASER"]
with TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as folder:
    dest=Path(folder)
    source=stage(dest,"replay",{})+Path(name+".lsrk").read_text()
    suite=dest/"trial.lsrk"
    tests=Path("tests.lsrk").read_text()
    suite.write_text(source+"\n"+tests)
    count=tests.count("pub fn test_")
    wasm=dest/"trial.wasm"
    subprocess.run([laser,"build",suite,"--lean","--dev","--target=wasm32","-o",wasm],check=True)
    assert int(subprocess.check_output(["node","oracle/wasm.js",wasm]))==count>0
    if mode=="full":
        data=json.loads(subprocess.check_output([laser,"test",suite,"--json"]))
        assert data["ok"] and data["passed"]==count and not data["entry_errors"]
