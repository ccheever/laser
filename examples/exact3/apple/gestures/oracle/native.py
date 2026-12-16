"""Build unchanged suites in scratch with the native gesture feature."""
import os, shutil, subprocess, sys
from pathlib import Path
d=Path(os.environ["TMPDIR"])
rust=Path(os.environ.get("RUST_TREE") or Path(os.environ.get("LANE_ROOT","."))/"rust")
common=Path(os.environ["CARGO_TARGET_DIR"])/"apple-gestures"
tree=common/"integrated"
target=common/"native-target"

def prepare():
    if not tree.exists():
        shutil.copytree(rust,tree,ignore=shutil.ignore_patterns('.git','target'),symlinks=True)

def cargo(destination=None):
    return ['cargo','test','--offline','--locked','--target-dir',str(destination or target),
            '--config','profile.dev.package."*".opt-level=0',
            '--config','profile.dev.package.exact-num.opt-level=0',
            '--config','profile.dev.debug=0','--no-fail-fast',
            '-p','exact-apple-session','-p','exact-apple-images','--features','gestures']

