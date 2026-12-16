"""Smoke test every landed group in manifest order, without editing siblings."""
import json, os, subprocess, sys
from pathlib import Path

root=Path.cwd()
sys.path.insert(0,str(root.parent/"oracle"))
os.chdir(root.parent)
import combined, inventory

groups=[r["group"] for r in combined.manifest() if list(combined.sources(r["group"]))]
assert "access" in groups
report=dict(compiler=subprocess.check_output([os.environ["LASER"],"--version"],text=True).strip(),
            inventory=inventory.audit(),native=combined.build(groups),wasm=combined.wasm_build())
print(report["wasm"])
(combined.WORK/"whole-join.json").write_text(json.dumps(report,indent=2)+"\n")
