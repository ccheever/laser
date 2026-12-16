"""Exercise the lead's assembler without writing to another group's directory."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

os.chdir("..")
sys.path.insert(0,"oracle")
from combined import assemble

groups=[g for g in "checks archive sources waits carriers transport jobs editing host_edits hosting".split()
        if Path(g,"sources.order").exists() or list(Path(g).glob("*.lsrk"))]
report=dict(groups=groups, compiler_pin=os.environ["K_PIN"])
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as td:
    root=Path(td)
    assemble(groups,root,report)
    for target in ("native64","wasm32"):
        cmd=[os.environ["LASER"],"verify","session.lsrk","--lean","--target="+target,"--json"]
        p=subprocess.run(cmd,cwd=root,text=True,capture_output=True)
        if p.returncode:
            print((p.stdout+p.stderr)[-1600:])
            sys.exit(1)
        v=json.loads(p.stdout)
        assert v["ok"] and v["lean_certify_ok"]
        n=v["lean_approved_sites"]
        report[target]=dict(approved=n,residual=v["lean_total_sites"]-n)
        print(target,report[target],flush=True)
report.pop("modules")
Path("hosting/joined.json").write_text(json.dumps(report,indent=2)+"\n")
