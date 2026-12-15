"""Exercise the mutable row ABI with the same cache trace as the full check."""
import os
import sys
from pathlib import Path
import subprocess
import tempfile
from witness import subset

if sys.argv[1:] == ["contracts"]:
    roots = ["canvas_path_snapshot", "canvas_image_key"]
    entry, harness = "storage_contracts", "contracts"
else:
    roots = ["canvas_cached_color"]
    entry, harness = "cache_cases", "cache"

with tempfile.TemporaryDirectory() as name:
    root = Path(name)
    subprocess.run(["python3","oracle/join.py","canvas",".",name,"library"],check=True)
    source = root / "canvas.lsrk"
    source.write_text(subset(source.read_text(), [], roots))
    subprocess.run([os.environ["LASER"],"build",source,"--target=native64","--emit-abi",root,
                    "--static-lib",root/"libpalette.a"],check=True)
    test=root/"test.rs"
    test.write_text('include!("canvas.rs");\n'+Path("oracle", harness + ".rs").read_text()+'\nfn main(){ '+entry+'(); }')
    subprocess.run(["rustc","--edition","2021",test,"-L",root,"-l","static=palette","-o",root/"test"],check=True)
    subprocess.run([root/"test"],check=True,timeout=10)
