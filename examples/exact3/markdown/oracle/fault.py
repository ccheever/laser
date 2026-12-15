"""Run inside kmutate's copy. All source and expected bytes come from cwd."""
import gzip
import os
import re
import subprocess
import tempfile
from pathlib import Path
from source import joined
from corpus import count_vectors

def guards():
    out="\n".join(Path(p).read_text() for p in (
        "reader_test.lsrk","video_test.lsrk","oracle/negative.lsrk","oracle/vendor_test.lsrk","oracle/guards.lsrk"))
    names=re.findall(r"^pub fn (test_md_\w+)\(\) -> bool:",out,re.M)
    if len(names)<15:
        raise ValueError("missing refusal checks")
    out+="\n@export_abi\npub fn md_guards() -> u32:\n\tfacets no_gc, fuel\n"
    for i,name in enumerate(names,1):
        out+=f"\tif not {name}(): return {i}\n"
    return out+"\treturn 0\n"

with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
    root=Path(tmp)
    src=root/"fault.lsrk"
    wasm=root/"fault.wasm"
    src.write_text(joined()+"\n"+guards())
    subprocess.run([os.environ["LASER"],"build",src,"--target=wasm32","--release","--lean",
                    "--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576","-o",wasm],check=True,timeout=120)
    data=gzip.decompress(Path("oracle/vectors.bin.gz").read_bytes())
    vectors=root/"expected.bin"
    vectors.write_bytes(data)
    subprocess.run(["node","oracle/wasm.js",wasm,vectors,"1048576",str(count_vectors(data)),"guards"],
                   check=True,timeout=20)
