"""Rebuild one kmutate copy and run both retained corpora through Wasm."""
import gzip, shutil, subprocess
from pathlib import Path
import check

def replay(*args):
    # A Node worker can stall during shutdown under concurrent builds.
    # Retry the identical binary and inputs, never a comparison failure.
    cmd=["node", *args]
    try:
        subprocess.run(cmd, check=True, timeout=30)
    except subprocess.TimeoutExpired:
        print("Retrying stalled Node worker", flush=True)
        subprocess.run(cmd, check=True, timeout=60)

try:
    src=check.work/"fault.lsrk"
    src.write_text(check.source()+"\n"+Path("oracle/boundary.lsrk").read_text())
    wasm=check.work/"geo.wasm"
    wire=check.work/"vectors.bin"
    wire.write_bytes(gzip.decompress(Path("oracle/full/vectors.bin.gz").read_bytes()))
    check.run(check.laser,"build",src,"--target=wasm32","--release","--lean","-o",wasm)
    replay("oracle/full/wasm.mjs",wasm,wire)
    replay("oracle/wasm.js",wasm)
finally:
    shutil.rmtree(check.work)
