"""Same detent transaction in optimized stock and adapted processes."""
import os,sys,subprocess,json,shutil,statistics,re
from pathlib import Path
from native import common,rust,d
from integrate import adapter

def measure():
    target=common/"bench-target"
    abi=d/"motion/abi"
    lib=(rust/"apple/src/lib.rs").read_text()
    header=lib[lib.index("/// Flat C-ABI projection of one"):lib.index("pub mod gestures;")+len("pub mod gestures;")]
    env=dict(os.environ,CARGO_PROFILE_RELEASE_LTO="false",GESTURE_BINDINGS=str(d/"gestures.rs"))
    result=dict(name="detent create/register/down/move/move/up/two drains/drop",iterations=1000,raw=[],commands=[])
    def run(*args,**kw):
        result["commands"].append(" ".join(map(str,args)).replace(str(d),"$TMPDIR").replace(str(common),"$CARGO_TARGET_DIR/apple-gestures").replace(str(rust),"$RUST_TREE"))
        return subprocess.check_output(args,text=True,env=env,**kw)
    output=run("cargo","build","--release","--locked","--offline","--target-dir",target,"-p","exact-motion","--message-format=json",cwd=rust)
    paths=sorted({str(Path(p).parent) for row in output.splitlines() for p in json.loads(row).get("filenames",[]) if p.endswith(".rlib")})
    flags=["rustc","-O","--edition=2021","-Cpanic=abort","-Ccodegen-units=1"]
    run(*flags,"--crate-type=rlib","--crate-name=exact_motion",d/"motion/facade/motion/src/lib.rs","--extern","laser_motion="+str(abi/"liblaser_motion.rlib"),"--out-dir",target)
    for label,src,motion,extra in [
        ("rust",(rust/"apple/src/gestures.rs").read_text(),target/"release",["-Ldependency="+p for p in paths]),
        ("k",adapter(),target,["-Ldependency="+str(abi),"-Lnative="+str(d),"-lstatic=gestures"])]:
        base=target/label
        base.mkdir(exist_ok=True)
        (base/"gestures.rs").write_text(src)
        (base/"main.rs").write_text("use core::ffi::c_void;\n"+header+"\n"+Path("oracle/bench.rs").read_text())
        run(*flags,"--cfg",'feature="gestures"',base/"main.rs","--extern","exact_motion="+str(motion/"libexact_motion.rlib"),*extra,"-o",base/"bench")
    def sample(label):
        mac=sys.platform=="darwin"
        p=subprocess.run(["/usr/bin/time","-l" if mac else "-v",target/label/"bench",str(result["iterations"])],text=True,capture_output=True,check=True)
        ns,checksum=map(int,p.stdout.split())
        assert checksum==27*result["iterations"]
        pattern=r"(\d+)\s+maximum resident set size" if mac else r"Maximum resident set size \(kbytes\): (\d+)"
        rss=int(re.search(pattern,p.stderr)[1])*(1 if mac else 1024)
        return dict(ns=ns,peak_rss_bytes=rss,checksum=checksum)
    for i in range(8):
        pair={name:sample(name) for name in (["rust","k"] if i%2==0 else ["k","rust"])}
        print(pair,flush=True)
        if i: result["raw"].append(pair)
    for label in ("rust","k"):
        result[label]={key:statistics.median(row[label][key] for row in result["raw"]) for key in ("ns","peak_rss_bytes")}
    result["compiler"]=env["K_PIN"]
    result["rust_pin"]=env["EXACT3_PIN"]
    result["rustc"]=run("rustc","--version").strip()
    Path("baseline.json").write_text(json.dumps(result,indent=2)+"\n")
if __name__=="__main__": measure()
