"""Run from check.sh. All compiler output stays in scratch."""
import csv
import hashlib
import json
import os
from pathlib import Path
import pieces
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import assembly
import schema
import diagnostic_check
import literal_check
import shadow_check
import string_check
import ph_check
import rec_check

EXTRA = diagnostic_check.MODULES + literal_check.MODULES + shadow_check.MODULES + string_check.MODULES + ph_check.MODULES + rec_check.MODULES

root = Path.cwd()
rust = Path(os.environ.get("RUST_TREE", ".")).resolve()
src = rust / "contract/types/src"
target = Path(os.environ["CARGO_TARGET_DIR"]) / "release"
work = Path(tempfile.mkdtemp(prefix="ct-", dir=os.environ["TMPDIR"]))
laser = os.environ["LASER"]
print(work)
pin_file = Path(os.environ.get("KPORT", "."))/"compiler-pin"
pin = pin_file.read_text().strip() if pin_file.is_file() else os.environ["LASER_PIN"]
report = dict(rust_pin="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
              compiler_pin=pin, compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
              host=platform.platform(), entry="./check.sh", commands=[])
stage = report

def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def run(*args, cwd=work, reject=False):
    cmd = shlex.join(list(map(str, args)))
    info = (f"(cd {cwd} && {cmd})").replace(str(work), "$WORK").replace(laser,"$LASER")
    for path, key in [(root, "."), (rust, "$RUST_TREE"), (target.parent, "$CARGO_TARGET_DIR")]:
        info = info.replace(str(path),key)
    stage["commands"].append(info)
    p = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if bool(p.returncode) != reject or (reject and "--json" in args and not p.stdout.lstrip().startswith("{")):
        (work/"failure.log").write_text(info+"\n"+p.stdout)
        print(cmd[:130], p.stdout[-1350:])
        raise RuntimeError(f"unexpected exit {p.returncode}")
    return p.stdout

def dependencies():
    paths = [target/"deps", *sorted(target.glob("build/*/*/out"))]
    return ["-Ldependency="+str(d) for d in paths if d.exists()]

def compile_rust(name, *link):
    run("rustc", "--edition=2021", "-O", "-Clto=thin", "-Cpanic=abort", root/f"oracle/{name}.rs",
        *dependencies(),
        "--extern", f"contract_types={target}/libcontract_types.rlib",
        *link, "-o", work/name, cwd=rust)

def lit(data):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in data) + '"'

def render(rows):
    text = Path("oracle/replay.lsrk").read_text()
    for i, row in enumerate(rows):
        op, raw, sink, n, custom, tag, expected = row
        chunks = [bytes.fromhex(x) for x in custom.split(",")] if int(n) else []
        assert len(chunks) == int(n) <= 32 and len(expected)<2048
        if i%16==0:
            if i: text+="\treturn true\n"
            text+=f"\npub fn test_ct_url_{i}() -> bool:\n\tfacets no_gc, fuel\n"
        code = ["admit","list","pattern","js","origin","prefix","raster"].index(op)
        text += (f"\tif not ct_case(op: {code}, raw: {lit(bytes.fromhex(raw))}, sink: {sink}, "
                 f"custom: {lit(b''.join(chunks))}, sizes: {lit(bytes(map(len,chunks)))}, "
                 f"tag: {tag}, expected: {lit(bytes.fromhex(expected))}): return false\n")
    return text+"\treturn true\n"

def verify(path, *opts):
    proof = json.loads(run(laser,"verify",path,"--lean","--json",*opts))
    assert proof["ok"] and proof["lean_certify_ok"]
    a = proof["lean_approved_sites"]
    return dict(approved=a,residual=proof["lean_total_sites"]-a)

def step(name):
    global stage
    stage = report[name] = {"commands":[]}
    return stage

def stage_sources():
    for p in [Path("shared.lsrk"),*sorted(Path("vendor/base").glob("*.lsrk")),*sorted(Path("lead").glob("*.lsrk"))]:
        (work/p.name).write_text(pieces.source(p))
    (work/"abi").mkdir()

def build_native():
    for module,archive in [("url","ct"),("frames","frames")]+[(m,m) for m in EXTRA]:
        log=run(laser,"build",module+".lsrk","--lean","--release","--emit-abi",work/"abi",
                "--static-lib",work/f"lib{archive}.a")
        print(log.splitlines()[0])

def build_only():
    # All data comes from committed K. No fixture, Rust checkout or adapter.
    stage_sources()
    build_native()
    assembly.join(sys.modules[__name__])

