from pathlib import Path
import os
import sys
import tempfile
sys.path.insert(0,str(Path.cwd().parent/"oracle"))
import plan_tests
env=os.environ.copy()
if env.get("AT_SDKROOT"):
    env["SDKROOT"]=env["AT_SDKROOT"]
with tempfile.TemporaryDirectory(dir=env["AT_WORK"]) as tmp:
    plan_tests.replay(Path(tmp),env,False)
