import shutil, struct, hashlib, json, os, platform, re, shlex, subprocess, sys, tempfile
from pathlib import Path

root = Path.cwd()
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
rust = Path(os.environ["RUST_TREE"]).resolve() if os.environ.get("RUST_TREE") else None
laser = os.environ["LASER"]
work = Path(tempfile.mkdtemp(dir=target, prefix="sizing_"))
evidence = dict(host=platform.platform(), commands=[])

def version(*cmd):
    return subprocess.check_output(cmd,text=True).strip()

def provenance():
    if rust is None:
        raise SystemExit("Set RUST_TREE to the reference checkout")
    pin = (version("git","-C",rust,"rev-parse","HEAD") if (rust/".git").exists()
           else version("printenv","EXACT3_PIN"))
    binary=Path(shutil.which(laser)).resolve()
    compiler=version("printenv","K_PIN" if os.environ.get("K_PIN") else "LASER_PIN")
    assert all(re.fullmatch("[0-9a-f]{40}",v) for v in (compiler,pin))
    evidence.update(rust=pin, rustc=version("rustc","--version"),compiler=compiler,
                    compiler_sha256=hashlib.sha256(binary.read_bytes()).hexdigest())


def run(*args, cwd=root, reject=False, env_extra=None):
    args = list(map(str, args))
    # Each generated owner has a distinct symbol hash even with identical package metadata.
    if args[0]=="cargo" and cwd!=rust:
        args[2:2]=["--target-dir",str(work/"overlay_target")]
    cmd = shlex.join(args)
    for path, key in [(work,"WORK"),(laser,"LASER"),(target,"CARGO_TARGET_DIR"),(os.environ["CARGO_TARGET_DIR"],"CARGO_TARGET_DIR"),(root,"SIZING"),(rust,"RUST_TREE")]:
        if path is not None:
            cmd=cmd.replace(str(path),"$"+key)
    for key,value in (env_extra or {}).items():
        cmd=f"{key}={value.replace(str(work),'$WORK')} "+cmd
    evidence["commands"].append(cmd)
    print(cmd,flush=True)
    p=subprocess.run(args,cwd=cwd,text=True,capture_output=True,env=dict(os.environ,**env_extra) if env_extra else None)
    if cwd!=root:
        sibling=Path(cwd).resolve().parent==root.parent.resolve()
        label="cd $RUST_TREE && " if cwd==rust else f"cd ../{Path(cwd).name} && " if sibling else "cd $WORK/overlay && "
        evidence["commands"][-1]=label+cmd
    if (p.returncode != 0) != reject:
        print(p.stdout[-3000:],p.stderr[-3000:])
        raise RuntimeError(cmd)
    return p.stdout+p.stderr if reject else p.stdout

def harness(tree, name, bench=False):
    logs=run("cargo","build","--offline","--locked","--release","-p","exact-layout-grid","--message-format=json",cwd=tree)
    deps={}
    for line in logs.splitlines():
        for f in json.loads(line).get("filenames",[]):
            if f.endswith(".rlib"):
                deps[Path(f).stem[3:].split("-")[0]]=Path(f)
    src=tree/"layout/grid/tests/grid_solver"
    tests=src.with_suffix(".rs").read_text().split("fn run_frame(")[0]
    cases=(src/"fractional_tracks.rs").read_text().replace("use super::*;","").replace("#[test]","")
    head,tail=cases.split("fn fractional_tracks_keep")
    (work/"fixture.rs").write_text(tests+head.replace("fn widths(","fn reference(")+"fn fractional_tracks_keep"+tail)
    dest=work/name
    (work/(name+".rs")).write_text(Path("oracle/bench.rs" if bench else "oracle/harvest.rs").read_text())
    run("rustc","--edition=2021","-O","-Cpanic=abort",work/(name+".rs"),
        *["-Ldependency="+str(d) for d in sorted({p.parent for p in deps.values()})],
        *["--extern="+n+"="+str(deps[n]) for n in ("exact_layout","exact_layout_grid")],"-o",dest,cwd=tree)
    return dest

