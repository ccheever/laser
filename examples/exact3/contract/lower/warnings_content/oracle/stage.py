"""Use a private Cargo workspace with the original tests and dependency paths."""
from pathlib import Path
import os, shutil

def stage(tree,work):
    dest=work/"overlay"
    if not (dest/"Cargo.lock").exists():
        shutil.copytree(tree,dest,symlinks=True,ignore=shutil.ignore_patterns(".git","target"),dirs_exist_ok=True)
    shutil.copyfile(tree/"Cargo.lock",dest/"Cargo.lock")
    lower=Path("contract/lower")
    shutil.copytree(tree/lower,dest/lower,dirs_exist_ok=True)
    return dest

if __name__=="__main__":
    stage(Path(os.environ["RUST_TREE"]),Path(os.environ["CARGO_TARGET_DIR"])/"lower_content")

def test_overlay(tree,work,harvest):
    from install import install
    dest=stage(tree,work)
    install(dest/"contract/lower",work,harvest)
    os.environ.update(CARGO_PROFILE_TEST_DEBUG="0",WC_LIB=str(work),WC_HARVEST=str(work/"live.tsv"))
    return dest
