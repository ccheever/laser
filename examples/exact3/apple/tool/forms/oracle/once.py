"""Both stages replay the exact same fixed inputs."""
from pathlib import Path
import os
import subprocess
import sys
import native_report

folder=Path.cwd()
env=dict(os.environ)
if env.get("AT_SDKROOT"):env["SDKROOT"]=env["AT_SDKROOT"]
source=Path("providers").read_text()+"\n".join(Path(p).read_text() for p in Path("order").read_text().splitlines())
tests=Path("tests").read_text()
count=tests.count("pub fn test_at_")
assert count>0
Path("probe.lsrk").write_text(source+"\n"+tests.replace("pub fn test_at_", "@export_abi\npub fn test_at_"))
subprocess.run([env["LASER"],"build","probe.lsrk","--release","--lean","--target=wasm32","-o","probe.wasm"],env=env,check=True)
subprocess.run(["node","wasm.js","probe.wasm",str(count)],env=env,check=True)
if "fast" not in sys.argv:
    Path("native.lsrk").write_text(source+"\n"+tests)
    native_report.run(folder,env,"native.lsrk",count)
