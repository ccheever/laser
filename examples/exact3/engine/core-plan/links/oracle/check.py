"""Rebuild in scratch. Comparisons always use the committed answers."""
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
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
target.mkdir(parents=True, exist_ok=True)
work = Path(tempfile.mkdtemp(prefix="cp_links_", dir=target))
os.environ["TMPDIR"] = str(work)
laser = Path(os.environ["LASER"]).resolve()
rust = Path(os.environ.get("RUST_TREE", ".")).resolve()
cargo = ["--offline", "--locked", "--config", 'profile.dev.package."*".opt-level=0']
rungs = {str(i): [] for i in range(1, 4)}
evidence = dict(host=platform.platform(), rungs=rungs)
types = Path(os.environ.get("CP_TYPES","../types.lsrk")).resolve()


def run(n, *args, cwd=work, refusal=False, extra_env=None, **meta):
    cmd = list(map(str, args))
    env=os.environ.copy()
    if extra_env: env.update(extra_env)
    if cmd[:2]==[str(laser),"test"] and platform.system()=="Darwin":
        # The system SDK includes arm64e.x1, unknown to lld 21.
        env["CCC_OVERRIDE_OPTIONS"]="x-fuse-ld=lld"
    result = subprocess.run(cmd, cwd=cwd, text=True, capture_output=True, env=env)
    # Dependency paths are Cargo artifacts. Keep enough detail to rerun
    # without filling the evidence with machine-specific build hashes.
    if cmd[0]=="rustc" and "--extern" in cmd:
        label="rustc --edition=2024 $CARGO_EXTERNS $CARGO_DEPENDENCIES "+shlex.join(cmd[cmd.index("-o")-1:])
        if "--test" in cmd:
            label=shlex.join(cmd[:cmd.index("--extern")])+" $CARGO_EXTERNS $CARGO_DEPENDENCIES "+shlex.join(cmd[cmd.index("-o")-1:])
        if cmd[-1]=="generated":
            label="rustc --edition=2024 $CARGO_EXTERNS $CARGO_DEPENDENCIES -O -Lnative=abi -lstatic=links generated.rs -o generated"
    else:
        label = shlex.join(cmd)
    for path, name in [(laser,"LASER"),(work,"BUILD"),(target,"CARGO_TARGET_DIR"),(root,"GROUP"),(rust,"RUST_TREE")]:
        label = label.replace(str(path), "$"+name)
    entry = dict(command=label, exit=result.returncode, **meta)
    if cwd!=work:
        entry["cwd"]="$RUST_TREE" if cwd==rust else "$BUILD/overlay"
    if n:
        rungs[str(n)].append(entry)
    log = result.stdout + result.stderr
    lean = re.search(r'(\d+)/(\d+) (?:sites Lean-certified|CheckIr sites approved by Lean)|LEAN (\d+)/(\d+)',log)
    if lean:
        a,b = [int(x) for x in lean.groups() if x]
        entry.update(approved=a,residual=b-a)
    if cmd[:2]==[str(laser),"test"]:
        try:
            report=json.loads(result.stdout)
        except ValueError:
            raise RuntimeError(label+" invalid test report\n"+log[-1600:])
        entries=report.get("entries",[])
        if (report.get("test_report_version")!=2 or report["entry_errors"] or
            [row["path"] for row in entries]!=[cmd[2]] or entries[0]["status"]!="complete"):
            raise RuntimeError(label+" incomplete test run\n"+log[-1600:])
        tests=entries[0]["tests"]
        passed=sum(t["status"]=="passed" for t in tests)
        failed=[t["name"] for t in tests if t["status"]=="failed"]
        if (not tests or passed+len(failed)!=len(tests) or report["fuel_exhausted"] or
            passed!=report["passed"] or len(failed)!=report["failed"]):
            raise RuntimeError(label+" inconsistent test report\n"+log[-1600:])
        entry.update(passed=passed,tests=len(tests),arms=report["arms"])
        if refusal:
            if result.returncode==1 and not report["ok"] and failed:
                entry.update(refused=True,failed_tests=failed)
                return
            raise RuntimeError(label+" mutation escaped\n"+log[-800:])
        if result.returncode or not report["ok"] or failed:
            raise RuntimeError(label+" test failures "+str(failed)+"\n"+log[-800:])
    if result.returncode:
        entry["diagnostic"]=log[-2000:].replace(str(work),"$BUILD").replace(str(rust),"$RUST_TREE")
        raise RuntimeError(label+"\n"+log[-2400:])
    if lean or 'passed' in entry:
        print(entry,flush=True)
    return result.stdout