def trace(abi=None):
    # With abi, the adapter replaces sizing.rs in the stock sources and the
    # stock frame lends its coverage map (oracle/lend.rs).
    logs=run("cargo","build","--offline","--locked","-p","exact-layout-grid","--message-format=json",cwd=rust)
    deps={}
    for line in logs.splitlines():
        for f in json.loads(line).get("filenames",[]):
            if f.endswith(".rlib"):
                deps[Path(f).stem[3:].split("-")[0]]=Path(f)
    native=abi is not None
    dest=work/("adapter_trace" if native else "trace")
    src=work/("adapter_src" if native else "src")
    shutil.copytree(rust/"layout/grid/src",src)
    shutil.copyfile("oracle/trace.rs",src/"trace.rs")
    frame=(src/"lib.rs").read_text()
    extra=[]
    if native:
        import lend
        lend.install(src)
        frame=lend.frame(frame)+"\nmod lend;"
        (src/"sizing.rs").write_text(lend.adapter(Path("oracle/adapter/sizing.rs").read_text())+Path("oracle/snapshot.rs").read_text())
        binding=work/"libtrace_sizing.rlib"
        run("rustc","--edition=2021","--crate-type=rlib","--crate-name","gd_sizing",abi/"sizing.rs",
            "-Lnative="+str(abi),"-lstatic=gd","-o",binding)
        extra=["--cfg","adapter","--extern=gd_sizing="+str(binding)]
    (src/"driver.rs").write_text(frame+"\nmod trace; fn main() { trace::traces(); }\n")
    run("rustc","--edition=2021","-Cpanic=abort",src/"driver.rs",*extra,
        *["-Ldependency="+str(d) for d in sorted({p.parent for p in deps.values()})],
        "--extern=exact_layout="+str(deps["exact_layout"]),"-o",dest,cwd=rust)
    return run(dest)

def source(grid_only=False):
    first=[] if grid_only else ["../vendor/layout/unit/types.lsrk","../vendor/layout/unit/lib.lsrk"]
    return "\n".join(Path(p).read_text() for p in first+["../shared.lsrk","../tracks/math.lsrk","../tracks/stages.lsrk"]+Path("SOURCES").read_text().splitlines())

def replay(raw):
    for i,line in enumerate(raw.splitlines()):
        n,bases,bits,expected=map(json.loads,line.split("\t"))
        yield f"""pub fn test_gd_sz_fraction_{i}() -> bool:
	facets no_gc, fuel
	var tracks: Arena[GdTrack]=arena_new(0)
	var candidates: Arena[u32]=arena_new(0)
	var f=gd_sz_find_new(span: GdRange(start: 0, end: {len(bases)}), target: {n}, gaps: 0)
	var carry: f32=0.0"""
        for b,w in zip(bases,bits):
            yield f"\tif not tracks.push(gd_sz_fixture(base: {b}, bits: {w})): return false"
        yield """	while true:
		let status=gd_sz_find_step(edit f:, edit tracks:, edit candidates:, definite: true)
		if status==2: return false
		if status==1: break"""
        for j,(b,y) in enumerate(zip(bases,expected)):
            yield f"\tif gd_sz_expand_weight(edit carry:, q: f.fraction, w: gd_track_bits(gd_track_weight(tracks[{j}])), base: {b})!={y}: return false"
        yield f"\tif gd_finalize_simple_tracks(edit tracks:, gap: 0, definite: true, basis: {n}, lower: 0, upper: LU_MAX, align: 0)!={n}: return false"
        for j,y in enumerate(expected):
            yield f"\tlet t{j}=tracks[{j}]"
            yield f"\tif t{j}.base!={y} or t{j}.start!={sum(expected[:j])}: return false"
        yield "\treturn true"

def trace_suite(raw):
    for line in raw.splitlines():
        case,steps,vals=line.split("\t")
        v=json.loads(vals)
        data=struct.pack("<"+"q"*len(v),*v)
        literal="".join("\\x%02x"%b for b in data)
        yield f'pub fn test_gd_sz_axis_{case}() -> u32:\n\tfacets no_gc, fuel\n\treturn gd_sz_replay(v: b"{literal}", steps: {steps})\n'

