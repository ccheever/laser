"""Install landed providers in the lead's order and exercise the full host package."""
import json
import subprocess
import os
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path.cwd()/"oracle"))
import bridge
import check as c
import combined
import integration
import navigation
import seams

work=c.WORK
release=c.modules()
lean=c.build()
tree=c.workspace()
pkg=tree/"android/hybrid"
# Same field declarations and navigation adapter as oracle/integration.py.
path=pkg/"src/fields.rs"
s=path.read_text()
consts=re.findall(r"^const AH_(\w+): u32=(\d+)$",(c.ROOT/"lead/traits.lsrk").read_text(),re.M)
assert len(consts)==s.count("pub const ")-s.count("pub const fn ")
constants="".join(f"pub const {key}: u32 = {val};\n" for key,val in consts)
path.write_text(constants+(c.ROOT/"oracle/adapter/fields.rs").read_text()+integration.declarations(s))
navigation.install(c.ROOT,pkg)
entries=bridge.install(c.ROOT,pkg,combined.groups(),work)
# These provider probes exercise the same mixed queue used by the JNI drains.
with (pkg/"src/gestures.rs").open("a") as out:
    for item in ("output","haptic","commit","binding"):
        out.write("\n"+(c.ROOT/"motion/oracle"/(item+"_test.rs")).read_text())
    out.write("\n"+(c.ROOT/"jni/oracle/enqueue.rs").read_text())
calls=(c.ROOT/"jni/oracle/calls.rs").read_text()
with (pkg/"src/jni.rs").open("a") as out:
    out.write("\n#[cfg(test)] mod joined_delivery {\n"+calls[:calls.index("#[test]")])
    plan=(pkg/"tests/deadlines.rs").read_text()
    out.write(plan[plan.index("const STATIC_APP"):plan.index("const PARTIAL_FAIL")])
    for case in ("ah_vm_gesture_delivery","ah_vm_registration"):
        start=calls.index("#[test]\nfn "+case+"(")
        out.write(calls[start:].split("\n#[test]",1)[0]+"\n")
    lookup=(c.ROOT/"jni/oracle/lookup.rs").read_text()
    host=(c.ROOT/"jni/oracle/host.rs").read_text()
    out.write(lookup[:lookup.index("fn reply(")])
    out.write(host[:host.index('extern "C" fn stamp(')])
    out.write(host[host.index("fn reset("):host.index("#[test]")])
    out.write((c.ROOT/"jni/oracle/layout.rs").read_text())
    out.write("}\n")
with (pkg/"src/window.rs").open("a") as out:
    out.write("\n"+(c.ROOT/"jni/oracle/hook-test.rs").read_text().replace("/*kind*/","kind,"))
subprocess.run([sys.executable,c.ROOT/"shared/oracle/app_provider.py",work/"app-provider",tree],check=True)
controls=seams.instrument(work,entries,release)
(pkg/"examples/harvest.rs").unlink()
original=Path(os.environ["RUST_TREE"])/"android/hybrid"
for p in (original/"tests").rglob("*.rs"):
    assert p.read_bytes()==(pkg/p.relative_to(original)).read_bytes(),p.name
env=dict(os.environ,RUSTFLAGS=c.FLAGS,AH_ADAPTER=str(work),AH_ABI=str(work/"abi"),RUST_TEST_THREADS="1")
cmd=["cargo","test","--offline","--locked","-p","exact-android",*c.FEATURES,"--no-fail-fast"]
counts=integration.suite(tree,cmd,env,work/"package.log")
refused=seams.exercise(work,pkg,cmd,env,controls,integration,c)
result=dict(app_provider=json.loads((work/"app-provider/provider.json").read_text()),bypass_refused=refused,groups=combined.groups(),inputs=len(release),lean=lean,tests=counts,commands=c.LOG+[" ".join(cmd)])
(work/"joined.json").write_text(json.dumps(result,indent=2)+"\n")
