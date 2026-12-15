"""Preserve the workspace manifests, lockfile, fixtures and test files verbatim."""
import os
from pathlib import Path
import shutil
import sys

here = Path(__file__).resolve().parent
tree = Path(os.environ["RUST_TREE"]).resolve()
target = Path(sys.argv[1]).resolve()
target.mkdir(parents=True, exist_ok=True)
for path in tree.iterdir():
    if path.name in (".git", "target", "loop"):
        continue
    dest = target / path.name
    if not dest.is_symlink():
        dest.symlink_to(path)
dest = target / "loop"
if dest.exists():
    shutil.rmtree(dest)
shutil.copytree(tree / "loop", dest, symlinks=True)
if len(sys.argv)>2 and sys.argv[2] == "bench":
    sys.exit(0)
source = dest / "src/hourly/schedule.rs"
body = source.read_text()
shutil.copyfile(here / "adapter/pack.rs", source.with_name("pack.rs"))
if len(sys.argv)>2 and sys.argv[2] == "adapter":
    sys.exit(0)
assert body.count("fn next_counted(") == 1
body = body.replace("fn next_counted(", "fn stock_next_counted(")
body = body.replace("fn publisher_dependencies<", "fn stock_publisher_dependencies<")
source.write_text(body + '\n' + (here / "capture.rs").read_text()
                  + '\n' + (here / "frozen.rs").read_text())
