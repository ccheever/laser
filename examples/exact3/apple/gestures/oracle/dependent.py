"""Exercise the native image consumer without waiting for the engine graph."""
import os,sys,shutil,subprocess,json
from pathlib import Path
from native import common as shared_target,rust,d,cargo
from integrate import isolated

def run_cases(run):
    args=isolated()
    base=d/"isolated"
    scene=shared_target/"scene-target"
    env=dict(os.environ,GESTURE_BINDINGS=str(d/"gestures.rs"),RUSTFLAGS="--cfg exact_native")
    build=cargo()
    build[1]="build"
    build[build.index("--target-dir")+1]=str(scene)
    build=build[:build.index("--no-fail-fast")]+["--message-format=json","-p","exact-scene","-p","exact-scene-images"]
    lines=run(*build,env=env,cwd=rust)
    files=[Path(p) for row in lines.splitlines() for p in json.loads(row).get("filenames",[]) if p.endswith((".rlib",".dylib",".so"))]
    lib={p.name.split('-')[0]:p for p in files}
    flags=["--cfg","exact_native","--extern","serde_json="+str(lib["libserde_json"])]+["-Ldependency="+str(p) for p in sorted(set(p.parent for p in files))]
    session=["--extern","exact_scene="+str(scene/"debug/libexact_scene.rlib")]
    images=["--extern","exact_scene="+str(scene/"debug/libexact_scene_images.rlib")]
    snap=rust/"apple/src/snapshot.rs"
    shutil.copyfile(snap,base/"snapshot.rs")
    src=(base/"main.rs").read_text()
    header=src[:src.index('pub mod gestures;')+len("pub mod gestures;")]
    header+='\nuse core::slice;use exact_scene::{Header,Revision,Array};mod snapshot;pub use snapshot::*;\n'
    (base/"lib.rs").write_text(header)
    common=args[:4]+[base/"lib.rs"]+args[5:]+flags+session
    tests=(rust/"apple/src/snapshot_tests.rs").read_text()
    subset=tests[tests.index('#[cfg(feature = "gestures")]\n#[test]\nfn gesture_reorder_sync'):]
    (base/"cases.rs").write_text(header+"\n"+subset)
    test_args=[base/"cases.rs" if a==base/"lib.rs" else a for a in common]
    run(*test_args,"--test","-o",base/"native",env=env)
    unit=run(base/"native")
    assert "5 passed; 0 failed" in unit,unit
    run(*common,"--crate-type=rlib","--crate-name=exact_apple_session","--out-dir",base,env=env)
    dep=["--extern","exact_apple_session="+str(base/"libexact_apple_session.rlib"),"-Ldependency="+str(d/"motion/abi"),"-Ldependency="+str(base)]
    # Use the consumer's own export generation. Only the snapshot API is linked.
    out=base/"generated"
    out.mkdir(exist_ok=True)
    run("rustc","--edition=2021",rust/"apple/images/build.rs","-o",base/"exports")
    run(base/"exports",cwd=tree_images(),env=dict(os.environ,OUT_DIR=str(out)))
    (base/"images.rs").write_text('use exact_apple_session::{ExactReorderRow,ExactReorderRowEmit}; use exact_scene::{Array,Header,Revision};use std::{ffi::c_void,ptr,slice};pub mod snapshot{include!("generated/snapshot.rs");}')
    run("rustc","--edition=2021",base/"images.rs","--crate-type=rlib","--crate-name=exact_apple_images","--out-dir",base,*dep,*flags,*images)
    run("rustc","--edition=2021","--test",rust/"apple/images/tests/gesture_reorder_abi.rs",*dep,*flags,*images,"--extern","exact_apple_images="+str(base/"libexact_apple_images.rlib"),"-o",base/"consumer")
    result=run(base/"consumer")
    assert "1 passed; 0 failed" in result,result
    return unit,result

def tree_images():
    # The export generator resolves its input relative to the crate.
    return rust/"apple/images"

if __name__=="__main__":
    def run(*args,**kw):
        print(args[0],flush=True)
        return subprocess.check_output(args,text=True,**kw)
    print(run_cases(run))
