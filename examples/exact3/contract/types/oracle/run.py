"""Run from check.sh. All compiler output stays in scratch."""
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tempfile

root = Path.cwd()
lane = Path(os.environ["LANE_ROOT"])
rust = lane / "rust"
src = rust / "contract/types/src"
target = Path(os.environ["CARGO_TARGET_DIR"]) / "release"
work = Path(tempfile.mkdtemp(prefix="ct-", dir=lane/"scratch"))
laser = os.environ["LASER"]
print(work)
report = dict(rust_pin="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
              compiler_pin=(Path(os.environ["KPORT"])/"compiler-pin").read_text().strip(),
              host=platform.platform(), entry="./check.sh", commands=[])
stage = report

def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def run(*args, cwd=work, reject=False):
    cmd = shlex.join(list(map(str, args)))
    info = (f"(cd {cwd} && {cmd})").replace(str(work), "$WORK").replace(laser,"$LASER")
    stage["commands"].append(info.replace(str(lane), "$LANE_ROOT"))
    p = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if bool(p.returncode) != reject:
        (work/"failure.log").write_text(info+"\n"+p.stdout)
        print(cmd[:130], p.stdout[-1350:])
        raise RuntimeError(f"unexpected exit {p.returncode}")
    return p.stdout

def compile_rust(name, *link):
    paths = [target/"deps", *sorted(target.glob("build/*/*/out"))]
    run("rustc", "--edition=2021", "-O", "-Clto=thin", "-Cpanic=abort", root/f"oracle/{name}.rs",
        *["-Ldependency="+str(d) for d in paths if d.exists()],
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

def check():
    run("cargo","build","--release","--offline","--locked","-p","contract-types",cwd=rust)
    for p in [Path("shared.lsrk"),Path("vendor/base/text.lsrk"),Path("lead/url.lsrk")]:
        shutil.copy(p,work/p.name)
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
    abi.mkdir()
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
    Path("oracle/url.tsv").write_text(vectors)
    report["hashes"]={str(p):sha(p) for p in [Path("shared.lsrk"),Path("lead/url.lsrk"),Path("oracle/url.tsv")]}
    from integrate import integrate
    integration = step("rung3")
    integration["bypassed"]=["src/url.rs"]
    bindings()
    integrate(run,rust,root,work,integration)
    report["rust_inputs"] = {p.name:sha(p) for p in [src/"url.rs",rust/"contract/lower/src/fetches.rs"]}
    Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")

def bindings():
    os.environ["CT_CASE"] = str(work/"case.rs")
    run("rustc","--edition=2021","-O","--crate-name","ct_ffi","--crate-type=rlib",
        work/"abi/url.rs","-Lnative="+str(work),"-lstatic=ct","-o",work/"libct_ffi.rlib",cwd=rust)

def bench():
    from random import Random
    from statistics import median
    run("cargo","build","--release","--offline","--locked","-p","contract-types",cwd=rust)
    for p in [Path("shared.lsrk"),Path("vendor/base/text.lsrk"),Path("lead/url.lsrk")]:
        shutil.copy(p,work/p.name)
    (work/"abi").mkdir()
    run(laser,"build","url.lsrk","--lean","--release","--emit-abi",work/"abi","--static-lib",work/"libct.a")
    bindings()
    link = ["--extern",f"ct_ffi={work}/libct_ffi.rlib"]
    compile_rust("bench",*link)
    samples = run("./bench")
    print("mixed-url-admission ns / 65536 calls. Rust, Rust control, K adapter")
    print(samples,end="")
    pairs = [list(map(int,line.split())) for line in samples.splitlines()]
    assert len(pairs)==21
    for i in [1,2]:
        ratios = [(v[i]/v[0]-1)*100 for v in pairs]
        rng = Random(243)
        boot = sorted(median(rng.choices(ratios,k=21)) for _ in range(10000))
        print(f"arm {i} change {median(ratios):+.2f}% 95% interval [{boot[249]:+.2f}, {boot[9749]:+.2f}]")
    compile_rust("bench",*link,"--cfg","trace")
    print(run("./bench"),end="")

if __name__=="__main__":
    if sys.argv[1:]==["bench"]: bench()
    elif len(sys.argv)==1: check()
    else: raise SystemExit("usage: ./check.sh [bench]")
