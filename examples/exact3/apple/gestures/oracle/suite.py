import os,sys,fcntl,subprocess
from pathlib import Path
from native import d,tree,prepare,cargo,rust
from integrate import adapter

def update(path,code):
    if not path.exists() or path.read_text()!=code:
        path.write_text(code)

def setup():
    # All pins share one incremental Cargo workspace. Keep the lock until
    # this check exits so no second run replaces sources during a build.
    global suite_lock
    suite_lock=(tree.parent/"suite.lock").open("a")
    fcntl.flock(suite_lock,fcntl.LOCK_EX)
    prepare()
    abi=d/"motion/abi"
    source=d/"motion/facade/motion/src"
    for file in source.rglob("*.rs"):
        dest=tree/"motion/src"/file.relative_to(source)
        code=file.read_text()
        update(dest,code)
    update(tree/"motion/build.rs",'fn main() { println!("cargo:rustc-link-search=dependency='+str(abi)+'"); }\n')
    for package,lib,path in [("apple","gestures",d)]:
        assert not (rust/package/"build.rs").exists()
        update(tree/package/"build.rs",'fn main() { println!("cargo:rustc-link-search=native='+str(path)+'"); println!("cargo:rustc-link-lib=static='+lib+'"); println!("cargo:rerun-if-changed='+str(path/("lib"+lib+".a"))+'"); }\n')
    update(tree/"apple/src/gestures.rs",adapter())
    return dict(os.environ,RUSTFLAGS="--cfg exact_native",RUSTDOCFLAGS="--cfg exact_native",MOTION_RLIB=str(abi/"liblaser_motion.rlib"),RUSTC_WRAPPER=str(Path("oracle/wrapper.py").resolve()),GESTURE_BINDINGS=str(d/"gestures.rs"))

if __name__=='__main__':
    env=setup()
    print(cargo(),flush=True)
    sys.exit(subprocess.call(cargo(),cwd=tree,env=env))
