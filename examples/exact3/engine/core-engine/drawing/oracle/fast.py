"""Portable replay of one owner's captured vectors, without Cargo."""
import os
from pathlib import Path
import subprocess
import tempfile
import owners

with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as output:
    name=os.environ["CE_DRAW_MODULE"]
    if name.startswith("retained/") or name=="actions":
        source=owners.stage(Path(output),Path(name).name,True)
        wasm=source.with_suffix(".wasm")
        subprocess.run([os.environ["LASER"],"build",source,"--target=wasm32","-o",wasm],check=True)
        subprocess.run(["node","oracle/wasm.js",wasm],check=True,timeout=10)
    else:
        subprocess.run(["python3","-B","oracle/mutant.py"],check=True)
