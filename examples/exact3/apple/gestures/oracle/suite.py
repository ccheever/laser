import os,sys,shutil,subprocess
from pathlib import Path
from native import d,tree,prepare,cargo,rust
from integrate import adapter

def setup():
    prepare()
    abi=d/"motion/abi"
    source=d/"motion/facade/motion/src"
    for file in source.rglob("*.rs"):
        dest=tree/"motion/src"/file.relative_to(source)
        code=file.read_text()
        dest.write_text(code)
    (tree/"motion/build.rs").write_text('fn main() { println!("cargo:rustc-link-search=dependency='+str(abi)+'"); }\n')
    for package,lib,path in [("apple","gestures",d)]:
        assert not (rust/package/"build.rs").exists()
        (tree/package/"build.rs").write_text('fn main() { println!("cargo:rustc-link-search=native='+str(path)+'"); println!("cargo:rustc-link-lib=static='+lib+'"); println!("cargo:rerun-if-changed='+str(path/("lib"+lib+".a"))+'"); }\n')
    (tree/"apple/src/gestures.rs").write_text(adapter())
    return dict(os.environ,RUSTFLAGS="--cfg exact_native",RUSTDOCFLAGS="--cfg exact_native",MOTION_RLIB=str(abi/"liblaser_motion.rlib"),RUSTC_WRAPPER=str(Path("oracle/wrapper.py").resolve()),GESTURE_BINDINGS=str(d/"gestures.rs"))

if __name__=='__main__':
    env=setup()
    print(cargo(),flush=True)
    sys.exit(subprocess.call(cargo(),cwd=tree,env=env))