def public():
    build = run(2,"cargo","build",*cargo,"-p","exact-core-plan","--message-format=json",cwd=rust)
    libs = [Path(f) for line in build.splitlines() for f in json.loads(line).get("filenames",[])
            if f.endswith((".rlib",".so",".dylib"))]
    extern=[]
    for name in ("exact_core_plan","exact_core","exact_plan","libm"):
        lib, = [p for p in libs if p.name.startswith(f"lib{name}-") or p.name==f"lib{name}.rlib"]
        extern.extend(["--extern",f"{name}={lib}"])
    args=["rustc","--edition=2024",*extern,*sorted({f"-Ldependency={p.parent}" for p in libs})]
    libraries=[s.split("=")[0] for s in extern[1::2]]
    run(2,*args,root/"oracle/public.rs","-o","public",libraries=libraries)
    src=(rust/"engine/core-plan/src/columns.rs").read_text()
    parser=src[src.index("fn parse_view_box("):src.index("/// The journal line")]
    (work/"generated.rs").write_text((root/"oracle/generated.rs").read_text()+"\n"+parser)
    run(2,*args,"-O","-Lnative=abi","-lstatic=links","generated.rs","-o","generated",libraries=libraries)
    counts=run(2,"./generated",generator_seed="0x16c0de").split()
    total,parsed,removed,refused,bad,ordinals,overflow=map(int,counts)
    assert ordinals==1<<16
    assert total>=1000000 and 0<parsed<total and 0<removed<total and refused==total and bad>=1000000 and overflow>total
    rungs["2"][-1].update(view_boxes=total,published=total,valid_boxes=parsed,keys=total,
                           removed=removed,states=total,truncated=refused,bad_tags=bad,ordinals=ordinals,overflow_refusals=overflow)
    print("generated",counts,flush=True)
    return run(2,"./public")


from replay import replay
from source import implementation

def identify():
    return dict(compiler=os.environ.get("K_PIN") or os.environ["LASER_PIN"],
                compiler_sha256=hashlib.sha256(laser.read_bytes()).hexdigest(),
                rustc=run(0,"rustc","--version").strip(),exact3=os.environ["EXACT3_PIN"],
                host=platform.platform())

def build(source):
    (work/"production.lsrk").write_text(source)
    run(1,laser,"build","production.lsrk","--release","--lean","--emit-abi","abi","--static-lib","abi/liblinks.a")

def suite(group="all",seed=None):
    data=Path("oracle/vectors.tsv").read_text()
    src=implementation(types,group)
    if seed:
        old,new=seed
        assert src.count(old)==1,old
        src=src.replace(old,new)
    test=replay(data,group)
    (work/"suite.lsrk").write_text(src+test)
    details={"mutation":seed} if seed else {"vectors":len(data.splitlines())} if group=="all" else {}
    run(2,laser,"test","suite.lsrk","--json",refusal=bool(seed),group=group,**details)
    return test

def main():
    args=sys.argv[1:]
    base=Path(os.environ.get("CP_BASE_DIR",types.parents[2]/"base")).resolve()
    snapshots=subprocess.check_output([sys.executable,"-B",str(base/"refresh.py"),"vendor/base"],text=True)
    snapshots=snapshots.replace(str(root)+os.sep,"")
    print(snapshots,flush=True,end="")
    evidence["base_snapshots"]=dict(line.split("\t") for line in snapshots.splitlines() if "\t" in line)
    import holders
    context=sys.modules[__name__]
    if args[:1]==["replay"]:
        if args[1:]!=["plan_store"]: suite(*args[1:])
        if args[1:] in ([],["plan_store"]): holders.replay(context,False)
        return
    source=implementation(types)
    build(source)
    holders.build(context)
    if args==["build"]: return
    pins=identify()
    if pins["rustc"].split()[1]!="1.100.1":
        raise RuntimeError("use the toolchain pinned in rust-toolchain.toml")
    if args==["bench"]:
        from bench import measure
        return measure(run,rust,work,pins)
    evidence.update(pins)
    if platform.system()=="Darwin":
        evidence["darwin_native_linker"]="CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld"
    evidence["schema_sha256"]=hashlib.sha256(types.read_bytes()).hexdigest()
    holders.replay(context,True)
    from gates import check
    check(args,source,sys.modules[__name__])

if __name__=="__main__":
    try:
        main()
    except (Exception,SystemExit) as exc:
        evidence["failure"]=str(exc).replace(str(work),"$BUILD").replace(str(rust),"$RUST_TREE")[-2000:]
        print("Check logs retained in",work,flush=True)
        raise
    finally:
        if sys.argv[1:2]==["replay"]:
            shutil.rmtree(work)
        elif sys.argv[1:] in ([],["differential"]):
            Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
