import os, shutil, subprocess
from pathlib import Path as P


def prepare(work):
    root = P(os.environ["RUST_TREE"]).resolve()
    tree = work/"reference"
    if not (tree/".css_ready").exists():
        if tree.exists():
            shutil.rmtree(tree)
        shutil.copytree(root, tree, symlinks=True, ignore=shutil.ignore_patterns(".git","target"))
        # Archive exports omit the index. Omitted uses ls-files for its input digest.
        subprocess.run(["git","init","-q"],cwd=tree,check=True)
        subprocess.run(["git","add","-f","apps"],cwd=tree,check=True)
        (tree/".css_ready").write_text(str(root))
    assert (tree/".css_ready").read_text() == str(root)
    for f in ["build.rs","src/lib.rs","src/css_sheet.rs","src/motion.rs","src/nodes.rs"]:
        shutil.copyfile(root/"web"/f, tree/"web"/f)
    # The route history test writes its ledger below the repository's
    # own target even with CARGO_TARGET_DIR placed elsewhere.
    (tree/"target").mkdir(exist_ok=True)
    return tree


if __name__ == "__main__":
    print(prepare(P(os.environ["CARGO_TARGET_DIR"])/"webcss"))
