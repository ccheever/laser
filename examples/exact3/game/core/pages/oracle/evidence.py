import json
import os
from pathlib import Path
import platform
import re
import sys
import hashlib

group = Path(sys.argv[1])
def pin(name, default):
    path = Path(os.environ.get("KPORT", ".")) / (name+"-pin")
    return path.read_text().strip() if path.exists() else os.environ.get(name.upper()+"_PIN", default)

def lean(target):
    x = json.loads(Path(target+'.json').read_text())
    assert x["ok"] and x["lean_certify_ok"] and x["verification_mode"]=="lean4"
    approved = x["lean_approved_sites"]
    return dict(approved=approved, residual=x["lean_total_sites"]-approved)

a,b = re.search(r'3-arm parity test [^:]+: (\d+)/(\d+) passed',Path("tests.log").read_text()).groups()
assert int(a)==int(b)>0
receipt = dict(host=platform.platform(), compiler=pin("compiler","dc92ac9bdf9c69cb80b57c2959c232341494323a"),
               exact3=pin("exact3","fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"),
               binary=hashlib.sha256(Path(os.environ["LASER"]).read_bytes()).hexdigest(),
               source=hashlib.sha256(Path("pages.lsrk").read_bytes()).hexdigest(),
               rung1=dict(commands=["laser verify pages.lsrk --lean --target=TARGET --json",
                                    "laser build pages.lsrk --release --lean --target=TARGET"],
                          native64=lean("native64"), wasm32=lean("wasm32")),
               rung2=dict(commands=["cargo build --offline --locked -p exact-game-core",
                                    "./record", "laser test tests.lsrk", "python3 oracle/mutate.py"],
                          tests=int(a), declarations=Path("registration.txt").read_text().splitlines(),
                          mutations=Path("mutations.log").read_text().splitlines(), index_steps=672))
(group/"evidence.json").write_text(json.dumps(receipt,indent=2)+"\n")
