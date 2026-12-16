"""Run from check.sh. All compiler output stays in scratch."""
import csv
import fcntl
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
import snapshots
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
pin = os.environ.get("K_PIN") or os.environ.get("LASER_PIN") or pin_file.read_text().strip()
if pin_file.is_file(): assert pin_file.read_text().strip()==pin, "K pin disagrees with environment"
report = dict(rust_pin=os.environ.get("EXACT3_PIN","fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"),
              compiler_pin=pin, compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
              host=platform.platform(), entry="./check.sh", commands=[])
report["base"] = snapshots.verify(root)
stage = report

def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def completed_test(output, path, cwd, reject):
    # A compile error or timeout is never evidence against a mutant.
    # Each caller requests exactly one file, even for a negative test.
    result=json.loads(output)
    assert result["test_report_version"]==2 and result["entry_errors"]==0
    entry,=result["entries"]
    assert (cwd/entry["path"]).resolve()==(cwd/path).resolve(),entry["path"]
    assert entry["status"]=="complete",entry.get("error")
    tests=entry["tests"]
    assert tests and all(t["status"] in ("passed","failed") for t in tests)
    passed=sum(t["status"]=="passed" for t in tests)
    assert (passed,len(tests)-passed)==(result["passed"],result["failed"])
    assert result["ok"]==(not reject) and (passed!=len(tests))==reject

def run(*args, cwd=work, reject=False):
    is_test=args[:2]==(laser,"test")
    if is_test:
        assert len(args)==4 and args[3]=="--json",args
        args=(*args,"--native-timeout-ms","3600000")
    cmd = shlex.join(list(map(str, args)))
    info = (f"(cd {cwd} && {cmd})").replace(str(work), "$WORK").replace(laser,"$LASER")
    for path, key in [(root, "."), (rust, "$RUST_TREE"), (target.parent, "$CARGO_TARGET_DIR")]:
        info = info.replace(str(path),key)
    stage["commands"].append(info)
    probe=args[0]=="node" and reject and Path(args[1]).name=="direct.js"
    try:
        p=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,
                         stderr=subprocess.STDOUT,timeout=180 if probe else None)
    except subprocess.TimeoutExpired:
        # A stopped VM gives no evidence. Require the second invocation
        # to finish and pass the normal exit and vector checks.
        stage.setdefault("invalidated",[]).append(info)
        print("Timed out, repeating Wasm probe",info,flush=True)
        stage["commands"].append(info)
        p=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,
                         stderr=subprocess.STDOUT,timeout=180)
    if bool(p.returncode) != reject or (reject and "--json" in args and not p.stdout.lstrip().startswith("{")):
        (work/"failure.log").write_text(info+"\n"+p.stdout)
        print(cmd[:130], p.stdout[-1350:])
        raise RuntimeError(f"unexpected exit {p.returncode}")
    if is_test:
        try:
            completed_test(p.stdout,Path(args[2]),Path(cwd),reject)
        except Exception:
            (work/"failure.log").write_text(info+"\n"+p.stdout)
            raise
    return p.stdout

REFERENCE=("contract-types","contract-syntax","exact-plan","exact-num","exact-route","exact-stdlib")
archives={}
search_dirs=set()

def build_reference():
    # Cargo releases its target lock before the JSON consumer opens
    # the published archives. Another check can relink them in between.
    # Serialize publication and take private copies for this invocation.
    with (target.parent/"contract-types-reference.lock").open("a") as lock:
        fcntl.flock(lock,fcntl.LOCK_EX)
        collect_reference()

