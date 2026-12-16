"""Run from the group root. The replay and production builds need no Rust tree."""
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
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
target.mkdir(parents=True, exist_ok=True)
work = Path(tempfile.mkdtemp(prefix="cp_styles_", dir=target))
os.environ["TMPDIR"] = str(work)
laser = os.environ["LASER"]
rust = Path(os.environ.get("RUST_TREE", ".")).resolve()
mode = sys.argv[1] if len(sys.argv)>1 else "differential"
report = dict(host=platform.platform(), rungs={"1":[], "2":[], "3":[]})


def clean(s):
    for p, label in [(work,"BUILD"),(root,"GROUP"),(laser,"LASER"),(target,"CARGO_TARGET_DIR"),(rust,"RUST_TREE")]:
        s=s.replace(str(p),"$"+label)
    return s


def run(rung, *args, cwd=work, reject=False):
    cmd=list(map(str,args))
    env=os.environ.copy()
    if cmd[:2]==[laser,"test"] and platform.system()=="Darwin":
        env["CCC_OVERRIDE_OPTIONS"]="x-fuse-ld=lld"
    result=subprocess.run(cmd,cwd=cwd,env=env,capture_output=True,text=True)
    label=clean(shlex.join(cmd))
    if cmd[0]=="rustc" and "--extern" in cmd:
        label="rustc --edition=2024 -O -Cpanic=abort $EXTERNS $SEARCH "+clean(shlex.join(cmd[cmd.index("-o")-1:]))
    entry=dict(command=label,exit=result.returncode)
    if rung: report["rungs"][str(rung)].append(entry)
    log=result.stdout+result.stderr
    if result.returncode!=int(reject):
        raise RuntimeError(label+"\n"+clean(log[-2200:]))
    lean=re.search(r"(\d+)/(\d+) (?:sites Lean-certified|CheckIr sites approved by Lean)|LEAN (\d+)/(\d+)",log)
    if lean:
        a,b=[int(x) for x in lean.groups() if x]
        entry.update(approved=a,residual=b-a)
    if cmd[:2]==[laser,"test"]:
        data=json.loads(result.stdout)
        assert data["ok"]== (not reject) and not data["entry_errors"],data
        assert [(e["path"],e["status"]) for e in data["entries"]]==[("suite.lsrk","complete")], data
        assert data["passed"]+data["failed"]>0 and bool(data["failed"])==reject,data
        entry.update(passed=data["passed"],failed=data["failed"])
    if rung: print(entry,flush=True)
    return result.stdout


def implementation():
    from providers import validate
    validate()
    src=Path("vendor/base/text.lsrk").read_text()
    text=src[src.index("pub fn base_scalar("):src.index("// Case data")]
    text+="".join(l+"\n" for l in src.splitlines() if l.startswith(("const BASE_FLAGS:", "const BASE_PAGES:")))
    text+=src[src.index("fn base_flags("):src.index("@export_abi\npub fn base_alphabetic(")]
    text+=src[src.index("@export_abi\npub fn base_whitespace("):src.index("@export_abi\npub fn base_control(")]
    for p in ["vendor/base/fields.lsrk","vendor/base/number.lsrk","vendor/providers.lsrk","vendor/num/records.lsrk","vendor/bound_types.lsrk","vendor/bound.lsrk"]:
        text+="\n"+re.sub(r"^from .*\n","",Path(p).read_text(),flags=re.M)
    for file in Path("join.txt").read_text().splitlines():
        if file=="vendor/num/selected.lsrk":
            text+="\n"+Path("vendor/num/decimal.lsrk").read_text()+"\n"+Path("vendor/num/lib.lsrk").read_text()+"\n"
        else:
            text+="\n"+re.sub(r"^from .*\n","",Path(file).read_text(),flags=re.M)+"\n"
    if mode in ("integration","adapter"):
        text+="\n"+Path("oracle/adapter/request.lsrk").read_text()
    return text


def rustc():
    build=run(2,"cargo","build","--locked","--offline","--release","-p","exact-core-plan","--message-format=json",cwd=rust)
    libs=[Path(f) for l in build.splitlines() for f in json.loads(l).get("filenames",[]) if json.loads(l)["profile"]["opt_level"]!="0" if f.endswith((".rlib",".so",".dylib"))]
    search=[Path(f).parent for l in build.splitlines() for f in json.loads(l).get("filenames",[])]
    args=["rustc","--edition=2024","-O","-Cpanic=abort"]
    for name in ["exact_plan","exact_core_plan","exact_core","exact_num","exact_schema"]:
        lib,=[p for p in libs if p.name.startswith(f"lib{name}-") or p.name==f"lib{name}.rlib"]
        args+=["--extern",f"{name}={lib}"]
    return args+sorted({f"-Ldependency={p}" for p in search})


from replay import replay

def suite(src,tests,seed=None):
    if seed:
        old,new=seed
        assert src.count(old)==1,old
        src=src.replace(old,new)
    (work/"suite.lsrk").write_text(src+tests)
    run(2,laser,"test","suite.lsrk","--json",reject=bool(seed))
    if seed: report["rungs"]["2"][-1]["mutation"]=seed


