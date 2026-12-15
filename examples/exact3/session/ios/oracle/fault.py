import os,subprocess,sys,tempfile
from pathlib import Path
sys.path.insert(0,'oracle')
from source import joined
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as tmp:
    suite=Path(tmp)/"mutant.lsrk"
    wasm=Path(tmp)/"mutant.wasm"
    suite.write_text(joined()+Path("oracle/vectors.txt").read_text()+(Path("oracle/linked.txt").read_text() if Path("oracle/linked.txt").exists() else "")+Path("oracle/private.lsrk").read_text())
    subprocess.run([os.environ["LASER"],"build",suite,"--target=wasm32","--lean","--release","-o",wasm],check=True)
    subprocess.run(["node","oracle/wasm.js",wasm],check=True)
