"""Exercise the same vectors through the lead's aggregate, including its providers."""
import ctypes as c
import json
import os
from pathlib import Path
import subprocess
import shutil
import sys

target = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "vulkan_join"
tree=Path("..")
if sys.argv[1:]==["manifests"]:
    # PLAN.md excludes standalone owner shells. The lead's inventory
    # currently requires every top-level .lsrk in join.txt. Stage just
    # those manifests in scratch, leaving the shared checkout intact.
    tree=Path(os.environ["S"])/"manifests"
    if tree.exists(): shutil.rmtree(tree)
    shutil.copytree("..",tree)
    expected={"workers":{"compiler.lsrk","compiler_owner.lsrk","handoff.lsrk","warm_queue.lsrk"},
              "admission":set(Path("owner.txt").read_text().splitlines())}
    for join in tree.glob("*/join.txt"):
        for path in join.parent.glob("*.lsrk"):
            if path.name in join.read_text().splitlines(): continue
            assert path.name in expected.get(join.parent.name,set()),path
            print("separate owner",path.relative_to(tree),flush=True)
            path.unlink()
subprocess.run([sys.executable, "oracle/combined.py", "joined"], cwd=tree, check=True)
# The lead's enumerated imports currently omit the admission owner.
# Verify the unmodified aggregate above, then link the owner to its source
# in scratch, combining imports by defining module without duplicating types.
import re
source=(target/"vulkan.lsrk").read_text()
units=Path("owner.txt").read_text().splitlines()
for unit in units:
    if "// admission/"+unit+"\n" not in source:
        source+="\n"+Path(unit).read_text()
imports={}
for module,names in re.findall(r'^from "([^"]+)" import (.+)$',source,re.M):
    if module!="shared.lsrk": module="interfaces.lsrk"
    imports.setdefault(module,set()).update(x.strip() for x in names.split(","))
body=re.sub(r'^from "[^"]+" import .+$',"",source,flags=re.M)
header="".join(f'from "{m}" import {", ".join(sorted(names))}\n' for m,names in imports.items())
path=target/"admission_join.lsrk"
path.write_text(header+body)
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
