"""Check the fixture index and the two extra job loans without crediting replay."""
import csv
import os
from pathlib import Path
import subprocess
import tempfile

root=Path(__file__).resolve().parent
crate=root.parents[1] if (root.parents[1]/"coverage.csv").exists() else root.parents[1]/"laser/examples/exact3/engine/core-layout"
api=crate/"vendor/layout/api"
text=(crate/"BLOCKERS.md").read_text()
rows=[r for r in csv.DictReader((crate/"coverage.csv").open()) if r["kind"]=="test" and r["status"]!="replayed"]
assert len(rows)==32
for row in rows:
    name=row["rust_path"].split("core-layout/")[1]
    line,=[line for line in text.splitlines() if line.startswith(f"| `{name}` | {row['rust_lines']} |")]
    target=line.split("](repro/")[1].split(")")[0]
    assert (root.parent/target).is_file(),target
with tempfile.TemporaryDirectory(dir=Path(os.environ['CARGO_TARGET_DIR']).parent) as tmp:
    source=Path(tmp)/"job_inputs.lsrk"
    source.write_text("\n".join((api/name).read_text() for name in (api.parent/"join.txt").read_text().split())+
                      "\n"+(root/"shape.lsrk").read_text()+"\n"+(root/"measure.lsrk").read_text())
    subprocess.run([os.environ["LASER"],"check",source],check=True,cwd=tmp)
    for name in ["source","envelope"]:
        f=Path(tmp)/(name+".lsrk")
        f.write_text((root/f.name).read_text())
        subprocess.run([os.environ["LASER"],"test",f,"--target=native64","--json"],check=True,cwd=tmp)
print(len(rows),"test file scopes indexed")
