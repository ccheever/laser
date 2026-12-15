"""Overlay just the bodies under test in a private build workspace."""
import os, shutil
from pathlib import Path

root = Path(os.environ['RUST_TREE']).resolve()
tree = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'transaction-workspace'
if not (tree/'Cargo.toml').exists():
    shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'),dirs_exist_ok=True)
