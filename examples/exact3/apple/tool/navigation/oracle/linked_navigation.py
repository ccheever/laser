"""Check unchanged navigation test targets with the lead's selection and hook adapters."""
from pathlib import Path
from hashlib import sha256
import json
import os
import shutil
import subprocess
import sys

root=Path(__file__).resolve().parents[2]
os.chdir(root)
sys.path.insert(0,str(root/"oracle"))
import combined
import compiler_guard
import linked
from adapter import overlay

pin=compiler_guard.identity()
work=overlay.work
reference=Path(os.environ["RUST_TREE"])
build=Path(os.environ.get("AT_TARGETS",work))
report=json.loads((build/"joined-targets.json").read_text())
assert not report["failures"] and all(report[k]==v for k,v in pin.items())
source,paths=combined.graph(report["joined"]["groups"])
assert sha256(source.encode()).hexdigest()==report["joined"]["sha256"]
assert (build/"joined/apple_join.lsrk").read_text()==source
library=work/"joined"
if build.resolve()!=work.resolve():
    library.mkdir(exist_ok=True)
    shutil.copyfile(build/"joined/libat.a",library/"libat.a")
    shutil.copytree(build/"joined/abi",library/"abi",dirs_exist_ok=True)
shutil.copyfile(library/"abi/apple_join.rs",library/"abi/apple_tool.rs")
subprocess.run([sys.executable,"-B","oracle/workspace.py"],check=True)
case="a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result"
tests=["navigation","navigation_phase","tab_observation"]
out=dict(**pin,graph=report["joined"]["sha256"],exact3_pin=os.environ["EXACT3_PIN"],
         library=sha256((library/"libat.a").read_bytes()).hexdigest(),rung3=False)
os.environ["CFFIXED_USER_HOME"]=str(work/"home")
os.environ["SWIFTC_MAXIMUM_DETERMINISM"]="1"


def ratchet(mode):
    log="joined/"+mode+"-ratchet.log"
    result=overlay.test("exact-apple-tool",[case],log)
    if result["exit"]:
        text=(work/log).read_text()
        result["output"]=text[text.rfind("thread '"):][-1800:]
    return result


try:
    out["stock"]=ratchet("stock")
    os.environ["AT_WORK"]=str(library)
    overlay.install(library)
    linked.install_selection(overlay.tool)
    out["linked"]=ratchet("linked")
    out["navigation"]=[]
    for path in (reference/"apple/tool/tests").rglob("*.rs"):
        assert path.read_bytes()==(overlay.tree/path.relative_to(reference)).read_bytes()
    for name in tests:
        result=overlay.test("exact-apple-tool",[],f"joined/{name}.log",target=("--test",name))
        out["navigation"].append(result)
    out["dependent"]=overlay.test("exact-macos",[],"joined/dependent.log")
    compiler_guard.verify(pin)
    (work/"linked-navigation.json").write_text(json.dumps(out,indent=2)+"\n")
    checks=[out["stock"],out["linked"],out["dependent"],*out["navigation"]]
    if any(r["exit"] or not r["suites"] for r in checks):
        raise SystemExit(1)
finally:
    # The next stock harvest must always start from the pinned bodies.
    os.environ["AT_WORK"]=str(work)
    subprocess.run([sys.executable,"-B","oracle/workspace.py"],check=True)
