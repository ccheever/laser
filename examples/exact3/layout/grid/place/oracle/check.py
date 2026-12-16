import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path

root = Path.cwd()
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
rust = Path(os.environ.get("RUST_TREE", ".")).resolve()
laser = os.environ["LASER"]
work = Path(tempfile.mkdtemp(dir=target, prefix="place_"))
os.environ["GRID_REF"] = str(rust / "layout/grid")
evidence = dict(rust=os.environ.get("EXACT3_PIN"), compiler=os.environ.get("K_PIN"),
                host=platform.platform(), commands=[], rung3=None)

def run(*args, cwd=root, reject=False):
    args = list(map(str, args))
    cmd = shlex.join(args).replace(str(work), "$WORK").replace(laser, "$LASER").replace(str(target.resolve()), "$CARGO_TARGET_DIR").replace(os.environ["CARGO_TARGET_DIR"], "$CARGO_TARGET_DIR").replace(str(root), "$PLACE").replace(str(rust), "$RUST_TREE")
    evidence["commands"].append(cmd)
    print(cmd, flush=True)
    p = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if (p.returncode != 0) != reject:
        print(p.stdout[:3500],p.stdout[-500:] if len(p.stdout)>3500 else "")
        raise RuntimeError(cmd)
    return p.stdout

