"""Use the exact files Cargo emitted for this invocation."""
import json
from pathlib import Path
artifacts={}
def build(run,target,manifest):
    output=run("cargo","build","--target-dir",target,"--manifest-path",manifest,
               "--offline","--locked","--lib","--release","--message-format=json")
    for line in output.splitlines():
        item=json.loads(line)
        if item['reason']=='compiler-artifact':
            for name in item['filenames']:
                if name.endswith('.rlib'):
                    artifacts[item['target']['name']]=Path(name)

def device():
    return artifacts['exact_gpu_device']