def mutations(prefix,suite):
    prod=source()
    tests={m[1]:m[0] for m in re.finditer(r"(?ms)^pub fn test_gd_sz_(\w+)\(\).*?(?=^pub fn test_gd_sz_|\Z)",suite)}
    from concurrent.futures import ThreadPoolExecutor
    def reject(task):
        number,row=task
        case,name,old,new=row.split("\t")
        old=old.replace("\\n","\n").replace("\\t","\t")
        new=new.replace("\\n","\n").replace("\\t","\t")
        assert prod.count(old)==1,name
        src=work/f"mut_{number:02}_{case}.lsrk"
        src.write_text(prod.replace(old,new)+prefix+tests[case])
        output=run(laser,"test",src,reject=True)
        assert "FAIL test_gd_sz_"+case+":" in output and "0/1 passed" in output,output
        print("rejected",name,flush=True)
        return dict(mutation=name,refused_by=case)

    rows=Path("oracle/mutations.tsv").read_text().splitlines()
    start=len(evidence["commands"])
    with ThreadPoolExecutor(max_workers=3) as pool:
        rejected=list(pool.map(reject,enumerate(rows)))
    evidence["commands"][start:]=sorted(evidence["commands"][start:])
    return rejected


def build():
    src=work/"sizing.lsrk"
    abi=work/"abi"
    src.write_text(source()+Path("owner.lsrk").read_text())
    report=json.loads(run(laser,"build",src,"--owner","GdSizing","--lean","--release",
                          "--emit-abi",abi,"--static-lib",abi/"libgd.a","--json"))
    assert report["verification_mode"]=="lean4"
    sites=report["lean_ir"]
    info=dict(approved=sites["approved"],residual=sites["total"]-sites["approved"],
              source_sha256=hashlib.sha256(src.read_bytes()).hexdigest(),owner=report["owner"])
    files=["../vendor/layout/api/shared.lsrk","../vendor/layout/unit/types.lsrk","../vendor/layout/unit/lib.lsrk"]
    files+=["../vendor/layout/unit/distribution.lsrk"]
    files+=["../vendor/layout/api/core/"+n+".lsrk" for n in ("types","ratio","host","budget")]
    files+=["../vendor/layout/api/lengths/core_power.lsrk","../vendor/layout/api/lengths/percentage.lsrk"]
    joined=work/"joined.lsrk"
    text="\n".join(Path(f).read_text() for f in files)+"\n"+source(grid_only=True)
    names=re.findall(r"(?m)^(?:pub )?(?:fn|record|sum|const|owner) +(\w+)",text)
    assert len(names)==len(set(names))
    joined.write_text(text)
    proof=json.loads(run(laser,"verify",joined,"--lean","--json"))
    assert proof["ok"] and proof["lean_certify_ok"]
    approved=proof["lean_approved_sites"]
    info["layout_join"]=dict(approved=approved,residual=proof["lean_total_sites"]-approved,
                             source_sha256=hashlib.sha256(joined.read_bytes()).hexdigest())
    evidence["rung1"]=info
    print(info,flush=True)
    return abi

def targets(axes):
    from wasm import bounded
    src=work/"portable.lsrk"
    kernel=source()+Path("oracle/replay.lsrk").read_text().replace("fn gd_sz_replay(", "@export_abi\npub fn gd_sz_replay(")
    results={}
    for name,text in (("arena",kernel),("bounded",bounded(kernel))):
        output=work/(name+".wasm")
        src.write_text(text)
        run(laser,"build",src,"--target=wasm32","--release","--lean","-o",output,
            "--wasm-ld-arg","-zstack-size=1048576")
        count=int(run("node","oracle/wasm.js",output))
        assert count==len(axes.splitlines())
        results[name+"_axes"]=count
    return dict(results,rows_per_array=32)

