import gzip, collections, hashlib, json, os, platform, re, shlex, shutil, struct, subprocess, sys
from pathlib import Path

root=Path.cwd()
rust=Path(os.environ.get("RUST_TREE",".")).resolve()
target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
work=target/"gd-geometry"
work.mkdir(exist_ok=True)
laser=os.environ["LASER"]
e=dict(rust="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
       compiler="dc92ac9bdf9c69cb80b57c2959c232341494323a",
       host=platform.platform(),commands=[],passed=False)
if shutil.which("llvm-ar"):
    ar=work/"ar"
    if not ar.exists(): ar.symlink_to(shutil.which("llvm-ar"))
    os.environ["PATH"]=str(work)+os.pathsep+os.environ["PATH"]

def run(*args,cwd=root,env=None):
    cmd=shlex.join(list(map(str,args))).replace(laser,"$LASER").replace(str(work),"$WORK").replace(str(root),"$GROUP")
    cmd=cmd.replace(str(target),"$CARGO_TARGET_DIR").replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR")
    if rust!=root: cmd=cmd.replace(str(rust),"$RUST_TREE")
    if cwd!=root:
        cmd="(cd "+("$RUST_TREE" if cwd==rust else "$WORK/"+cwd.name)+" && "+cmd+")"
    e["commands"].append(cmd)
    print(cmd,flush=True)
    p=subprocess.run(args,cwd=cwd,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/"last.log").write_text(p.stdout)
    if p.returncode:
        print(p.stdout[-4000:])
        raise RuntimeError(cmd)
    return p.stdout

def source():
    vendor=Path("../vendor/layout")
    files=[vendor/"api/shared.lsrk",vendor/"unit/lib.lsrk"]
    files.extend(vendor/("api/core/"+n+".lsrk") for n in ("types","ratio","host","budget"))
    files.append(Path("vendor/layout/api/lengths/percentage.lsrk"))
    files.extend([Path("../shared.lsrk"),*map(Path,Path("SOURCES").read_text().split()),Path("oracle/codec.lsrk"),Path("oracle/entry.lsrk")])
    text="\n".join(f.read_text() for f in files)
    names=re.findall(r"(?m)^(?:pub )?(?:fn|record|sum|const|owner) +(\w+)",text)
    assert len(names)==len(set(names))
    return text

def build():
    src=work/"geometry.lsrk"
    src.write_text(source())
    e["rung1"]={"sha256":hashlib.sha256(src.read_bytes()).hexdigest()}
    for arch in ["native64","wasm32"]:
        flags=["--emit-abi",work,"--static-lib",work/"libgd.a"] if arch=="native64" else ["-o",work/"geometry.wasm"]
        info=json.loads(run(laser,"build",src,"--target="+arch,"--release","--lean",*flags,"--json"))
        assert info["verification_mode"]=="lean4"
        e["rung1"][arch]=dict(approved=info["lean_approved"],residual=info["lean_total"]-info["lean_approved"])
    print(e["rung1"],flush=True)

