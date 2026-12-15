"""Run the route dependent and the library tests with both Rust modules intact."""
import json, os, platform, subprocess
from pathlib import Path as P
from integrate import suite
from workspace import prepare

work=P(os.environ["CARGO_TARGET_DIR"])/"webcss"
work.mkdir(exist_ok=True)
tree=prepare(work)
stage=dict(commands=[],rust_pin=os.environ["EXACT3_PIN"],host=platform.platform(),
           rustc=subprocess.check_output(["rustc","--version"],text=True).strip())
ok=True
for name,package,targets in [
        ("reference-dependent","exact-web-routes-check",[]),
        ("reference-lib","exact-static-web",["--lib"])]:
    ok=suite(work,tree,stage,name,package,targets) and ok
    P("control.json").write_text(json.dumps(stage,indent=2)+"\n")
raise SystemExit(0 if ok else 1)
