"""Additional host-side boundary probe after ./check.sh build."""
import os
from pathlib import Path
import shutil

target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
os.environ["TMPDIR"] = str(target / "frame-probe")
os.chdir(Path(__file__).resolve().parents[1])
import run_tree as tree

lib = target / "layout-tree"
tree.out.mkdir(parents=True, exist_ok=True)
assert tree.implementation() == (lib / "owner.lsrk").read_text()
for src, name in [(tree.rust / "layout/api/src/style/children.rs", "stock.rs"),
                  (Path("oracle/adapter/children.rs"), "projected.rs"),
                  (Path("oracle/frames.rs"), "frames.rs"), (lib / "owner.rs", "tree_k.rs")]:
    shutil.copyfile(src, tree.out / name)
tree.run("rustc", *tree.flags(), "frames.rs", f"-Lnative={lib}", "-lstatic=tree", "-o", "frames")
print(tree.run("./frames").strip())