def check():
    ctx=sys.modules[__name__]
    assembly.group_checks(ctx)
    assembly.join(ctx)
    probe=step("schema_imports")
    probe.update(schema.probe(ctx))
    print("Native sibling imports",probe["records"],"records",probe["fields"],"fields")
    step("reference")
    report["rustc_version"]=run("rustc","--version",cwd=rust).strip()
    assert report["rustc_version"].startswith("rustc 1.100.1 "),report["rustc_version"]
    run("cargo","build","--release","--offline","--locked","-p","contract-types","-p","contract-syntax","-p","exact-plan",cwd=rust)
    stage_sources()
    r = step("rung2")
    test = (src/"url.rs").read_text().split("    #[test]\n")[1].rsplit("}",1)[0]
    case = work/"case.rs"
    case.write_text(test)
    os.environ["CT_CASE"] = str(case)
    dep = (rust/"contract/lower/src/fetches.rs").read_text()
    start = dep.index("    fn an_origin_is_the_literal_head_of_the_url()")
    origin = work/"origin.rs"
    origin.write_text(dep[start:dep.index("    #[test]",start)])
    os.environ["CT_ORIGIN"] = str(origin)
    compile_rust("url")
    vectors = run("./url")
    rows = list(csv.reader(vectors.splitlines(), delimiter="\t"))
    from collections import Counter
    r["operations"]=dict(Counter(row[0] for row in rows))
    assert r["operations"]=={"admit":204,"pattern":16,"list":12,"origin":107,"prefix":4,"raster":1,"js":3}
    tests = render(rows)
    code = Path("lead/url.lsrk").read_text()
    (work/"cases.lsrk").write_text(code+"\n"+tests)
    verdict = json.loads(run(laser,"test","cases.lsrk","--json"))
    assert verdict["ok"] and verdict["passed"]==tests.count("pub fn test_ct_")
    assert set(verdict["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    r.update(arms=verdict["arms"], tests=verdict["passed"], vectors=len(rows), rejected=[])
    print("URL vectors",len(rows),"tests",verdict["passed"])
    for line in Path("oracle/mutations.tsv").read_text().splitlines():
        name,old,new = line.split("\t")
        assert code.count(old)==1, old
        mutant = work/f"wrong_{name}.lsrk"
        mutant.write_text(code.replace(old,new)+"\n"+tests)
        failure = json.loads(run(laser,"test",mutant,"--json",reject=True))
        assert failure["failed"]>0, failure
        r["rejected"].append(name)
        print("rejected",name)
    l = step("rung1")
    l["url"] = verify("url.lsrk")
    abi = work/"abi"
    log = run(laser,"build","url.lsrk","--lean","--release","--emit-abi",abi,"--static-lib",work/"libct.a")
    a,total = map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
    l["native_graph"]=dict(approved=a,residual=total-a)
    print("Native",l["native_graph"])
    w = step("wasm32")
    joined = (work/"text.lsrk").read_text()+Path("shared.lsrk").read_text()
    joined += re.sub(r"(?m)^from .*\n","",code)+"\n"+tests
    (work/"wasm.lsrk").write_text(joined)
    w.update(verify("wasm.lsrk","--target=wasm32"))
    run(laser,"build","wasm.lsrk","--lean","--release","--target=wasm32","-o","ct.wasm")
    w["passed"]=int(run("node",root/"oracle/wasm.js","ct.wasm"))
    assert w["passed"]==verdict["passed"]
    print("Wasm",w["passed"])
    assert Path("oracle/url.tsv").read_text()==vectors
    report["hashes"]={str(p):sha(p) for p in [Path("shared.lsrk"),Path("lead/url.lsrk"),Path("oracle/url.tsv")]}
    import frame_check
    frame_check.check(sys.modules[__name__])
    for name in ["lead/frame.lsrk","lead/frames.lsrk","oracle/frame.tsv"]:
        report["hashes"][name] = sha(Path(name))
    diagnostic_check.check(ctx)
    literal_check.check(ctx)
    shadow_check.check(ctx)
    string_check.check(ctx)
    ph_check.check(ctx)
    rec_check.check(ctx)
    from integrate import integrate
    integration = step("rung3")
    integration["bypassed"]=["src/url.rs","src/frame.rs","src/frames.rs"]+[f"src/{m}.rs" for m in EXTRA]
    bindings()
    integrate(run,rust,root,work,integration)
    inputs = [src/f for f in ["url.rs","frame.rs","frames.rs","lib.rs","scope_tests.rs"]]
    inputs.extend(src/(m+".rs") for m in EXTRA)
    inputs.append(rust/"contract/lower/src/fetches.rs")
    report["rust_inputs"]={str(p.relative_to(rust)):sha(p) for p in inputs}
    for p in [Path("vendor/base/text.lsrk"), *sorted(Path("oracle/adapter").glob("*.rs"))]:
        report["hashes"][str(p)]=sha(p)
    assert sha(Path(laser))==report["compiler_sha256"],"K compiler changed during check"
    if pin_file.is_file(): assert pin_file.read_text().strip()==pin, "K pin changed during check"
    Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")

def bindings():
    code = 'include!("abi/url.rs");\n'
    libraries = ["-lstatic=ct"]
    if (work/"libframes.a").exists():
        for mod in ["frame","frames"]:
            code+=f'pub mod {mod} {{ include!("abi/{mod}.rs"); }}\n'
        libraries+=["-lstatic=frames"]
    for mod in EXTRA:
        code+=f'pub mod {mod} {{ include!("abi/{mod}.rs"); }}\n'
        libraries+=["-lstatic="+mod]
    (work/"ffi.rs").write_text(code)
    run("rustc","--edition=2021","-O","--crate-name","ct_ffi","--crate-type=rlib",
        work/"ffi.rs","-Lnative="+str(work),*libraries,"-o",work/"libct_ffi.rlib",cwd=rust)

def bench():
    run("cargo","build","--release","--offline","--locked","-p","contract-types","-p","contract-syntax","-p","exact-plan",cwd=rust)
    stage_sources()
    build_native()
    bindings()
    import frame_check
    frame_check.harvest(src,work)
    link = ["--extern",f"ct_ffi={work}/libct_ffi.rlib"]
    compile_rust("bench",*link)
    summarize("mixed-url-admission",run("./bench"))
    summarize("frame-find-64",run("./bench","frame"))
    compile_rust("bench",*link,"--cfg","trace")
    print(run("./bench"),end="")
    print(run("./bench","frame"),end="")

    diagnostic_check.bench(sys.modules[__name__])
    literal_check.bench(sys.modules[__name__])
    shadow_check.bench(sys.modules[__name__])
    string_check.bench(sys.modules[__name__])
    ph_check.bench(sys.modules[__name__])
    integrated_bench()

def integrated_bench():
    from integrate import overlay
    shadow = overlay(run, rust, root, work)
    crates = ["contract-syntax","exact-num","exact-route","exact-plan","exact-stdlib"]
    run("cargo","build","--release","--offline","--locked","-p","contract-types",
        *[arg for c in crates for arg in ("-p",c)],cwd=rust)
    libs = [c.replace("-","_") for c in crates]
    external = [arg for c in libs for arg in ("--extern",f"{c}={target}/lib{c}.rlib")]
    lib=work/"libadapted_types.rlib"
    run("rustc","--edition=2021","--crate-type=rlib","--crate-name","adapted_types",
        "-O","-Ccodegen-units=1","-Cpanic=abort","-Cembed-bitcode=yes","-Cdebug-assertions=no",
        shadow/"contract/types/src/lib.rs",*dependencies(),*external,
        "--extern",f"ct_ffi={work}/libct_ffi.rlib","-o",lib,cwd=rust)
    args=["-Ldependency="+str(work),"--extern",f"adapted_types={lib}",*external[:2]]
    compile_rust("checker",*args)
    summarize("checker-actions-32",run("./checker"),64)
    compile_rust("checker",*args,"--cfg","trace")
    print(run("./checker"),end="")
    rec_check.bench(sys.modules[__name__],args)

def summarize(name,samples,count=65536):
    from random import Random
    from statistics import median
    print(name,f"ns / {count} calls. Rust, Rust control, K adapter")
    print(samples,end="")
    pairs = [list(map(int,line.split())) for line in samples.splitlines()]
    assert len(pairs)==21
    for i in [1,2]:
        ratios = [(v[i]/v[0]-1)*100 for v in pairs]
        rng = Random(243)
        boot = sorted(median(rng.choices(ratios,k=21)) for _ in range(10000))
        print(f"arm {i} change {median(ratios):+.2f}% 95% interval [{boot[249]:+.2f}, {boot[9749]:+.2f}]")

if __name__=="__main__":
    if sys.argv[1:]==["build"]: build_only()
    elif not os.environ.get("RUST_TREE"): raise SystemExit("set RUST_TREE for differential and integrated tests")
    elif sys.argv[1:]==["bench"]: bench()
    elif len(sys.argv)==1: check()
    else: raise SystemExit("usage: ./check.sh [bench|build]")
