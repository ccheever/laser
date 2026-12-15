import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path

root = Path.cwd()
laser = os.environ["LASER"]
rust = Path(os.environ.get("RUST_TREE", ".")).resolve()
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
work = Path(tempfile.mkdtemp(dir=target, prefix="tracks-"))
src = work / "tracks.lsrk"
evidence = dict(host=platform.platform(), commands=[], rung3=None)

def provenance():
    # The binary can live in a separate compiler checkout or be distributed
    # with a manifest. Never use the revision of the checkout under test.
    binary=Path(shutil.which(laser)).resolve()
    key="K_PIN" if os.environ.get("K_PIN") else "LASER_PIN"
    rev=run("printenv",key).strip() if os.environ.get(key) else run("git","rev-parse","HEAD",cwd=binary.parent).strip()
    assert re.fullmatch(r"[a-f0-9]{8,40}",rev)
    evidence.update(compiler=rev,compiler_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),
                    rustc=run("rustc","--version",cwd=rust).strip(),
                    rust=run("printenv","EXACT3_PIN").strip(),
                    rust_lines=(rust/"layout/grid/src/tracks.rs").read_bytes().count(b"\n"))
    assert evidence["rust_lines"]==int(Path("coverage.csv").read_text().splitlines()[1].split(",")[1])
    print("Toolchain",rev,evidence["rustc"],flush=True)

def compare(name, data):
    (work/Path(name).name).write_text(data)
    if Path(name).read_bytes()!=data.encode():
        raise AssertionError(f"{name} differs from fresh output in {work}")

def run(*args, cwd=root, reject=False, **kwargs):
    args = list(map(str, args))
    cmd = shlex.join(args)
    for path, key in [(work,"WORK"), (root,"GROUP"), (laser,"LASER"), (rust,"RUST_TREE"), (target,"CARGO_TARGET_DIR")]:
        cmd = cmd.replace(str(path), "$" + key)
    evidence["commands"].append(cmd)
    print(cmd, flush=True)
    # Apple's current SDK uses an architecture name that lld 21 cannot parse.
    if sys.platform=="darwin" and args[:2]==[laser,"test"]:
        kwargs["env"]=dict(os.environ,CCC_OVERRIDE_OPTIONS="x-fuse-ld=lld")
        evidence["test_linker"]="Apple ld via CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld"
    p = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE,
                       stderr=subprocess.STDOUT, **kwargs)
    if (p.returncode != 0) != reject:
        (work/"failure.log").write_text(p.stdout)
        print(p.stdout[-3000:], work)
        raise RuntimeError(cmd)
    return p.stdout

def source():
    api=Path("../vendor/layout/api")
    files=[api/"shared.lsrk", api.parent/"unit/types.lsrk", api.parent/"unit/lib.lsrk"]
    files += [api/"core"/(name+".lsrk") for name in ("types","ratio","host","budget")]
    files += [api/"lengths"/(name+".lsrk") for name in ("core_power","percentage","calculation","resolve")]
    files.append(Path("../shared.lsrk"))
    files += list(map(Path,Path("SOURCES").read_text().splitlines()))
    prod="\n".join(f.read_text() for f in files)
    names=re.findall(r"(?m)^(?:pub )?(?:fn|record|sum|const|owner) +(\w+)",prod)
    assert len(set(names))==len(names)
    return prod

