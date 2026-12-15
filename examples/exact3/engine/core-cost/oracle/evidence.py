import json, os, platform, subprocess
from pathlib import Path
w=Path(os.environ["CC_WORK"])
data=dict(rust_pin=os.environ["EXACT3_PIN"],compiler=os.environ["K_PIN"],host=platform.platform(),
          rustc=subprocess.check_output(["rustc","--version"],text=True).strip(),
          rung1=dict(command="laser build library.lsrk --release --lean [--target=wasm32]",builds=2,lean=(w/"build").read_text().splitlines()[:6]),
          rung2=dict(command="rustc oracle/grid.rs && grid; laser test replay.lsrk",grid=len((w/"grid.tsv").read_text().splitlines()),mutations=1,tests=(w/"test").read_text().splitlines()[-2:]),
          rung3=dict(dependents=0))
Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
