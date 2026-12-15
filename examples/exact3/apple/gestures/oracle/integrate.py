import os,re,subprocess,shutil
from pathlib import Path
from native import rust,d,tree

def adapter():
    s=(rust/"apple/src/gestures.rs").read_text()
    head=s[:s.index("/// Session-owned")]
    aliases=re.findall(r'^pub type [^;]+;',s,re.M)
    assert len(aliases)==5
    impl="\n".join((Path("oracle/adapter")/f).read_text() for f in ["session.rs","abi.rs","visitor.rs"])
    # Keep the type projection in its own module beside the bindings.
    shutil.copyfile("oracle/adapter/storage.rs",d/"gestures.rs.storage")
    impl+='\ninclude!(concat!(env!("GESTURE_BINDINGS"), ".storage"));\n'
    assert sorted(re.findall(r'fn (exact_gesture_\w+)',impl))==sorted(re.findall(r'fn (exact_gesture_\w+)',s))
    return head+"\n".join(aliases)+"\n"+impl+"\n"+s[s.index('#[cfg(test)]'):]

def isolated():
    base=d/"isolated"
    base.mkdir(exist_ok=True)
    (base/"gestures.rs").write_text(adapter())
    lib=(rust/"apple/src/lib.rs").read_text()
    header=lib[lib.index("/// Flat C-ABI projection of one"):lib.index("pub mod gestures;")+len("pub mod gestures;")]
    tests=(rust/"apple/src/snapshot_tests.rs").read_text()
    visitor=tests[tests.index('#[cfg(feature = "gestures")]\n#[test]\nfn gesture_reorder_sync'):tests.index('#[cfg(all(exact_native, feature = "gestures"))]')]
    main=base/"main.rs"
    main.write_text("use core::{ffi::c_void,ptr};\n"+header+"\n"+visitor+"\n"+Path("oracle/vectors.rs").read_text())
    abi=d/"motion/abi"
    return ["rustc","--edition=2021","--cfg",'feature="gestures"',main,"--extern",f"exact_motion={abi}/libexact_motion.rlib","-Ldependency="+str(abi),"-Lnative="+str(d),"-lstatic=gestures"]

if __name__=="__main__":
    args=isolated()
    subprocess.run(args+["--test","-o",d/"cases"],check=True,env=dict(os.environ,GESTURE_BINDINGS=str(d/"gestures.rs")))
    subprocess.run([d/"cases","--nocapture"],check=True)