def build(prod,session=True):
    src.write_text(prod)
    abi = work/"abi"
    data=json.loads(run(laser,"build",src,"--release","--lean","--emit-abi",abi,
                        "--static-lib",abi/"libtracks.a","--json"))
    assert data["verification_mode"] == "lean4"
    evidence["rung1"]=dict(approved=data["lean_approved"],residual=data["lean_total"]-data["lean_approved"],
                           sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    if session: build_session(prod,abi)
    print(evidence["rung1"], flush=True)
    return abi

def build_session(prod,abi):
    session=work/"session.lsrk"
    session.write_text(prod.replace("@export_abi\n","").replace("pub fn ","fn ")+"\n"+Path("owner.lsrk").read_text())
    owner=json.loads(run(laser,"build",session,"--release","--lean","--owner","GdTrackSession",
                         "--emit-abi",abi,"--static-lib",abi/"libsession.a","--json"))
    assert owner["verification_mode"]=="lean4"
    a=owner["lean_ir"]["approved"]
    evidence.setdefault("rung1",{})["owner"]=dict(approved=a,residual=owner["lean_ir"]["total"]-a,
        sha256=hashlib.sha256(session.read_bytes()).hexdigest())

def abi_replay(abi):
    lib=work/"libgd_tracks.rlib"
    run("rustc","--edition=2021","-O","--crate-type=rlib","--crate-name=gd_tracks",abi/"tracks.rs",
        "-Lnative="+str(abi),"-lstatic=tracks","-o",lib,cwd=rust)
    run("rustc","--edition=2021","-O",root/"oracle/abi.rs","--extern=gd_tracks="+str(lib),"-o",work/"probe",cwd=rust)
    return int(run(work/"probe").strip())

def session_replay(abi):
    run("rustc","--edition=2021",root/"oracle/session.rs","-Lnative="+str(abi),"-lstatic=session",
        "-o",work/"session-probe",env=dict(os.environ,GD_SESSION=str(abi/"session.rs")))
    return int(run(work/"session-probe").strip())

def capture():
    dst=work/"overlay"
    if not dst.exists():
        from instrument import expose
        shutil.copytree(rust,dst,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
        expose(dst)
    path=dst/"layout/grid/src/tracks.rs"
    text=path.read_text()
    from instrument import instrument, hooks
    text=hooks(instrument(text))
    path.write_text(text+"\n"+"\n".join(Path("oracle",f+".rs").read_text() for f in ("format","trace","extra")))
    log=run("cargo","test","--offline","--locked","-p","exact-layout-grid","--",
            "--include-ignored","--nocapture","--test-threads=1",cwd=dst,env=dict(os.environ,CARGO_TARGET_DIR=str(work/"capture-target")))
    rows=sorted(set(re.findall(r"GD\|([^|\n]+)\|",log)))
    assert all(any(line.startswith(k+" ") for line in rows) for k in ("unit","share","expand","add"))
    print(len(rows),"distinct inputs",flush=True)
    (work/"inputs").write_text("\n".join(rows)+"\n")
    passed=sum(map(int,re.findall(r"test result: ok. (\d+) passed",log)))
    supplemental = re.findall(r"#\[test\]\s+fn (\w+)", Path("oracle/extra.rs").read_text())
    assert supplemental and all(f"tracks::{name} ... " in log for name in supplemental)
    evidence["harvest"]=dict(distinct=len(rows),passed=passed,stock=passed-len(supplemental),
                             supplemental=len(supplemental))
    return rows

def rust_flags():
    log=run("cargo","build","--offline","--locked","--release","-p","exact-layout-grid",
            "--message-format=json",cwd=rust)
    libs={}
    for line in log.splitlines():
        if line.startswith("{"):
            for name in json.loads(line).get("filenames",[]):
                if name.endswith(".rlib"):
                    libs[Path(name).stem[3:].split("-")[0]]=Path(name)
    os.environ["TRACKS_RS"]=str(rust/"layout/grid/src/tracks.rs")
    return ["--edition=2021","-O","-Cpanic=abort","-Clto=thin","-Adead_code",
            *["-Ldependency="+str(d) for d in sorted({p.parent for p in libs.values()})],
            *["--extern="+n+"="+str(libs[n]) for n in ("exact_layout","exact_layout_grid")]]

def harvest(rows):
    run("rustc",root/"oracle/harvest.rs",*rust_flags(),"-o",work/"harvest",cwd=rust)
    math=[r for r in rows if r.split()[0] in ("unit","share","expand","add")]
    raw=run(work/"harvest",input="\n".join(math)+"\n")
    raw+="".join(r+"\n" for r in rows if r.split()[0] not in ("unit","share","expand","add"))
    compare("oracle/vectors.tsv",raw)
    return raw.splitlines()

def suite(rows):
    import struct
    for kind,size in [("plan",1),("spread",1),("select",200),("stage",24),("value",48),("track",12)]:
        selected=[r.split()[1:] for r in rows if r.startswith(kind+" ")]
        for i in range(0,len(selected),size):
            data=b"".join(struct.pack("<I",int(v)) for row in selected[i:i+size] for v in row)
            blob="".join(f"\\x{b:02x}" for b in data)
            yield kind,f'pub fn test_gd_{kind}_{i}() -> bool:\n\tfacets fuel\n\treturn gd_check_{kind}(b"{blob}")\n'
    for op,kind in enumerate(("unit","add","share","expand")):
        selected=[r.split()[1:] for r in rows if r.startswith(kind+" ")]
        size=256 if op==0 else 24
        for i in range(0,len(selected),size):
            data=bytearray()
            for row in selected[i:i+size]:
                if op==0:
                    data+=struct.pack("<qi",*map(int,row))
                else:
                    for v in row:
                        data+=struct.pack("<Q",int(v)%(1<<64))
            blob="".join(f"\\x{b:02x}" for b in data)
            call=f'gd_check_unit(b"{blob}")' if op==0 else f'gd_check_math(buf: b"{blob}", op: {op}, stride: {8*len(row)})'
            yield kind,f'pub fn test_gd_{kind}_{i}() -> bool:\n\tfacets fuel\n\treturn {call}\n'

def private_tests():
    return Path("oracle/replay.lsrk").read_text().count("pub fn test_gd_")

def replay(prod,rows):
    from collections import Counter
    counts=Counter(r.split()[0] for r in rows)
    assert set(counts)==set("unit add share expand select stage value track plan spread".split())
    arena=Path("oracle/arena.lsrk").read_text()
    prod+=Path("oracle/replay.lsrk").read_text()+"\n"+arena
    tests=list(suite(rows))
    file=work/"replay.lsrk"
    file.write_text(prod+"\n"+"\n".join(t for _,t in tests))
    data=json.loads(run(laser,"test",file,"--json"))
    assert set(data["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    assert data["ok"] and data["passed"]==len(tests)+private_tests()+arena.count("pub fn test_gd_")
    print(data,flush=True)
    rejected=[]
    for line in Path("oracle/mutations.tsv").read_text().splitlines():
        name,old,new=line.split("\t")
        new=new.replace(r"\n","\n").replace(r"\t","\t")
        print("Mutating",name,flush=True)
        assert prod.count(old)==1,old
        # The large allocation vectors run in the complete suite above.
        # Repeat each one with its capacity fault, just as the generated
        # batches below are selected by the operation being changed.
        mutant=prod.replace(old,new)
        for case,fault in [("large_scan","spread.capacity"),("html_plan","plan.limit")]:
            if name!=fault:
                mutant=mutant.replace(f"pub fn test_gd_{case}()", f"fn gd_{case}()")
        file.write_text(mutant+"\n"+"\n".join(t for k,t in tests if k==name.split(".")[0]))
        failure=json.loads(run(laser,"test",file,"--json",reject=True))
        assert failure["failed"]>0
        rejected.append(name)
    evidence["rung2"]=dict(tests=data["passed"],arms=data["arms"],vectors=len(rows),by_operation=dict(counts),rejected=rejected,
        sha256=hashlib.sha256(Path("oracle/vectors.tsv").read_bytes()).hexdigest())

if __name__=="__main__":
    prod=source()
    abi=build(prod)
    if sys.argv[1:]==["build"]:
        print(abi)
        sys.exit()
    if not os.environ.get("RUST_TREE"):
        raise SystemExit("Set RUST_TREE to the Exact3 reference checkout")
    provenance()
    if sys.argv[1:]==["bench"]:
        from bench import benchmark
        benchmark(run,root,rust,work,abi,rust_flags(),evidence)
        sys.exit()
    if sys.argv[1:]:
        raise SystemExit("./check.sh [build|bench]")
    evidence["abi_guards"]=abi_replay(abi)
    evidence["owner_traces"]=session_replay(abi)
    from edges import edges, skip_faults
    reference=edges(run,rust,work,None)
    rows=harvest(capture())
    evidence["audit_edges"]=edges(run,rust,work,abi)
    assert evidence["audit_edges"]==reference
    evidence["skipped_calls_refused"]=skip_faults(run,work)
    from wasm import wasm
    evidence["wasm"]=wasm(run,laser,work,prod,list(suite(rows)),private_tests())
    replay(prod,rows)
    from integration import integrate
    evidence["rung3"]=integrate(run,rust,work,abi)
    assert evidence["harvest"]["stock"]==evidence["rung3"]["exact-layout-grid"]["passed"]
    from extra_checks import mixed
    evidence["additional_ignored_block"]=mixed(run,rust,work)
    print("Results",work,flush=True)
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
