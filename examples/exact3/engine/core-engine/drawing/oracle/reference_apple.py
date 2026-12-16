"""Reproduce the alternate Canvas product cfg with stock engine sources."""
from adapter.install import canvas_cfg
import integrated
import json
import os
from pathlib import Path
import shutil

def control():
    work=Path(os.environ["TMPDIR"])
    rust=Path(os.environ["RUST_TREE"])
    tree=work/"reference-apple"
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target",".lake"))
    canvas_cfg(rust,tree)
    args=["--target-dir",str(work/"reference-apple-build"),"--config",'profile.dev.package."*".opt-level=0',
          "-p","exact-apple-session","--features","canvas-draw","--lib"]
    result=integrated.suite(tree,work,"reference_apple",args)
    result.update(exact3=os.environ["EXACT3_PIN"],rustflags=os.environ["RUSTFLAGS"])
    Path("oracle/reference_apple.json").write_text(json.dumps(result,indent=2)+"\n")
    return result


if __name__=="__main__":
    raise SystemExit(control()["exit"])
