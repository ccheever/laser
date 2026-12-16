from pathlib import Path
import os
import sys
import tempfile
sys.path.insert(0,str(Path.cwd().parent/"oracle"))
import fresh_tests
env=os.environ.copy()
if env.get("AT_SDKROOT"):
    env["SDKROOT"]=env["AT_SDKROOT"]
with tempfile.TemporaryDirectory(dir=env["AT_WORK"]) as tmp:
    fresh_tests.replay(Path(tmp),env,False)
