from pathlib import Path
import json, os, platform, subprocess, sys, hashlib
root = Path(os.environ["LANE_ROOT"])
d, rust = root/"scratch", root/"rust"
target = Path(os.environ["CARGO_TARGET_DIR"])
laser = os.environ["LASER"]
bench = sys.argv[1:] == ["bench"]
def run(*args, cwd=None, refuse=False):
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if bool(p.returncode) != refuse:
        print(p.stdout[-3000:])
        raise RuntimeError(args)
    return p.stdout
def build_rs(name, *flags):
    run("rustc","--edition=2021","-O","-Cpanic=abort","-Clto=thin","-Ccodegen-units=1",
        Path.cwd()/f"oracle/{name}.rs","--extern",f"exact_loader={target}/release/libexact_loader.rlib",
        "-L",f"dependency={target}/release/deps",*(f"-Ldependency={p}" for p in target.glob("release/build/*/*/out")),*flags,"-o",d/name,cwd=rust)
def library(name, paths):
    src=d/f"{name}.lsrk"
    src.write_text("\n".join(Path(x).read_text() for x in paths))
    b=json.loads(run(laser,"build",src,"--release","--lean","--target=native64","--emit-abi",d,"--json"))
    run(laser,"build",src,"--release","--lean","--target=wasm32","-o",d/f"{name}.wasm")
    run("clang","-std=c11","-O3","-ffp-contract=off","-fstack-usage","-c",d/f"{name}.c","-o",d/f"{name}.o")
    run("llvm-ar","rcsD",d/f"lib{name}.a",d/f"{name}.o")
    return dict(approved=b["lean_approved"],residual=b["lean_total"]-b["lean_approved"],ir=b["ir_hash"])
def replay(name, tests, mutations):
    base=(d/f"{name}.lsrk").read_text()
    path=d/f"{name}_tests.lsrk"
    path.write_text(base+"\n"+tests)
    out=run(laser,"test",path,"--target=native64","--json")
    print(out[:280])
    (d/f"{name}.json").write_text(out)
    wasm=d/f"{name}_tests.wasm"
    run(laser,"build",path,"--release","--lean","--target=wasm32","-o",wasm)
    assert int(run("node","oracle/wasm.mjs",wasm))==json.loads(out)["passed"]
    for old,new in mutations:
        assert base.count(old)==1,old
        bad=d/"mutation.lsrk"
        bad.write_text(base.replace(old,new)+"\n"+tests)
        result=run(laser,"test",bad,"--target=native64","--json",refuse=True)
        print(result[:220])
        assert json.loads(result)["failed"] > 0,result[:500]
    return dict(arms=json.loads(out)["arms"]+["wasm32"],tests=tests.count("pub fn test_"),vectors_sha256=hashlib.sha256(tests.encode()).hexdigest(),refused=[m[0] for m in mutations])
run("cargo","build","--offline","--locked","--release","-p","exact-loader","--lib",cwd=rust)
lib=library("loader",Path("modules").read_text().split())
if sys.argv[1:]==["build"]:
    print(lib)
    sys.exit()
if bench:
    build_rs("bench","-L",f"native={d}","-lstatic=loader")
    print(run(d/"bench"))
    sys.exit()
build_rs("vectors")
tests=Path("oracle/round.lsrk").read_text()+run(d/"vectors")
scenarios=run("python3","oracle/stock.py")
scenarios=scenarios[scenarios.index("pub fn test_loader_history"):]
tests+=Path("oracle/traffic.lsrk").read_text()+scenarios+Path("oracle/history.lsrk").read_text()
(d/"vectors.lsrk").write_text(tests)
ev={"exact3":"fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f","laser":(root.parent.parent/"COMPILER.md").read_text().split("Current pin: ")[1].split()[0],
    "host":platform.platform(),"rung1":{"command":"laser build --release --lean --target=native64 and --target=wasm32","loader":lib},
    "rung2":{"command":"cargo build --offline --locked --release -p exact-loader --lib; oracle/vectors.rs; laser test --target=native64 --json","loader":replay("loader",tests,[("now-at<book[p+6]","now-at<=book[p+6]"),("if g[p+3]!=0: return 12","if g[p+3]!=0: return 1"),("if settle or h[0]<now","if true"),("if index>=cutoff","if index>cutoff"),("if due<=now","if due<now"),("rows[chosen+8]+=1","rows[chosen+8]+=2"),("if clear or loader_ci","if true or loader_ci"),("dst[16]=as_u8(count)","dst[16]=0"),("read_u64_le(0)","read_u64_le(1)"),("base_sha256(s: data","base_sha256(s: b\"\"")])}}
Path("evidence.json").write_text(json.dumps(ev,indent=2)+"\n")