def owner_tests(abi):
    for name in ("owner","owner_vectors"):
        src=abi/(name+".rs")
        shutil.copyfile("oracle/"+src.name,src)
        run("rustc","--edition=2021",src,"-Lnative="+str(abi),"-lstatic=gd","-o",work/name)
    evidence["owner_cycles"]=int(run(work/"owner"))
    assert evidence["owner_cycles"]==96
    run(work/"owner_vectors","oracle/traces.tsv")
    evidence["owner_traces"]=len(Path("oracle/traces.tsv").read_text().splitlines())
    shutil.copyfile("oracle/cases.rs",abi/"cases.rs")
    run("rustc","--edition=2021",abi/"cases.rs","-Lnative="+str(abi),"-lstatic=gd","-o",work/"cases")
    evidence["owner_cases"]=int(run(work/"cases","oracle/cases.tsv"))
    assert evidence["owner_cases"]==len(Path("oracle/cases.tsv").read_text().splitlines())
    shutil.copyfile("oracle/refusal.rs",abi/"refusal.rs")
    run("clang","-std=c11","-ffp-contract=off","-fno-strict-aliasing","-I",abi,
        "-c","oracle/refusal.c","-o",abi/"refusal.o")
    run("rustc","--edition=2021",abi/"refusal.rs","-Clink-arg="+str(abi/"refusal.o"),
        "-o",work/"refusal")
    run(work/"refusal")
    evidence["owner_allocation_refusal"]=True

def main():
    from integration import overlay,integrated,extra_tests,placement_libraries,coverage_controls
    args=sys.argv[1:]
    if args not in ([],["build"],["bench"]):
        raise SystemExit("usage: ./check.sh [build|bench]")
    abi=build()
    if args==["build"]:
        print(abi)
        return
    provenance()
    if args==["bench"]:
        from bench import benchmark
        place,_=placement_libraries(run,laser,work,evidence["compiler"])
        benchmark(run,harness,rust,overlay(rust,abi,work,place),work)
        return
    from edge_check import check_edges, release_sweep
    owner_tests(abi)
    evidence["edge_probes"]=check_edges(run,rust,work,abi,laser)
    print(evidence["edge_probes"],flush=True)
    evidence["release_sweep"]=release_sweep(run,rust,work,abi,target)
    print(evidence["release_sweep"],flush=True)
    raw=run(harness(rust,"harvest"))
    axes=trace()
    hashes={}
    for name,data in [("fractional",raw),("traces",axes)]:
        path=Path(f"oracle/{name}.tsv")
        assert path.read_text()==data, f"Rust answers changed in {path}"
        hashes[name]=hashlib.sha256(data.encode()).hexdigest()
    prefix=Path("oracle/fixture.lsrk").read_text()+Path("oracle/replay.lsrk").read_text()
    suite="\n".join(replay(raw))+"\n"+"\n".join(trace_suite(axes))+Path("oracle/private.lsrk").read_text()
    src=work/"replay.lsrk"
    src.write_text(source()+prefix+suite)
    result=json.loads(run(laser,"test",src,"--json"))
    print(result,flush=True)
    assert result["ok"] and result["passed"]==suite.count("pub fn test_gd_sz_")
    assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    assert len(raw.splitlines())==8 and len(axes.splitlines())==64
    evidence["targets"]=targets(axes)
    evidence["rung2"]=dict(tests=result["passed"],arms=result["arms"],widths=len(raw.splitlines()),axes=len(axes.splitlines()),
                            steps=sum(int(line.split("\t")[1]) for line in axes.splitlines()),
                            vectors_sha256=hashes,rejected=mutations(prefix,suite))
    place,cells=placement_libraries(run,laser,work,evidence["compiler"])
    dst=overlay(rust,abi,work,place)
    evidence["rung3"]=integrated(run,dst)
    evidence["rung3"]["placement_libraries_sha256"]=cells
    evidence["rung3"]["coverage_loan"]=coverage_controls(run,dst)
    assert trace(abi)==axes, "the native Rust adapter differs from the original sizing module"
    evidence["rung3"]["adapter_traces"]=len(axes.splitlines())
    evidence["supplemental"]=extra_tests(run,rust,dst)
    assert evidence["compiler_sha256"]==hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest(), "compiler changed during this run"
    assert (work/"sizing.lsrk").read_text()==source()+Path("owner.lsrk").read_text(), "joined owner changed during this run"
    (work/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
    print(evidence["supplemental"])
    print(work/"evidence.json")

if __name__=="__main__":
    main()
