"""Read-only observation at the existing submit boundary in a disposable build."""
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

work = Path(os.environ["TMPDIR"])
os.environ["CARGO_TARGET_DIR"]=str(work/"stock_target")
tree = work / "stock"
src = Path(os.environ["RUST_TREE"]) / "gpu"
dest = work / "frames"
for path in [dest,tree]:
    if path.exists():
        shutil.rmtree(path)
dest.mkdir()
shutil.copytree(src, tree, ignore=shutil.ignore_patterns("target",".git"))
mod = tree / "metal/src"
with (mod / "indirect.rs").open("a") as f:
    f.write(Path("oracle/frames.rs").read_text())
lib = mod / "lib.rs"
start = "    fn submit(&mut self, id: SubmissionId, frame: &Frame) {"
assert lib.read_text().count(start) == 1
lib.write_text(lib.read_text().replace(start, start+"\n        indirect::observe(frame);"))
from descriptors import observer
with (mod / "resources.rs").open("a") as f:
    f.write(observer(tree))
cmd = ["cargo","test","--offline","--locked","--manifest-path",str(tree/"Cargo.toml"),
       "-p","exact-gpu-metal","--test","indexed_indirect","--test","spike"]
p = subprocess.run(cmd, stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
(work/"frames.log").write_text(p.stdout)
if p.returncode:
    sys.exit(p.stdout[-2500:])
cases = re.findall(r"^test (\w+) \.\.\. ok$",p.stdout,re.M)
assert cases and sorted(cases)==sorted(f.name for f in dest.iterdir()),cases
rows = []
for name in sorted(cases):
    lines = (dest/name).read_text().splitlines()
    assert lines
    rows.extend(name+"\t"+line+"\n" for line in lines)
saved = Path("oracle/frames.tsv")
if "record" in sys.argv:
    saved.write_text("".join(rows))
assert saved.read_text()=="".join(rows)
print(len(cases),"Rust cases,",len(rows),"observations",flush=True)
p = subprocess.run(cmd[:-4]+["--lib","gm_observe_descriptors"], stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
(work/"sdk.log").write_text(p.stdout)
if p.returncode or "gm_observe_descriptors ... ok" not in p.stdout:
    sys.exit(p.stdout[-3000:])
observed=(work/"sdk.txt").read_text()
saved=Path("oracle/sdk.txt")
if "record" in sys.argv:
    saved.write_text(observed)
assert observed==saved.read_text()
