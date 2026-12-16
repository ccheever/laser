"""Run only the lifetime checks with observed Rust flags, no package build."""
from pathlib import Path
import os
import subprocess
import struct
import tempfile

here=Path(__file__).resolve().parent
test=(here/"replay.lsrk").read_text().split("// Window resource tests\n")[1]
src=(here.parent/"lifetime.lsrk").read_text()
calls=[]
for line in (here/"vectors.txt").read_text().splitlines():
    tag,x,y=line.split()
    if tag!="11": continue
    url,inset,kept,saved=struct.unpack("<4Q",bytes.fromhex(x))
    flags,=struct.unpack("<I",bytes.fromhex(y))
    calls.append(f"""    bars[0]={inset}
    if ah_window_borrow(edit inputs:a.as_mut_slice(),bars:bars.as_slice(),native:true,url:{url},kept:{kept},saved:{saved})!={flags&1}: return false
    if a[0]!={url} or a[1]!={(flags>>1)&1} or a[2]!={kept} or a[3]!={saved}: return false""")
assert calls
probe="""@export_abi
pub fn test_ah_window_trace() -> bool:
    facets fuel
    var a: FixedArray[u64,5]=fixed_new()
    var bars: FixedArray[u32,4]=fixed_new()
"""+"\n".join(calls)+"\n    return true\n"
with tempfile.TemporaryDirectory(dir=Path.cwd()) as path:
    Path(path,"cases.lsrk").write_text(src+"\n"+test+"\n"+probe.replace("    ","\t"))
    subprocess.run([os.environ["LASER"],"build","cases.lsrk","--release","--lean","--target=wasm32",
                    "-o","cases.wasm"],cwd=path,check=True)
    subprocess.run(["node",here.parents[1]/"oracle/group.js","window","all"],cwd=path,check=True)
