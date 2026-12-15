import json, os, sys, shlex, subprocess, platform
from pathlib import Path as P
from integrate import exercise

work=P(os.environ["CARGO_TARGET_DIR"])/"webcss"
stage=dict(commands=[],compiler_pin=os.environ["K_PIN"],rust_pin=os.environ["EXACT3_PIN"],
           host=platform.platform(),rustc=subprocess.check_output(["rustc","--version"],text=True).strip())
def run(*args,**kwargs):
    stage["commands"].append(shlex.join(args))
    subprocess.run(args,check=True,**kwargs)

ok=exercise(work,stage,run,"full" in sys.argv)
P("integration.json").write_text(json.dumps(stage,indent=2)+"\n")
sys.exit(0 if ok else 1)
