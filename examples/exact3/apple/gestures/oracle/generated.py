"""Exercise the exported registration boundary and the list byte split."""
from pathlib import Path
from native import common,d,rust
import os,json,subprocess,sys

def compare_bytes(run,count=1000000):
    base=d/"generated"
    base.mkdir(exist_ok=True)
    target=common/"bench-target"
    abi=d/"motion/abi"
    env=dict(os.environ,CARGO_PROFILE_RELEASE_LTO="false",GESTURE_BINDINGS=str(d/"gestures.rs"))
    lib=(rust/"apple/src/lib.rs").read_text()
    header=lib[lib.index("/// Flat C-ABI projection of one"):lib.index("pub mod gestures;")+len("pub mod gestures;")]
    driver="use core::ffi::c_void;\n"+header+"\n"+Path("oracle/generated.rs").read_text()
    output=run("cargo","build","--release","--locked","--offline","--target-dir",target,"-p","exact-motion","--message-format=json",cwd=rust,env=env)
    paths=sorted({str(Path(p).parent) for row in output.splitlines() for p in json.loads(row).get("filenames",[]) if p.endswith(".rlib")})
    flags=["rustc","-O","--edition=2021","-Cpanic=abort","-Ccodegen-units=1"]
    (base/"main.rs").write_text(driver)
    floats="\n"+Path("oracle/floats.rs").read_text()
    (base/"gestures.rs").write_text((rust/"apple/src/gestures.rs").read_text()+floats)
    run(*flags,"--cfg",'feature="gestures"',base/"main.rs","--extern","exact_motion="+str(target/"release/libexact_motion.rlib"),*["-Ldependency="+p for p in paths],"-o",base/"stock",env=env)
    with (base/"answers").open('wb') as f:
        subprocess.run([base/"stock",str(count)],stdout=f,check=True)
    from integrate import adapter
    (base/"gestures.rs").write_text(adapter()+"\n"+Path("oracle/adapt_probe.rs").read_text()+floats)
    run(*flags,"--crate-type=rlib","--crate-name=exact_motion",d/"motion/facade/motion/src/lib.rs","--extern","laser_motion="+str(abi/"liblaser_motion.rlib"),"--out-dir",base,env=env)
    run(*flags,"--cfg",'feature="gestures"',"--cfg","adapted",base/"main.rs","--extern","exact_motion="+str(base/"libexact_motion.rlib"),"-Ldependency="+str(abi),"-Lnative="+str(d),"-lstatic=gestures","-o",base/"actual",env=env)
    reference=run(base/"stock","floats")
    observed=run(base/"actual","floats")
    assert reference==observed, next((x for x in zip(reference.splitlines(),observed.splitlines()) if x[0]!=x[1]),"different lengths")
    rows=len(reference.splitlines())
    assert rows==319,rows
    return dict(json.loads(run(base/"actual",str(count),base/"answers")),float_rows=rows)
if __name__=='__main__':
    print(compare_bytes(lambda *args,**kw:subprocess.check_output(args,text=True,**kw),int(sys.argv[1])))
