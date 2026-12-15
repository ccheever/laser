import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path

root = Path.cwd()
laser = os.environ["LASER"]
rust = Path(os.environ.get("RUST_TREE", ".")).resolve()
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
work = Path(tempfile.mkdtemp(dir=target, prefix="tracks-"))
src = work / "tracks.lsrk"
evidence = dict(rust="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
                compiler="dc92ac9bdf9c69cb80b57c2959c232341494323a",
                host=platform.platform(), commands=[], rung3=None)

def run(*args, cwd=root, reject=False, **kwargs):
    args = list(map(str, args))
    cmd = shlex.join(args).replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR")
    for path, key in [(work,"WORK"), (root,"GROUP"), (laser,"LASER"), (rust,"RUST_TREE"), (target,"CARGO_TARGET_DIR")]:
        cmd = cmd.replace(str(path), "$" + key)
    evidence["commands"].append(cmd)
    print(cmd, flush=True)
    p = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE,
                       stderr=subprocess.STDOUT, **kwargs)
    if (p.returncode != 0) != reject:
        (work/"failure.log").write_text(p.stdout)
        print(p.stdout[-3000:], work)
        raise RuntimeError(cmd)
    return p.stdout

def source():
    api=Path("../vendor/layout/api")
    files=[api/"shared.lsrk", Path("../vendor/layout/unit/lib.lsrk")]
    files += [api/"core"/(name+".lsrk") for name in ("types","ratio","host","budget")]
    files += [Path("vendor/layout/api/lengths/percentage.lsrk"), Path("../shared.lsrk")]
    files += list(map(Path,Path("SOURCES").read_text().splitlines()))
    return "\n".join(f.read_text() for f in files)

def build(prod):
    src.write_text(prod)
    abi = work/"abi"
    if shutil.which("llvm-ar"):
        (work/"ar").symlink_to(shutil.which("llvm-ar"))
        os.environ["PATH"]=str(work)+os.pathsep+os.environ["PATH"]
    data=json.loads(run(laser,"build",src,"--release","--lean","--emit-abi",abi,
                        "--static-lib",abi/"libtracks.a","--json"))
    assert data["verification_mode"] == "lean4"
    evidence["rung1"]=dict(approved=data["lean_approved"],residual=data["lean_total"]-data["lean_approved"],
                           sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    print(evidence["rung1"], flush=True)
    return abi

def capture():
    dst=work/"overlay"
    shutil.copytree(rust,dst,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    path=dst/"layout/grid/src/tracks.rs"
    text=path.read_text()
    from instrument import instrument, hooks, expose
    expose(dst)
    text=hooks(instrument(text))
    path.write_text(text+"\n"+"\n".join(Path("oracle",f+".rs").read_text() for f in ("format","trace","extra")))
    log=run("cargo","test","--offline","--locked","-p","exact-layout-grid","--",
            "--include-ignored","--nocapture","--test-threads=1",cwd=dst,env=dict(os.environ,CARGO_TARGET_DIR=str(work/"capture-target")))
    rows=sorted(set(re.findall(r"GD\|([^|\n]+)\|",log)))
    assert all(any(line.startswith(k+" ") for line in rows) for k in ("unit","share","expand","add"))
    print(len(rows),"distinct inputs",flush=True)
    (work/"inputs").write_text("\n".join(rows)+"\n")
    evidence["harvest"]=dict(distinct=len(rows),passed=sum(map(int,re.findall(r"test result: ok. (\d+) passed",log))))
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
    return ["--edition=2021","-O","-Cpanic=abort","-Adead_code",
            *["-Ldependency="+str(d) for d in sorted({p.parent for p in libs.values()})],
            *["--extern="+n+"="+str(libs[n]) for n in ("exact_layout","exact_layout_grid")]]

def harvest(rows):
    run("rustc",root/"oracle/harvest.rs",*rust_flags(),"-o",work/"harvest",cwd=rust)
    math=[r for r in rows if r.split()[0] in ("unit","share","expand","add")]
    raw=run(work/"harvest",input="\n".join(math)+"\n")
    raw+="".join(r+"\n" for r in rows if r.split()[0] not in ("unit","share","expand","add"))
    Path("oracle/vectors.tsv").write_text(raw)
    return raw.splitlines()

def suite(rows):
    import struct
    for kind,size in [("select",200),("stage",24),("value",48),("track",12)]:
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

def replay(prod,rows):
    prod+=Path("oracle/replay.lsrk").read_text()
    tests=list(suite(rows))
    file=work/"replay.lsrk"
    file.write_text(prod+"\n"+"\n".join(t for _,t in tests))
    data=json.loads(run(laser,"test",file,"--json"))
    assert data["ok"] and data["passed"]==len(tests)
    print(data,flush=True)
    rejected=[]
    for line in Path("oracle/mutations.tsv").read_text().splitlines():
        name,old,new=line.split("\t")
        assert prod.count(old)==1,old
        file.write_text(prod.replace(old,new)+"\n"+"\n".join(t for k,t in tests if k==name.split(".")[0]))
        failure=json.loads(run(laser,"test",file,"--json",reject=True))
        assert failure["failed"]>0
        rejected.append(name)
    evidence["rung2"]=dict(tests=len(tests),arms=data["arms"],vectors=len(rows),rejected=rejected)

if __name__=="__main__":
    prod=source()
    abi=build(prod)
    if sys.argv[1:]==["build"]:
        print(abi)
        sys.exit()
    rows=harvest(capture())
    replay(prod,rows)
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
