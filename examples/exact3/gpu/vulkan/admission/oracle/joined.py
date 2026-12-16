"""Exercise the same vectors through the lead's aggregate, including its providers."""
import ctypes as c
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

target = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "vulkan_join"
tree=Path("..")
if sys.argv[1:]==["owner-paths"]:
    # The pinned aggregate names the worker units without their owner/
    # directory. Correct only that manifest path in the scratch copy.
    tree=Path(os.environ["S"])/"owner-paths"
    if tree.exists(): shutil.rmtree(tree)
    shutil.copytree("..",tree)
    order=tree/"access/owner/order.txt"
    if not order.exists():
        declared=(tree/"access/join.txt").read_text().splitlines()
        assert all("owner/"+p.name in declared for p in order.parent.glob("*.lsrk"))
        order.write_text("")
    # windows/oracle/run.py stages shared/surface.lsrk under this alias.
    assert "imports['surface_entry.lsrk']=Path('../shared/surface.lsrk').read_bytes()" in (tree/"windows/oracle/run.py").read_text()
    script=tree/"oracle/combined.py"
    source=script.read_text()
    old='yield folder/(unit+".lsrk")'
    assert source.count(old)==1
    source=source.replace("module, names = match.groups()", 'module, names = match.groups()\n            if module=="surface_entry.lsrk": module="surface.lsrk"')
    script.write_text(source.replace(old,'yield folder/"owner"/(unit+".lsrk")'))
elif sys.argv[1:]:
    raise SystemExit("expected joined or joined owner-paths")
subprocess.run([sys.executable, "oracle/combined.py", "joined"], cwd=tree, check=True)
path=target/"vulkan.lsrk"
source=path.read_text()
for unit in Path("owner.txt").read_text().splitlines():
    assert "// admission/"+unit+"\n" in source,unit
lib=Path(os.environ["S"])/"libjoined.so"
archive=target/"libadmission_join.a"
wasm=target/"admission_join.wasm"
for args in (["--static-lib",archive],["--target=wasm32","-o",wasm]):
    subprocess.run([os.environ["LASER"],"build",path,"--release","--lean",*args],check=True)
if sys.platform=="darwin":
    link=["-dynamiclib","-Wl,-all_load",archive]
else:
    link=["-shared","-Wl,--whole-archive",archive,"-Wl,--no-whole-archive"]
subprocess.run(["cc","-ffp-contract=off",*link,"-lm","-o",lib],check=True)

class Loan(c.Structure):
    _fields_ = [("ptr", c.POINTER(c.c_uint64)), ("len", c.c_uint32)]

library = c.CDLL(str(lib))
rows = Path("oracle/expanded").read_text().splitlines()
for line, row in enumerate(rows, 1):
    name, before, after, code = json.loads(row)
    fn = getattr(library, "laser_" + name)
    fn.argtypes = [Loan, c.POINTER(c.c_uint32)]
    fn.restype = c.c_uint32
    words = (c.c_uint64 * len(before))(*before)
    result = c.c_uint32()
    status = fn(Loan(words, len(before)), c.byref(result))
    assert status == 0 and result.value == code and list(words) == after, (line, name)
print("joined native", len(rows), flush=True)
subprocess.run(["node", "oracle/joined.cjs", wasm, "oracle/expanded"], check=True)