def main():
    if mode not in ("build","replay","harvest","adapter","generated","bench","integration","differential","probes"):
        raise ValueError("unknown mode "+mode)
    src=implementation()
    vectors=Path("oracle/vectors.tsv")
    if mode=="replay":
        tests=replay(vectors.read_text())
        if len(sys.argv)>2:
            group=sys.argv[2]
            if group=="columns":
                name="relink"
                case=tests.split("pub fn test_cp_styles_"+name+"()",1)[1].split("@export_abi",1)[0]
                tests="\n@export_abi\npub fn test_cp_styles_"+name+"()"+case
                src=Path(group+".lsrk").read_text()
        return suite(src,tests)
    base=Path(os.environ.get("CP_BASE_DIR","../../../base"))/"snapshot"
    newest=max(p for p in base.iterdir() if p.is_dir() and p.name.isdigit())
    for file in Path("vendor/base").glob("*.lsrk"):
        assert file.read_bytes()==(newest/file.name).read_bytes(),file
        print(file,newest.name)
    report["base"]=newest.name
    version=run(0,laser,"--version")
    report["compiler"]=re.search("git=([0-9a-f]+)",version)[1]
    assert report["compiler"]==os.environ["K_PIN"]
    import hashlib
    report["source_sha256"]=hashlib.sha256(src.encode()).hexdigest()
    (work/"styles.lsrk").write_text(src)
    run(1,laser,"build","styles.lsrk","--release","--lean","--emit-abi","abi","--static-lib","abi/libstyles.a")
    if mode in ("build","adapter"): print(work, flush=True); return
    report.update(rustc=run(0,"rustc","--version").strip(),exact3=os.environ["EXACT3_PIN"])
    assert report["rustc"].split()[1]=="1.100.1"
    if mode=="integration":
        from integration import integrate
        integrate(rust,work,target,report)
        Path("integration.json").write_text(json.dumps(report,indent=2)+"\n")
        print(work)
        sys.exit(0 if report["parity_ok"] else 1)
    args=rustc()
    from reference import reference
    reference(rust,target,work)
    os.environ["CP_ABI"]=str(work/"abi")
    if mode=="probes":
        from adapter.trace import traced
        from hashlib import sha256
        path=work/"abi/styles.rs"
        path.write_text(traced(path.read_text()))
        spec=Path("oracle/adapter/probes.rs").read_text()
        body=(work/"compare.rs").read_text().split("fn main()")[0]
        body=body.replace("fn format_number(","pub fn format_number(")
        (work/"probes.rs").write_text(body+spec)
        run(2,*args,"-Lnative=abi","-lstatic=styles","probes.rs","-o","probes")
        checks={}
        for name in re.findall(r'^        "(cp_\w+)" =>',spec,re.M):
            run(2,"./probes",name)
            r=subprocess.run(["./probes",name],env=dict(os.environ,CP_STYLES_BYPASS=name),cwd=work,capture_output=True,text=True)
            checks[name]=dict(exit=r.returncode,refused=r.returncode==7 and "ContractViolation" in r.stderr)
            assert checks[name]["refused"],(name,r.stderr)
        assert checks
        report.update(direct_controls=checks,probe_sha256=sha256(spec.encode()).hexdigest())
        Path("probes.json").write_text(json.dumps(report,indent=2)+"\n")
        return
    if mode!="harvest":
        run(2,*args,"-Lnative=abi","-lstatic=styles","compare.rs","-o","compare")
    if mode=="bench":
        from bench import bench
        return bench(work, report)
    run(2,*args,"reference.rs","-o","reference")
    data=run(2,"./reference")
    if mode=="harvest":
        vectors.write_text(data)
        return
    cases,hits,more=map(int,run(2,"./compare","compare").split())
    assert cases>=1000000 and 0<hits<cases
    report["generated"]=dict(colour=cases,accepted=hits)
    assert more>=1000000
    report["generated"].update({k:more for k in ["literal","scalar","math","axes","percent","href","detent","stack","invalid_utf8"]})
    if mode=="generated":
        print(report["generated"])
        return
    assert data==vectors.read_text(),"Rust answers changed"
    report["vectors"]=len(data.splitlines())
    tests=replay(data)
    report["tests_sha256"]=hashlib.sha256(tests.encode()).hexdigest()
    suite(src,tests)
    run(1,laser,"build","suite.lsrk","--release","--lean","--target=wasm32","-o","suite.wasm")
    report["wasm"]=int(run(2,"node",root/"oracle/wasm.js"))
    assert report["wasm"]==report["rungs"]["2"][-2]["passed"]
    for seed in Path("oracle/seeds.tsv").read_text().splitlines():
        suite(src,tests,seed.split("\t"))

try:
    main()
except Exception as exc:
    report["failure"]=clean(str(exc))[-1800:]
    print(work,flush=True)
    raise
else:
    if mode=="replay": shutil.rmtree(work)
finally:
    if mode=="adapter": (work/"build.json").write_text(json.dumps(report,indent=2)+"\n")
    if mode=="differential":
        Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