def test_file(src, reject=False):
    """Distinguish a failing test from an invalidated or rejected entry."""
    report = json.loads(run(laser, "test", src, "--json", reject=reject))
    assert report["test_report_version"] == 2 and report["entry_errors"] == 0
    entry, = report["entries"]
    assert entry["path"] == str(src) and entry["status"] == "complete", entry
    assert set(report["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
    assert report["ok"] == (not reject) and not report["fuel_exhausted"]
    assert bool(report["failed"]) == reject
    expected = re.findall(r"(?m)^(?:pub )?fn (test_\w+)\(", src.read_text())
    assert expected and [t["name"] for t in entry["tests"]] == expected
    for status in ("passed", "failed"):
        assert sum(t["status"] == status for t in entry["tests"]) == report[status]
    assert report["passed"] + report["failed"] == len(expected)
    entry["path"] = "$WORK/" + src.name
    return report

def harness():
    evidence["rustc"]=run("rustc","--version",cwd=rust).strip()
    pin="GRID_COMPILER_COMMIT" if os.environ.get("GRID_COMPILER_COMMIT") else "K_PIN"
    if os.environ.get(pin):
        evidence["compiler"]=run("printenv",pin).strip()
        assert re.fullmatch("[a-f0-9]{40}",evidence["compiler"])
    if os.environ.get("EXACT3_PIN"):
        evidence["rust"]=run("printenv","EXACT3_PIN").strip()
    raw = run("cargo", "build", "--offline", "--locked", "--release", "-p", "exact-layout-grid",
              "--message-format=json", cwd=rust)
    deps = {}
    for line in raw.splitlines():
        if line.startswith("{"):
            for f in json.loads(line).get("filenames", []):
                if f.endswith(".rlib"):
                    deps[Path(f).stem[3:].split("-")[0]] = Path(f)
    return ["--edition=2021", "-O", "-Cpanic=abort", "-Clto=thin", *["-Ldependency="+str(d) for d in sorted({f.parent for f in deps.values()})],
            *["--extern="+n+"="+str(deps[n]) for n in ["exact_layout","exact_layout_grid"]]]

def source():
    return Path('../shared.lsrk').read_text()+Path('lines.lsrk').read_text()+Path('repeat.lsrk').read_text()

def native():
    return ''.join(Path(n).read_text() for n in Path('SOURCES').read_text().splitlines()[2:])

def phase_helpers():
    return Path('oracle/cell_replay.lsrk').read_text()+Path('oracle/phase_replay.lsrk').read_text()

def literal(values):
    data=b''.join(int(v).to_bytes(8,'little',signed=True) for v in values)
    return 'b"'+''.join('\\x%02x'%i for i in data)+'"'

def replay(rows):
    for i, row in enumerate(rows):
        kind,*values=row.split()
        if kind=='phase':
            assert len(values)>=8
            yield f'pub fn test_gd_phase_{i}() -> bool:\n\treturn gd_phase_replay({literal(values)})\n'
            continue
        if kind=='cells':
            assert len(values)>=21 and (len(values)-21)%2==0
            yield f'pub fn test_gd_cells_{i}() -> bool:\n\treturn gd_cell_replay({literal(values)})\n'
            continue
        if kind=='repeat':
            yield f'pub fn test_gd_repeat_{i}() -> bool:\n\treturn gd_replay_repeat({literal(values)})\n'
            continue
        if kind=='extent':
            assert len(values)==7
            args=', '.join(k+': '+v for k,v in zip('first end start span maximum tag expected'.split(),values))
            yield f'pub fn test_gd_extent_{i}() -> bool:\n\treturn gd_extent_test({args})\n'
            continue
        assert kind=='line' and len(values)==12
        args=', '.join(k+': '+v for k,v in zip('first end a x b y mask l r definite start span'.split(),values))
        yield f'pub fn test_gd_line_{i}() -> bool:\n\treturn gd_line_test({args})\n'

def owner_checks(abi):
    os.environ['GRID_CELL_BINDINGS']=str(abi/'cells.rs')
    exe=work/'cell-owner'
    run('rustc','--edition=2021','-O',root/'oracle/owner.rs','-Lnative='+str(abi),'-lstatic=cells','-o',exe)
    count=int(run(exe))
    expected=sum(row.startswith(('cells ','phase ')) for row in Path('oracle/vectors.txt').read_text().splitlines())
    assert expected>0 and count==expected
    print('Placement owner sequences',count,flush=True)
    return count

def phase_bench(abi, flags):
    # Compile the very same transfer code used by the test overlay.
    sys.path.insert(0,str(root.parent/'oracle'))
    from bench import measure
    lib=abi/'libgd_place.rlib'
    src=abi/'lib.rs'
    src.write_text((abi/'place.rs').read_text()+'\npub mod cells;\n')
    run('rustc','--edition=2021','-O','-Cpanic=abort','--crate-name=gd_place','--crate-type=rlib',
        src,'-Lnative='+str(abi),'-lstatic=place','-lstatic=cells','-o',lib,cwd=rust)
    exe=work/'phase-bench'
    run('rustc',root/'oracle/phase_bench.rs',*flags,'--extern=gd_place='+str(lib),'-o',exe,cwd=rust)
    if sys.argv[1:]==["stress"]:
        done,refused,steps=map(int,run(exe,'stress').split())
        assert done>0 and refused>0 and done+refused==4096 and steps>done
        evidence['stress']=dict(completed=done,refused=refused,steps=steps)
        Path('oracle/stress.json').write_text(json.dumps(evidence,indent=2)+'\n')
        print(evidence['stress'],flush=True)
    else:
        measure(run,exe,'placement')

def main():
    src=work/'place.lsrk'
    if shutil.which("llvm-ar"):
        (work/"ar").symlink_to(shutil.which("llvm-ar"))
        os.environ["PATH"]=str(work)+os.pathsep+os.environ["PATH"]
    prod=source()
    src.write_text(prod)
    abi=work/'abi'
    proof=json.loads(run(laser,"build",src,"--lean","--release","--emit-abi",abi,"--static-lib",abi/'libplace.a',"--json"))
    assert proof["verification_mode"]=="lean4"
    sites=dict(approved=proof["lean_approved"],total=proof["lean_total"])
    evidence["rung1"]=dict(approved=sites["approved"],residual=sites["total"]-sites["approved"],
                           source_sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    print(evidence["rung1"],flush=True)
    cells=native()
    owner=work/'cells.lsrk'
    # Native owners require executable dependencies in the entry file.
    # Resolve the shared import once, then join the private cursor bridge.
    imports, body = Path('owner.lsrk').read_text().split('\n', 1)
    module, names = imports.split(' import ')
    assert module == 'from "coverage.lsrk"'
    coverage = Path('../shared/coverage.lsrk').read_text()
    assert names.split(', ') == re.findall(r'^pub (?:record|fn) (\w+)', coverage, re.M)
    core = prod + cells + coverage + Path('../shared/lookup.lsrk').read_text()
    owner.write_text(core.replace('@export_abi\n','').replace('pub fn ','fn ')+body)
    report=json.loads(run(laser,'build',owner,'--owner','GdPlacementCells','--release','--lean','--emit-abi',abi,'--static-lib',abi/'libcells.a','--json'))
    assert report['verification_mode']=='lean4' and report['owner']=='GdPlacementCells'
    sites=report['lean_ir']
    evidence['rung1']['cells']=dict(approved=sites['approved'],residual=sites['total']-sites['approved'],
                                    source_sha256=hashlib.sha256(owner.read_bytes()).hexdigest())
    if "GRID_STAGE" in os.environ:
        for name in ("libplace.a","place.rs","libcells.a","cells.rs"):
            shutil.copyfile(abi/name,Path(os.environ["GRID_STAGE"])/name)
    if sys.argv[1:]==["build"]: return
    if sys.argv[1:]==["owner"]:
        owner_checks(abi)
        return
    flags=harness()
    if sys.argv[1:]==["stress"]:
        phase_bench(abi,flags)
        return
    if sys.argv[1:]==["bench"]:
        os.environ["GD_ABI"]=str(abi/"place.rs")
        run("rustc",root/"oracle/bench.rs",*flags,"-Lnative="+str(abi),"-lstatic=place","-o",work/"bench",cwd=rust)
        raw=run(work/"bench")
        Path("oracle/bench.csv").write_text(raw)
        print(raw)
        phase_bench(abi,flags)
        return
    run("rustc",root/"oracle/harvest.rs",*flags,"-o",work/"harvest",cwd=rust)
    vectors=run(work/"harvest")
    Path("oracle/vectors.txt").write_text(vectors)
    evidence["owner_cycles"]=owner_checks(abi)
    phases = [r.split() for r in vectors.splitlines() if r.startswith('phase ')]
    evidence['supplemental'] = dict(phase_sequences=len(phases), steps=sum(int(r[8]) for r in phases))
    suite=list(replay(vectors.splitlines()))
    helpers=Path("oracle/edges.lsrk").read_text()+Path("oracle/replay.lsrk").read_text()
    src=work/'portable.lsrk'
    src.write_text(prod+helpers)
    wasm=work/'place.wasm'
    run(laser,'build',src,'--target=wasm32','--release','--lean','-o',wasm)
    wasm_cases=int(run('node','oracle/wasm.js',wasm))
    assert wasm_cases==sum(not row.startswith(('cells ','phase ')) for row in vectors.splitlines())
    evidence['wasm']=wasm_cases
    prod+=cells
    helpers+=phase_helpers()
    tests=helpers+"\n".join(suite)
    src=work/'replay.lsrk'
    src.write_text(prod+tests)
    result=test_file(src)
    print(result,flush=True)
    assert result["ok"] and result["passed"]==len(suite)+helpers.count('pub fn test_gd_')
    from runpy import run_path
    run_wasm=run_path('../oracle/arena_replay.py')['run_wasm']
    evidence['targets']=dict(arena_tests=run_wasm(run,laser,work,src.read_text(),'../oracle/table.js',result['passed']))
    evidence['rung2']=dict(tests=result['passed'],arms=result['arms'],rejected=[])
    for row in Path('oracle/mutations.tsv').read_text().splitlines():
        kind,old,new=row.split('\t')
        old,new = (v.replace(r'\t','\t') for v in (old,new))
        # Indented anchors must start at the beginning of a line.
        prefix = "\n" if old.startswith("\t") else ""
        assert prod.count(prefix+old)==1 and old!=new,old
        cases=[t for t in suite if 'test_gd_'+kind+'_' in t]
        src.write_text(prod.replace(prefix+old,prefix+new)+helpers+"\n".join(cases))
        bad=test_file(src, reject=True)
        evidence['rung2']['rejected'].append([old,new,bad['failed']])
    from integrated import integration
    evidence['rung3']=integration(run,rust,abi,work,['repeat.rs','placement.rs'])
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__': main()
