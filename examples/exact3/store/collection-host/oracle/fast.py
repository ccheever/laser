"""Fixed vectors only, one compiler invocation per fault."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from audit import audit
from publication import source_code, packed_queue
from prices import price_test
from portable import packet_test

unit=sys.argv[1]
with tempfile.TemporaryDirectory() as work:
    src=Path(work)/"vectors.lsrk"
    if unit=="queue":
        src.write_text(audit(packed_queue()))
        wasm=src.with_suffix(".wasm")
        subprocess.run([os.environ["LASER"],"build",src,"--target=wasm32","--lean","--release","-o",wasm],check=True)
        subprocess.run(["node","oracle/packed.mjs",wasm],check=True)
    else:
        if unit=="source":
            tests=packet_test(Path("oracle/packets.jsonl").read_text())
            tests="".join("pub fn "+t for t in tests.split("pub fn ")[1:] if not t.startswith(("test_ch_pages","test_ch_descriptor")))
            code=source_code()+tests
        elif unit=="price":
            code=price_test(Path("oracle/price.txt").read_text().splitlines())
        else:
            raise ValueError(unit)
        src.write_text(audit(code))
        subprocess.run([os.environ["LASER"],"test",src],check=True)
