import json
import os
import shutil
from pathlib import Path

def generated(work,tree,run):
    shutil.copyfile("oracle/generated.rs",tree/"apple/tool/examples/device_generated.rs")
    shutil.copyfile("oracle/adapter/value.rs",tree/"apple/tool/examples/value.inc")
    env=dict(os.environ,DEVICE_ABI=str(work/"abi/devices.rs"))
    run(["cargo","rustc","--offline","--locked","-p","exact-apple-tool","--example","device_generated","--","-Copt-level=3","-Lnative="+str(work)],tree,env)
    result=json.loads(run([str(Path(env["CARGO_TARGET_DIR"])/"debug/examples/device_generated")],tree,env))
    assert result["per_entry"]>=1_000_000 and min(result["pin_tags"])>0
    print(result,flush=True)
    return result
