import os,shutil,sys
from pathlib import Path
root=Path(os.environ["RUST_TREE"]).resolve() if os.environ.get("RUST_TREE") else None
work=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"lower_groups"
overlay=work/"tree"
def stage():
    if root is None: raise ValueError("Set RUST_TREE before staging the Rust oracle")
    for sub in ["","contract"]:
        target=overlay/sub
        target.mkdir(parents=True,exist_ok=True)
        for p in (root/sub).iterdir():
            if p.name in ("target",".git","contract" if not sub else "lower"): continue
            q=target/p.name
            if p.name=="Cargo.lock":
                if q.is_symlink():q.unlink()
                shutil.copyfile(p,q)
                continue
            if not q.is_symlink() and not q.exists(): q.symlink_to(p)
    dst=overlay/"contract/lower"
    if dst.exists(): shutil.rmtree(dst)
    shutil.copytree(root/"contract/lower",dst,symlinks=True)
    return dst/"src"
if __name__=="__main__":stage()
