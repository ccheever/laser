"""Fail closed on a silent adapter bypass, even for a valid false answer."""
from pathlib import Path
import os,re,shutil,subprocess
from native import d,rust
from integrate import adapter

def audit(run):
    root=d/'entries'
    root.mkdir(exist_ok=True)
    # Use Cargo's own artifact paths recorded by the stock probe.
    lib=(rust/'apple/src/lib.rs').read_text()
    header=lib[lib.index("/// Flat C-ABI projection of one"):lib.index("pub mod gestures;")+len("pub mod gestures;")]
    (root/"main.rs").write_text("use core::ffi::c_void;\n"+header+"\n"+Path("oracle/entries.rs").read_text())
    cmd=["rustc","--edition=2021","--cfg",'feature="gestures"',root/"main.rs"]
    shutil.copyfile(rust/'apple/src/gestures.rs',root/'gestures.rs')
    seeds="\n"+Path("oracle/entry_drops.rs").read_text()
    with (root/"gestures.rs").open('a') as f: f.write(seeds)
    quick=Path(os.environ["CARGO_TARGET_DIR"])/"gesture-quick"
    import json
    artifacts=run("cargo","build","--message-format=json","--offline","--locked","--target-dir",quick,"--config",'profile.dev.package."*".opt-level=0',"--config","profile.dev.package.exact-num.opt-level=0","-p","exact-motion",cwd=rust)
    deps=sorted({str(Path(p).parent) for l in artifacts.splitlines() for p in json.loads(l).get("filenames",[]) if p.endswith(".rlib")})
    run(*cmd,"--extern",f"exact_motion={quick}/debug/libexact_motion.rlib",*["-Ldependency="+p for p in deps],"-o",root/"stock")
    expected=run(root/"stock")
    impl=adapter()+seeds
    names=[]
    def bypass(m):
        name=m[1]
        names.append(name)
        return m[0]+'\nif std::env::var("GESTURE_SKIP").as_deref()==Ok("'+name+'") {return Default::default();}\n'
    impl=re.sub(r'pub (?:unsafe )?extern "C" fn exact_gesture_(\w+)\([^{}]*?\)\s*(?:->[^{}]+)?\{',bypass,impl)
    assert names and len(names)==impl.count('fn exact_gesture_')
    (root/'gestures.rs').write_text(impl)
    bindings=(d/"gestures.rs").read_text()
    # Scalar exports and owner methods use different status decoders.
    # Observe completion only after the generated decoder accepted it.
    increment=' crate::CALLS.fetch_add(1,std::sync::atomic::Ordering::Relaxed);'
    mark="LaserError::from_status(st)?;"
    assert mark in bindings
    bindings=bindings.replace(mark,mark+increment)
    bindings,n=re.subn(r'^        status\((?:\(pair >> 32\) as u32|unsafe \{ method[0-9]+\(.*\) \})\)\?;',lambda m:m[0]+increment,bindings,flags=re.M)
    assert n==bindings.count("pub fn r#") and n>0,n
    # A genuine call whose result is discarded also has a completion.
    # Perturb only its result, after success. The second switch simulates
    # a forwarding layer that discards that result and recomputes in Rust.
    for case,func,change,formula in [
        ("F2","scroll_arbitration","out_ret ^ 4","u32::from(simultaneous) | (u32::from(failure)<<1) | (u32::from(block)<<2)"),
        ("F3","commit","!out_ret","wire!=17 || bytes<=1024")]:
        start=bindings.index("pub fn apple_gesture_"+func+"(")
        pos=bindings.index("    Ok(out_ret)",start)
        assert pos<bindings.index("\n}",start)
        bindings=bindings[:pos]+f'''    if std::env::var("GESTURE_CHANGE").as_deref()==Ok("{case}") {{out_ret={change};}}
    if std::env::var("GESTURE_RUST").as_deref()==Ok("{case}") {{out_ret={formula};}}
'''+bindings[pos:]
    (root/"bindings.rs").write_text(bindings)
    shutil.copyfile(d/"gestures.rs.storage",root/"bindings.rs.storage")
    abi=d/"motion/abi"
    run(*cmd,"--cfg","adapted","--extern",f"exact_motion={abi}/libexact_motion.rlib","-Ldependency="+str(abi),"-Lnative="+str(d),"-lstatic=gestures","-o",root/"actual",env=dict(os.environ,GESTURE_BINDINGS=str(root/"bindings.rs")))
    actual=run(root/"actual")
    assert actual==expected,(expected,actual)
    for name in names:
        p=subprocess.run([root/"actual"],capture_output=True,text=True,env=dict(os.environ,GESTURE_SKIP=name))
        assert (p.returncode==72 and "missing K completion "+name in p.stderr) or (name=="session_create" and p.returncode==73),(name,p.returncode,p.stderr)
    rows=expected.splitlines()
    scroll=next(row for row in rows if row.startswith("scroll_arbitration "))
    drops="take_commits (2, [(1023, 17, 1023), (1024, 17, 1024)])"
    assert drops in rows
    controls={}
    for case,before,after in [
        ("F2",scroll,"scroll_arbitration "+str(int(scroll.split()[1])^4)),
        ("F3",drops,"take_commits (1, [(1025, 17, 1025)])")]:
        def observed(change,discard):
            return run(root/"actual",env=dict(os.environ,GESTURE_CHANGE=change,GESTURE_RUST=discard))
        altered=expected.replace(before,after)
        assert altered!=expected and observed(case,"")==altered,case+" missing K result propagation"
        assert observed("",case)==expected
        ignored=observed(case,case)
        assert ignored==expected and ignored!=altered,case+" replacement escaped detection"
        controls[case]=dict(stock=before,changed=after,discard_refused=ignored!=altered)
    return dict(refused=len(names),entries=names,reference=rows,result_controls=controls)

if __name__=="__main__":
    print(audit(lambda *args,**kw:subprocess.check_output(args,text=True,**kw)))