def collect_reference():
    destination=work/"stock-archives"
    destination.mkdir(exist_ok=True)
    # Use only the artifacts Cargo selected for this invocation. Previous
    # compiler versions and profiles may coexist in the target directory.
    result=run("cargo","build","--release","--offline","--locked","--message-format=json",
               *[v for package in REFERENCE for v in ("-p",package)],cwd=rust)
    archives.clear()
    search_dirs.clear()
    required={name.replace("-","_") for name in REFERENCE}
    for line in result.splitlines():
        if not line.startswith("{"): continue
        msg=json.loads(line)
        if msg.get("reason")!="compiler-artifact": continue
        name=msg["target"]["name"]
        for path in map(Path,msg["filenames"]):
            if path.suffix in (".rlib",".so",".dylib",".rmeta"):
                search_dirs.add(path.parent)
            if name in required and path.suffix==".rlib":
                assert path.is_file() and name not in archives,(name,path)
                private=destination/path.name
                shutil.copyfile(path,private)
                archives[name]=private
    assert set(archives)==required,required-set(archives)

def external(name):
    return f"{name}={archives[name]}"

def dependencies():
    return ["-Ldependency="+str(d) for d in sorted(search_dirs)]

def compile_rust(name, *link):
    run("rustc", "--edition=2021", "-O", "-Clto=thin", "-Cpanic=abort", root/f"oracle/{name}.rs",
        *dependencies(),
        "--extern", external("contract_types"),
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
    for p in [Path("shared.lsrk"),*assembly.production("shared"),*sorted(Path("vendor/base").glob("*.lsrk")),*sorted(Path("lead").glob("*.lsrk"))]:
        (work/p.name).write_text(pieces.source(p))
    (work/"abi").mkdir()

def build_native():
    for module,archive in [("url","ct"),("frames","frames")]+[(m,m) for m in EXTRA]:
        log=run(laser,"build",module+".lsrk","--lean","--release","--emit-abi",work/"abi",
                "--static-lib",work/f"lib{archive}.a")
        print(log.splitlines()[0])

def build_only():
    # All data comes from committed K. No fixture, Rust checkout or adapter.
    import live
    live.build(sys.modules[__name__])
    stage_sources()
    build_native()
    assembly.join(sys.modules[__name__],full=True)

def stage_test(test):
    # The shared handle schema lives at the crate root. Stage the
    # exact file beside its new readers without creating a second copy
    # in the checkout or changing the original import layout.
    directory=work/"siblings"
    if not directory.exists():
        shutil.copytree(root/"shared",directory)
        shutil.copy(root/"shared.lsrk",directory)
        for filename in ("number.lsrk","fields.lsrk"):
            shutil.copy(root/"vendor/base"/filename,directory)
        for filename in ("document.lsrk","occurrences.lsrk"):
            path=root/"vendor/contract/syntax/shared"/filename
            shutil.copy(path,directory/filename)
            report.setdefault("syntax_inputs",{})[str(path.relative_to(root))]=sha(path)
    return directory/test.name

def check_imports(ctx):
    for name,probe in (("schema_imports",schema.probe),("service_imports",schema.service_records)):
        result=step(name)
        result.update(probe(ctx))
        print("Sibling imports",name,result["records"],"records",result["fields"],"fields",flush=True)

def check(joined_only=False):
    ctx=sys.modules[__name__]
    report["inventory"]={p:sha(Path(p)) for p in ("inventory.tsv","GROUPS.tsv","coverage.csv")}
    assembly.join(ctx)
    assembly.replay_joined(ctx)
    runner=root/"oracle/surface.js"
    trace=root/"oracle/diagnostics.tsv"
    direct=json.loads(run("node",runner,"ct.wasm",trace))
    assert direct["visits"]==27 and direct["sites"]==22 and direct["answers"]==337
    report["joined_surface"]={**direct,"runner":sha(runner),"trace":sha(trace)}
    print("Joined Wasm surface visits",direct["visits"],"answers",direct["answers"])
    for test in sorted(Path("shared").glob("test_*.lsrk")):
        checks=step(test.stem)
        checks["sha256"]=sha(test)
        path=stage_test(test)
        native=json.loads(run(laser,"test",path,"--json"))
        assert native["ok"] and native["passed"]>0
        assert set(native["arms"])=={"native-o3","native-asan-ubsan","pilot"}
        checks.update(arms=native["arms"],passed=native["passed"])
        checks["native"]=verify(path)
        checks["wasm32"]=verify(path,"--target=wasm32")
        run(laser,"build",path,"--lean","--release","--target=wasm32","-o",test.stem+".wasm")
        assert int(run("node",root/"oracle/wasm.js",test.stem+".wasm"))==native["passed"]
        print(test.stem,"both targets",native["passed"])
    import short_loan
    loans=step("short_loans")
    for module in short_loan.PROBES:
        loans[module]=short_loan.check(ctx,module)
    import type_faults
    type_faults.check(ctx)
    check_imports(ctx)
    step("reference")
    report["rustc_version"]=run("rustc","--version",cwd=rust).strip()
    assert report["rustc_version"].startswith("rustc 1.100.1 "),report["rustc_version"]
    build_reference()
    if joined_only:
        import combined
        report["entry"]="./check.sh joined"
        combined.check(ctx)
        assert sha(Path(laser))==report["compiler_sha256"]
        if pin_file.is_file(): assert pin_file.read_text().strip()==pin
        (work/"joined-evidence.json").write_text(json.dumps(report,indent=2)+"\n")
        return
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
    space=step("unicode_whitespace")
    os.environ["CT_TEXT_ABI"]=str(abi/"text.rs")
    run("rustc","--edition=2021","-O",root/"oracle/whitespace.rs",
        "-Lnative="+str(work),"-lstatic=ct","-o",work/"whitespace",cwd=rust)
    compared,matched=map(int,run("./whitespace").split())
    assert (compared,matched)==(1112064,25)
    space.update(scalars=compared,white_space=matched,differences=0)
    print("Unicode whitespace",compared,"scalars",matched,"members")
    w = step("wasm32")
    joined = (work/"text.lsrk").read_text()+Path("shared.lsrk").read_text()
    joined += re.sub(r"(?m)^from .*\n","",code)+"\n"+tests
    (work/"wasm.lsrk").write_text(joined)
    w.update(verify("wasm.lsrk","--target=wasm32"))
    run(laser,"build","wasm.lsrk","--lean","--release","--target=wasm32","-o","url.wasm")
    w["passed"]=int(run("node",root/"oracle/wasm.js","url.wasm"))
    assert w["passed"]==verdict["passed"]
    print("Wasm",w["passed"])
    assert Path("oracle/url.tsv").read_text()==vectors
    report["hashes"]={str(p):sha(p) for p in [Path("shared.lsrk"),Path("lead/url.lsrk"),Path("oracle/url.tsv"),Path("oracle/whitespace.rs")]}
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
    import combined
    from unittest.mock import patch
    with patch.dict(os.environ):
        integrate(run,rust,root,work,integration)
    with patch.dict(os.environ):
        combined.check(ctx)
    # Catch joined regressions early. Each landed group still rebuilds
    # from source in an independent tree before evidence is published.
    with patch.dict(os.environ):
        os.environ.pop("CT_CASE",None)
        os.environ.pop("CT_ORIGIN",None)
        assembly.group_checks(ctx)
    # Run the unmodified suites before spending CPU on any changed
    # mutation inputs. Publication still requires every audit to pass.
    audit = step("input_audit")
    output = run("python3", "-u", "oracle/input_audit.py", "--verify", cwd=root)
    manifest = Path(output.splitlines()[0]) / "audit-inputs.json"
    results = json.loads(manifest.read_text())
    audit["results"] = {name: item["result"] for name, item in results.items()}
    audit["manifest_sha256"] = sha(manifest)
    print(output, end="")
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
    build_reference()
    stage_sources()
    build_native()
    bindings()
    import frame_check
    frame_check.harvest(src,work)
    link = ["--extern",f"ct_ffi={work}/libct_ffi.rlib"]
    link.extend(["--extern",external("contract_syntax")])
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

def integrated_bench(joined=False,only=None):
    link=["--extern",f"ct_ffi={work}/libct_ffi.rlib"]
    if joined:
        import combined
        ctx=sys.modules[__name__]
        build_reference()
        print("Compiler",pin,run("rustc","--version",cwd=rust).strip())
        assembly.join(ctx)
        assembly.replay_joined(ctx)
        shadow,library=combined.stage(ctx)
        link=combined.extern(library)
    else:
        from integrate import overlay
        shadow=overlay(run,rust,root,work)
    crates = ["contract-syntax","exact-num","exact-route","exact-plan","exact-stdlib"]
    libs = [c.replace("-","_") for c in crates]
    linked = [arg for c in libs for arg in ("--extern",external(c))]
    lib=work/"libadapted_types.rlib"
    run("rustc","--edition=2021","--crate-type=rlib","--crate-name","adapted_types",
        "-O","-Ccodegen-units=1","-Cpanic=abort","-Cembed-bitcode=yes","-Cdebug-assertions=no",
        shadow/"contract/types/src/lib.rs",*dependencies(),*linked,
        *link,"-o",lib,cwd=rust)
    args=["-Ldependency="+str(work),"--extern",f"adapted_types={lib}",*linked[:2]]
    compile_rust("checker",*args)
    if joined:
        outputs=run("./checker",rust/"contract/cli/tests/vnext/llp1223_002.rs").splitlines()
        print("Refinement API",outputs.count("ok"),"accepted",outputs.count("refused"),"refused")
    summarize("joined-checker-actions-32" if joined else "checker-actions-32",run("./checker"),64)
    compile_rust("checker",*args,"--cfg","trace")
    print(run("./checker"),end="")
    if not joined:
        rec_check.bench(sys.modules[__name__],args)
        return
    if only=="producer":
        import publication
        if getattr(ctx,"providers",False):
            compile_rust("branch_bench",*args)
            summarize("joined-recording-128",run("./branch_bench"),64)
            compile_rust("branch_bench",*args,"--cfg","trace")
            print(run("./branch_bench"),end="")
        return publication.bench(ctx,lib,link)
    if only:
        shutil.copy(root/"oracle/meter.rs",work)
        return joined_probe(only,lib,args)
    shutil.copy(root/"collections/oracle/bench.rs",work/"collections_probe.rs")
    shutil.copy(root/"oracle/meter.rs",work)
    for trace in (False,True):
        run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",work/"collections_probe.rs",
            *dependencies(),"--extern",external("contract_types"),*args,
            *(["--cfg","trace"] if trace else []),"-o",work/"collections_probe",cwd=rust)
        out=run("./collections_probe","checker-collections")
        if trace:print(out,end="")
        else:summarize("joined-checker-collections",out,64)

    shutil.copy(root/"data/oracle/bench.rs",work/"data_probe.rs")
    for trace in (False,True):
        run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",work/"data_probe.rs",
            *dependencies(),"--extern",external("contract_types"),"--extern",f"adapted={lib}",
            "--cfg","joined",*args,*(["--cfg","trace"] if trace else []),"-o",work/"data_probe",cwd=rust)
        for mode in ("checker-json","checker-inline"):
            out=run("./data_probe",mode)
            if trace:print(out,end="")
            else:summarize("joined-"+mode,out,64)

    shutil.copy(root/"checks/oracle/bench.rs",work/"checks_probe.rs")
    for trace in (False,True):
        run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",work/"checks_probe.rs",
            *dependencies(),"--extern",external("contract_types"),"--extern",f"adapted={lib}",
            "--cfg","joined",*args,*(["--cfg","trace"] if trace else []),"-o",work/"checks_probe",cwd=rust)
        for mode in ("checker-commands",):
            out=run("./checks_probe",mode)
            if trace:print(out,end="")
            else:summarize("joined-"+mode,out,64)

    shutil.copy(root/"calls/oracle/bench.rs",work/"calls_probe.rs")
    for trace in (False,True):
        run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",work/"calls_probe.rs",
            *dependencies(),"--extern",external("contract_types"),"--extern",f"adapted={lib}",
            "--cfg","joined",*args,*(["--cfg","trace"] if trace else []),"-o",work/"calls_probe",cwd=rust)
        for mode in ("checker-calls",):
            out=run("./calls_probe",mode)
            if trace:print(out,end="")
            else:summarize("joined-"+mode,out,64)

    shutil.copy(root/"patterns/oracle/bench.rs",work/"patterns_probe.rs")
    for trace in (False,True):
        run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",work/"patterns_probe.rs",
            *dependencies(),"--extern",external("contract_types"),"--extern",f"adapted={lib}",
            "--cfg","joined",*args,*(["--cfg","trace"] if trace else []),"-o",work/"patterns_probe",cwd=rust)
        for mode in ("checker-patterns",):
            out=run("./patterns_probe",mode)
            if trace:print(out,end="")
            else:summarize("joined-"+mode,out,64)

    shutil.copy(root/"components/oracle/bench.rs",work/"components_probe.rs")
    for trace in (False,True):
        run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",work/"components_probe.rs",
            *dependencies(),"--extern",external("contract_types"),"--extern",f"adapted={lib}",
            "--cfg","joined",*args,*(["--cfg","trace"] if trace else []),"-o",work/"components_probe",cwd=rust)
        for mode in ("checker-components",):
            out=run("./components_probe",mode)
            if trace:print(out,end="")
            else:summarize("joined-"+mode,out,64)

    joined_probe("facts",lib,args)
    joined_probe("holes",lib,args)