def overlay(capture):
    dst=work/("capture" if capture else "overlay")
    if dst.exists(): shutil.rmtree(dst)
    shutil.copytree(rust,dst,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    from api import access
    access(dst)
    grid=dst/"layout/grid"
    src=grid/"src"
    for f in Path("oracle/adapter").glob("*.rs"):
        if capture and f.name in ("style.rs","geometry.rs"):
            (src/f.name).rename(src/("ref_"+f.name))
        shutil.copy(f,src)
    with (src/"lib.rs").open("a") as out:
        print("\nmod wire;",file=out)
        if capture:
            print("mod ref_style; mod ref_geometry; mod capture; #[cfg(test)] mod fixtures;",file=out)
            with (src/"ref_geometry.rs").open("a") as f: print("\n"+Path("oracle/access.rs").read_text(),file=f)
            for name in ("capture.rs","fixtures.rs"): shutil.copy(Path("oracle")/name,src)
    if not capture:
        from integration import bind
        bind(dst,work)
    for crate in ("layout/grid","layout/block"):
        for path in (rust/crate/"tests").rglob("*.rs"):
            assert path.read_bytes()==(dst/path.relative_to(rust)).read_bytes()
    return dst

def cargo(dst,crate,capture=False):
    env=os.environ.copy()
    env["RUSTFLAGS"]=env.get("RUSTFLAGS","")+" --check-cfg=cfg(gd_capture)"
    if capture:
        env["RUSTFLAGS"]+=" --cfg gd_capture"
        env["GD_TRACE"]=str(work/"trace")
    args=["--","--test-threads=1"]
    if crate=="grid": args.append("--include-ignored")
    log=run("cargo","test","--offline","--locked","-p","exact-layout-"+crate,*args,cwd=dst,env=env)
    (work/(dst.name+"-"+crate+".log")).write_text(log)
    cases=re.findall(r"test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored",log)
    passed,failed,ignored=map(sum,zip(*(map(int,x) for x in cases)))
    assert passed and not failed and (crate!="grid" or not ignored)
    print(crate,passed,"passed",ignored,"ignored",flush=True)
    if crate=="block":
        assert "named_grid_lines::editing_a_named_placement_matches_fresh_and_numeric_placement ... ok" in log
    return dict(passed=passed,failed=failed,ignored=ignored)

def harvest():
    trace=work/"trace"
    trace.unlink(missing_ok=True)
    e["capture"]=cargo(overlay(True),"grid",True)
    data=trace.read_bytes()
    groups=collections.defaultdict(set)
    pos=0
    while pos<len(data):
        n,m,tag=struct.unpack_from("<III",data,pos)
        end=pos+8+4*(n+m)
        assert n<=4096 and m<=48 and end<=len(data),(n,m,tag)
        groups[tag].add(data[pos:end])
        pos=end
    groups={tag:sorted(groups[tag]) for tag in sorted(groups)}
    data=b"".join(row for rows in groups.values() for row in rows)
    path=Path("oracle/vectors.bin.gz")
    if "refresh" in sys.argv: path.write_bytes(gzip.compress(data,mtime=0))
    assert gzip.decompress(path.read_bytes())==data
    (work/"vectors.bin").write_bytes(data)
    print({k:len(v) for k,v in groups.items()},flush=True)
    return groups

def tests(groups):
    text=Path("oracle/replay.lsrk").read_text()
    count=0
    for tag,rows in groups.items():
        for i in range(0,len(rows),20):
            literal="".join(f"\\x{x:02x}" for x in b"".join(rows[i:i+20]))
            text+=f'\npub fn test_gd_call_{tag}_{i}() -> u32:\n\treturn gd_geometry_replay(b"{literal}")\n'
            count+=1
    return text,count

def replay(groups):
    path=work/"replay.lsrk"
    code,count=tests(groups)
    path.write_text(source()+code)
    result=json.loads(run(laser,"test",path,"--json"))
    assert result["ok"] and result["passed"]==count and set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    wasm=run("node","oracle/wasm.mjs",work/"geometry.wasm",work/"vectors.bin")
    total=sum(map(len,groups.values()))
    assert f"count: {total}," in wasm
    e["rung2"]=dict(tests=count,arms=result["arms"],vectors=total,wasm=total,
                    by_operation={k:len(v) for k,v in groups.items()},
                    sha256=hashlib.sha256((work/"vectors.bin").read_bytes()).hexdigest())
    print(e["rung2"],flush=True)

def main():
    if sys.argv[1:] not in ([],["build"],["bench"],["refresh"]):
        raise SystemExit("usage: ./check.sh [build|bench|refresh]")
    build()
    if "build" in sys.argv: return
    if "bench" in sys.argv:
        from bench import benchmark
        return benchmark(run,root,rust,work,e)
    e["reference"]=cargo(rust,"grid")
    groups=harvest()
    replay(groups)
    import mutants
    e["rung2"]["refused"]=mutants.check(run,laser,work,source)
    dst=overlay(False)
    e["rung3"]={c:cargo(dst,c) for c in ("grid","block")}
    assert e["rung3"]["grid"]==e["reference"]
    e["bypassed"]=["layout/grid/src/style.rs","layout/grid/src/geometry.rs"]
    e["passed"]=True
    Path("evidence.json").write_text(json.dumps(e,indent=2)+"\n")
if __name__=="__main__": main()
