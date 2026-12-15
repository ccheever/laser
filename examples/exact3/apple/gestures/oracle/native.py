"""Build unchanged suites in scratch with the native gesture feature."""
import os, shutil, subprocess, sys
from pathlib import Path
d=Path(os.environ["TMPDIR"])
rust=Path(os.environ.get("RUST_TREE") or Path(os.environ["LANE_ROOT"])/"rust")
tree=d/"integrated"
target=d/"native-target"

def prepare():
    if not tree.exists():
        shutil.copytree(rust,tree,ignore=shutil.ignore_patterns('.git','target'),symlinks=True)

def cargo():
    return ['cargo','test','--offline','--locked','--target-dir',str(target),
            '--config','profile.dev.package."*".opt-level=0',
            '--config','profile.dev.package.exact-num.opt-level=0',
            '--config','profile.dev.debug=0','--no-fail-fast',
            '-p','exact-apple-session','-p','exact-apple-images','--features','gestures']

if __name__=="__main__":
    prepare()
    cmd=cargo()
    print(cmd,flush=True)
    sys.exit(subprocess.call(cmd,cwd=tree,env=dict(os.environ,RUSTFLAGS="--cfg exact_native",RUSTDOCFLAGS="--cfg exact_native")))
