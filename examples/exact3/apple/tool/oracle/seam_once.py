"""Fast fixed-input Wasm replay followed by all three native arms if needed."""
import os
from pathlib import Path
import subprocess
import sys
import native_report

folder=Path.cwd()
entry=sys.argv[1]
count=int(sys.argv[2])
env=dict(os.environ)
if env.get("AT_SDKROOT"):env["SDKROOT"]=env["AT_SDKROOT"]
if "fast" in sys.argv:
    subprocess.run([env["LASER"],"build",entry,"--release","--lean","--target=wasm32","-o","probe.wasm"],check=True,env=env)
    subprocess.run(["node","wasm.js","probe.wasm",str(count)],check=True,env=env)
else:
    native_report.run(folder,env,entry,count)