def joined_probe(group,lib,args):
    name=group+"_probe"
    mode="checker-"+group
    shutil.copy(root/group/"oracle/bench.rs",work/(name+".rs"))
    for trace in (False,True):
        run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",work/(name+".rs"),
            *dependencies(),"--extern",external("contract_types"),"--extern",f"adapted={lib}",
            "--cfg","joined",*args,*(["--cfg","trace"] if trace else []),"-o",work/name,cwd=rust)
        out=run("./"+name,mode)
        if trace:print(out,end="")
        else:summarize("joined-"+mode,out,64)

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
    if sys.argv[1:]==["live"]:
        import live
        live.check(sys.modules[__name__])
    elif sys.argv[1:]==["imports"]:
        report["entry"]="./check.sh imports"
        check_imports(sys.modules[__name__])
        assert sha(Path(laser))==report["compiler_sha256"]
        (work/"imports.json").write_text(json.dumps(report,indent=2)+"\n")
    elif sys.argv[1:]==["build"]: build_only()
    elif sys.argv[1:]==["build-inputs"]:
        import expand_check, live
        live.build(sys.modules[__name__])
        providers=True
        assembly.join(sys.modules[__name__])
        for path in expand_check.PROVIDER.glob("*.lsrk"): shutil.copy(path,work)
        shutil.copy("inputs/expansion.lsrk",work)
        for options in ([],["--target=wasm32"]):
            print("Expansion API",options,verify("expansion.lsrk",*options))
    elif not os.environ.get("RUST_TREE"): raise SystemExit("set RUST_TREE for differential and integrated tests")
    elif sys.argv[1:]==["bench"]: bench()
    elif sys.argv[1:]==["bench-joined"]: integrated_bench(True)
    elif sys.argv[1:] in (["bench-joined","facts"],["bench-joined","holes"],["bench-joined","producer"]): integrated_bench(True,sys.argv[2])
    elif sys.argv[1:]==["inputs"]:
        import input_tests
        input_tests.check(sys.modules[__name__])
    elif sys.argv[1:]==["expansion"]:
        import expand_check
        expand_check.check(sys.modules[__name__])
    elif sys.argv[1:]==["bench-live"]:
        import live_bench
        live_bench.bench(sys.modules[__name__])
    elif sys.argv[1:]==["bench-expansion"]:
        import expansion_bench
        expansion_bench.bench(sys.modules[__name__])
    elif sys.argv[1:]==["bench-providers"]:
        providers=True
        integrated_bench(True,"producer")
    elif sys.argv[1:]==["providers"]:
        import providers
        providers.prepare(sys.modules[__name__])
    elif sys.argv[1:]==["joined"]: check(joined_only=True)
    elif len(sys.argv)==1: check()
    else: raise SystemExit("usage: ./check.sh [live|bench-live|imports|joined|providers|inputs|expansion|bench|bench-providers|bench-expansion|bench-joined [facts|holes]|build|build-inputs]")
