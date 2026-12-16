"""Check each dependency call against the published layout job join."""
import csv
import os
from pathlib import Path
import re
import subprocess
import tempfile

root = Path(__file__).resolve().parent
crate = root.parent if (root.parent/"vendor").is_dir() else root.parent/"laser/examples/exact3/engine/core-layout"
vendor = crate/"vendor"
rust = Path(os.environ["RUST_TREE"])
with (crate/"coverage.csv").open() as f:
    ledger=list(csv.DictReader(f))
    assert all(None not in row and all(v is not None for v in row.values()) for row in ledger)
    inventory={str(p.relative_to(rust)):len(p.read_bytes().splitlines())
               for d in ("src","tests") for p in (rust/"engine/core-layout"/d).rglob("*.rs")}
    assert len(ledger)==len(inventory)==50 and sum(inventory.values())==27053
    assert {r["rust_path"]:int(r["rust_lines"]) for r in ledger}==inventory
    for row in ledger:
        assert all((crate/name).is_file() for name in row["k_paths"].split())
    partial = {Path(row["rust_path"]).stem for row in ledger if row["status"]=="partial" and row["kind"]=="src"}
paths = sorted(root.glob("*.lsrk"))
assert partial == {p.stem for p in paths}
table = (crate/"BLOCKERS.md").read_text().splitlines()
api=vendor/"layout/api"
layout="\n".join((api/name).read_text() for name in (vendor/"layout/join.txt").read_text().split())
positive=[]
for path in paths:
    source=path.read_text()
    symbol=re.search(r"return (\w+)\(",source)[1]
    action=re.sub(r"^(la_layout_job|core_layout_driver)_","",symbol)
    if symbol=="la_live_job_close":
        action="retire"
    row=next(line for line in table if "(repro/"+path.name+")" in line)
    site=int(re.search(r"src/.*?.rs:(\d+)",source)[1])
    assert f"L{site} " in row
    entry=rust/"engine/core-layout/src"/(path.stem+".rs")
    assert action+"(" in entry.read_text().splitlines()[site-1]
    target,line=re.search(r"See (.+?\.rs):(\d+)",row).groups()
    owner=rust/("engine" if target.startswith("core/") else "layout")/target
    assert "fn "+action in owner.read_text().splitlines()[int(line)-1]
    if path.stem=="terminal":
        continue
    assert "fn "+symbol+"(" in layout
    positive.append(source)

scratch=Path(os.environ["CARGO_TARGET_DIR"]).parent
with tempfile.TemporaryDirectory(dir=scratch) as d:
    def check(name, code):
        probe=Path(d)/name
        probe.write_text(code)
        p=subprocess.run([os.environ["LASER"],"check",probe],text=True,
                         stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        output=p.stdout.replace(str(probe),name).rstrip()
        print(output)
        return p.returncode,output

    status,_=check("jobs.lsrk",layout+"\n"+"\n".join(positive))
    assert status==0
    print(len(positive),"typed job calls check with the published layout join")
    for path in (vendor/"engine/core").rglob("*.lsrk"):
        assert not re.search(r'^((pub )?fn )core_\w*flush_sync\(',path.read_text(),re.M),path
    status,out=check("terminal.lsrk",(vendor/"engine/core/types.lsrk").read_text()+"\n"+(root/"terminal.lsrk").read_text())
    assert status and "[LSR0102]" in out and "1 diags" in out
    assert "unknown K function `core_layout_driver_flush_sync`" in out
