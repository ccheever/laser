"""Rebuild one kmutate copy and run every retained call through Wasm."""
import gzip, os, tempfile
from pathlib import Path
import check

with tempfile.TemporaryDirectory(dir=check.target) as name:
    check.work=Path(name)
    src=check.work/"fault.lsrk"
    src.write_text(check.source())
    wasm=check.work/"geo.wasm"
    wire=check.work/"vectors.bin"
    wire.write_bytes(gzip.decompress(Path("oracle/full/vectors.bin.gz").read_bytes()))
    check.run(check.laser,"build",src,"--target=wasm32","--release","--lean","-o",wasm)
    print(check.run("node","oracle/full/wasm.mjs",wasm,wire))
