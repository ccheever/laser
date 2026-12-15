import tempfile, gzip, collections, hashlib, json, os, platform, re, shlex, shutil, struct, subprocess, sys
from pathlib import Path

root=Path.cwd()
rust=Path(os.environ.get("RUST_TREE",".")).resolve()
target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
results=Path(os.environ.get("GD_RESULTS",target/"geometry-results"))
work=Path(tempfile.mkdtemp(prefix="gd-geometry-",dir=target))
laser=os.environ["LASER"]
e=dict(host=platform.platform(),commands=[],passed=False)
if shutil.which("llvm-ar"):
    ar=work/"ar"
    if not ar.exists(): ar.symlink_to(shutil.which("llvm-ar"))
    os.environ["PATH"]=str(work)+os.pathsep+os.environ["PATH"]

def run(*args,cwd=root,env=None,reject=False):
    cmd=shlex.join(list(map(str,args))).replace(laser,"$LASER").replace(str(work),"$WORK").replace(str(root),"$GROUP")
    cmd=cmd.replace(str(target),"$CARGO_TARGET_DIR").replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR")
    if rust!=root: cmd=cmd.replace(str(rust),"$RUST_TREE")
    if env and 'GD_SKIP' in env:
        cmd="GD_SKIP="+env["GD_SKIP"]+" GD_VECTORS=$WORK/vectors.bin "+cmd
    if cwd!=root:
        cmd="(cd "+("$RUST_TREE" if cwd==rust else "$WORK/"+cwd.name)+" && "+cmd+")"
    e["commands"].append(cmd)
    print(cmd,flush=True)
    p=subprocess.run(args,cwd=cwd,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/"last.log").write_text(p.stdout)
    if (p.returncode!=0)!=reject:
        print(p.stdout[-4000:])
        raise RuntimeError(cmd)
    return p.stdout

def source():
    grid=Path(os.environ.get("GD_GRID",".."))
    vendor=grid/"vendor/layout"
    files=[vendor/"api/shared.lsrk",vendor/"unit/types.lsrk",vendor/"unit/lib.lsrk"]
    files.extend(vendor/("api/core/"+n+".lsrk") for n in ("types","ratio","host","budget"))
    files.extend(vendor/("api/lengths/"+n+".lsrk") for n in ("core_power","percentage","calculation","resolve","style_forms"))
    files.append(vendor/"api/views/scroll.lsrk")
    files.extend([grid/"shared.lsrk",*map(Path,Path("SOURCES").read_text().split()),Path("oracle/full/codec.lsrk"),Path("oracle/full/entry.lsrk"),Path("oracle/full/guards.lsrk")])
    text="\n".join(re.sub(r'(?m)^from "[^"]+" import [^\n]+$', "",f.read_text()) for f in files)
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
    for f in Path("oracle/full/adapter").glob("*.rs"):
        if capture and f.name in ("style.rs","geometry.rs"):
            (src/f.name).rename(src/("ref_"+f.name))
        shutil.copy(f,src)
    with (src/"lib.rs").open("a") as out:
        print("\nmod wire;",file=out)
        if capture:
            print("mod ref_style; mod ref_geometry; mod capture; #[cfg(test)] mod fixtures;",file=out)
            with (src/"ref_geometry.rs").open("a") as f: print("\n"+Path("oracle/full/access.rs").read_text(),file=f)
            for name in ("capture.rs","fixtures.rs"): shutil.copy(Path("oracle/full")/name,src)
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
    artifacts=work/("capture-target" if capture else "reference-target" if dst==rust else "integrated-target")
    log=run("cargo","test","--offline","--locked","--target-dir",artifacts,"-p","exact-layout-"+crate,*args,cwd=dst,env=env)
    (work/(dst.name+"-"+crate+".log")).write_text(log)
    cases=re.findall(r"test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored",log)
    passed,failed,ignored=map(sum,zip(*(map(int,x) for x in cases)))
    assert passed and not failed and (crate!="grid" or not ignored)
    print(crate,passed,"passed",ignored,"ignored",flush=True)
    if capture:
        for name in re.findall(r'#\[test\]\s*fn (gd_\w+)\(',Path("oracle/full/fixtures.rs").read_text()):
            assert f"test fixtures::{name} ... ok" in log,name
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
    # The stock Cargo tests use checked subtraction. Also drive the release
    # arm of the same ABI with the optimized Rust helper's point results.
    # suite.py verified every helper row against a fresh Rust run first.
    for row in Path("oracle/vectors.tsv").read_text().splitlines():
        op, *fields = row.split("\t")
        if op != "point_bits":
            continue
        mode, direction, pi, pb, ci, cb, i, b, point = map(int, fields)
        groups[10].add(struct.pack("<5I4i2qIQ", 12, 2, 10, mode, direction,
                                   pi, pb, ci, cb, i, b, 0, point))
    groups={tag:sorted(groups[tag]) for tag in sorted(groups)}
    data=b"".join(row for rows in groups.values() for row in rows)
    path=Path("oracle/full/vectors.bin.gz")
    if "refresh" in sys.argv:
        path=results/path
        path.write_bytes(gzip.compress(data,mtime=0))
    assert gzip.decompress(path.read_bytes())==data
    (work/"vectors.bin").write_bytes(data)
    print({k:len(v) for k,v in groups.items()},flush=True)
    return groups

def tests(groups):
    text=Path("oracle/full/records.lsrk").read_text()+"\n"+Path("oracle/full/replay.lsrk").read_text()
    count=1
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
    wasm=run("node","oracle/full/wasm.mjs",work/"geometry.wasm",work/"vectors.bin")
    total=sum(map(len,groups.values()))
    assert f"count: {total}," in wasm
    e["rung2"]=dict(tests=count,arms=result["arms"],vectors=total,wasm=total,guard_tests=1,
                    by_operation={k:len(v) for k,v in groups.items()},
                    sha256=hashlib.sha256((work/"vectors.bin").read_bytes()).hexdigest())
    print(e["rung2"],flush=True)

def main():
    if sys.argv[1:] not in ([],["build"],["refresh"]):
        raise SystemExit("usage: ./check.sh [build|bench|refresh]")
    pin="GRID_COMPILER_COMMIT" if os.environ.get("GRID_COMPILER_COMMIT") else "K_PIN"
    for field,name in (("compiler",pin),("rust","EXACT3_PIN")):
        if os.environ.get(name): e[field]=run("printenv",name).strip()
    if "build" not in sys.argv: e["rustc"]=run("rustc","--version",cwd=rust).strip()
    build()
    if "build" in sys.argv: return
    e["reference"]=cargo(rust,"grid")
    groups=harvest()
    replay(groups)
    import mutants
    e["rung2"]["refused"]=mutants.check(run,laser,work,source)
    dst=overlay(False)
    e["rung3"]={c:cargo(dst,c) for c in ("grid","block")}
    assert e["rung3"]["grid"]==e["reference"]
    e["bypassed"]=["layout/grid/src/style.rs","layout/grid/src/geometry.rs"]
    import observe
    e["skipped_calls_refused"]=observe.check(run,dst,work,groups)
    e["passed"]=True
    path=results/"evidence.json"
    evidence=json.loads(path.read_text())
    for field in ("compiler","rust","rustc"):
        assert e[field]==evidence[field]
    evidence.update(full=e,rung3=dict(**e["rung3"],bypassed=e["bypassed"]))
    path.write_text(json.dumps(evidence,indent=2)+"\n")
if __name__=="__main__": main()
