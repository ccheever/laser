"""Replay a kmutate copy against the committed answers without Rust."""
import gzip
import json
from test_report import complete, TIMEOUT
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
from isolated import isolate, assemble, suite


def run(name):
    if name=="clock_rows":
        from contracts import clock_contracts
        clock_contracts()
    entry=suite((name,None))
    oracle=Path("oracle")
    if entry=="velocity":
        data=b"".join(struct.pack("<9Q",*(int(x,16) for x in row.split()))
                      for row in (oracle/"velocity.txt").read_text().splitlines())
    elif (oracle/(entry+".bin.gz")).is_file():
        data=gzip.decompress((oracle/(entry+".bin.gz")).read_bytes())
    else:
        data=bytes.fromhex((oracle/(entry+".txt")).read_text())
    case='const MOTION_'+entry.upper()+'_VECTORS: Slice[u8]=b"'
    case+="".join("\\x%02x"%x for x in data)+'"\n'+(oracle/(entry+".lsrk")).read_text()
    from schemas import storage_tests
    parts,n=isolate(case+storage_tests(entry))
    with tempfile.TemporaryDirectory() as tmp:
        src=Path(tmp)/"quick.lsrk"
        text=assemble(parts)
        if name=="wasm_runtime":
            text+=Path("wasm_runtime.lsrk").read_text()
        src.write_text(text)
        laser=os.environ["LASER"]
        if name=="wasm_runtime":
            wasm=Path(tmp)/"quick.wasm"
            subprocess.run([laser,"build",src,"--release","--lean","--target=wasm32","-o",wasm,"--json"],check=True)
            subprocess.run(["node",oracle/"wasm.mjs",wasm],check=True)
        else:
            p=subprocess.run([laser,"test",src,*TIMEOUT,"--json"],stdout=subprocess.PIPE,text=True)
            print(p.stdout)
            result=complete(json.loads(p.stdout),src)
            if (p.returncode or not result["ok"] or result["passed"]!=n or
                    result["arms"]!=["native-o3","native-asan-ubsan","pilot"]):
                sys.exit(1)


if __name__=="__main__":
    run(Path(sys.argv[1]).stem)
