"""An indexed snapshot for tests that ask Git for main and HEAD."""
from pathlib import Path
import os, shutil, subprocess

def indexed(tree, dest):
    if not (dest/".git").is_dir():
        shutil.copytree(tree,dest,symlinks=True,dirs_exist_ok=True,
                        ignore=lambda path, names: [".git","target"] if Path(path)==tree else [])
        def git(*args):
            subprocess.run(["git",*args], cwd=dest, check=True, stdout=subprocess.DEVNULL)
        git("init","-q","-b","main")
        git("add","-f",".")
        git("-c","user.name=Fixture","-c","user.email=fixture@example.org","-c","commit.gpgsign=false","commit","-qm","Pinned workspace")
    return dest

def restore(tree,dest):
    # Only overwrite disposable overlay files from this harness.
    for name in ["loop/build.rs","loop/src/checks.rs","loop/src/checks/declared.rs",
                 "loop/src/checks/exemptions.rs","loop/src/checks/file_cache.rs",
                 "loop/src/checks/format.rs","loop/src/checks/substitutes.rs"]:
        shutil.copyfile(tree/name,dest/name)
    (dest/"loop/src/checks/k.rs").unlink(missing_ok=True)
    for p in (tree/"loop/src/checks").rglob("*.rs"):
        assert p.read_bytes()==(dest/p.relative_to(tree)).read_bytes()
