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

def loan_types(tree,dest,enable):
    # Never change the reference checkout. Start from the exact source
    # even when the previous invocation installed the adapter here.
    rel=Path('contract/types/src/lib.rs')
    original=(tree/rel).read_bytes()
    if enable:
        original+=(Path(__file__).resolve().parent/'adapter/checked_bridge.inc').read_bytes()
    if (dest/rel).read_bytes()!=original:
        (dest/rel).write_bytes(original)

def test_overlay(tree,work,harvest):
    from install import install
    dest=stage(tree,work)
    loan_types(tree,dest,not harvest)
    install(dest/"contract/lower",work,harvest)
    os.environ.update(CARGO_PROFILE_TEST_DEBUG="0",WC_LIB=str(work),WC_HARVEST=str(work/"live.tsv"))
    return dest
