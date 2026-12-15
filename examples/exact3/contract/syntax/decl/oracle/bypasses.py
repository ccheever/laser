"""Both a wrong answer and a correct Rust fallback must fail."""
from pathlib import Path
import subprocess,os

for entry in Path("entries").read_text().splitlines():
    for key,label,status,reason in [("CS_DECL_SKIP","skip",42,"Mismatch"),("CS_DECL_FALLBACK","fallback",43,"No K call")]:
        result=subprocess.run(["./generate","512"],env={**os.environ,key:entry},capture_output=True,text=True,timeout=30)
        Path(f"{label}-{entry}.log").write_text(result.stderr+result.stdout)
        if result.returncode!=status or not result.stderr.startswith(f"{reason} {entry} "):
            raise SystemExit(f"{label} {entry} failed to demonstrate rejection ({result.returncode}): {result.stderr[:500]}")
        print("Rejected",label,entry)
