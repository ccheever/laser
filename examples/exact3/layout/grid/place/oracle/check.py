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

def literal(values):
    data=b''.join(int(v).to_bytes(8,'little',signed=True) for v in values)
    return 'b"'+''.join('\\x%02x'%i for i in data)+'"'

def replay(rows):
    for i, row in enumerate(rows):
        kind,*values=row.split()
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
    if "GRID_STAGE" in os.environ:
        for name in ("libplace.a","place.rs"):
            shutil.copyfile(abi/name,Path(os.environ["GRID_STAGE"])/name)
    if sys.argv[1:]==["build"]: return
    flags=harness()
    if sys.argv[1:]==["bench"]:
        os.environ["GD_ABI"]=str(abi/"place.rs")
        run("rustc",root/"oracle/bench.rs",*flags,"-Lnative="+str(abi),"-lstatic=place","-o",work/"bench",cwd=rust)
        raw=run(work/"bench")
        Path("oracle/bench.csv").write_text(raw)
        print(raw)
        return
    run("rustc",root/"oracle/harvest.rs",*flags,"-o",work/"harvest",cwd=rust)
    vectors=run(work/"harvest")
    Path("oracle/vectors.txt").write_text(vectors)
    suite=list(replay(vectors.splitlines()))
    helpers=Path("oracle/edges.lsrk").read_text()+Path("oracle/replay.lsrk").read_text()
    src=work/'portable.lsrk'
    src.write_text(prod+helpers)
    wasm=work/'place.wasm'
    run(laser,'build',src,'--target=wasm32','--release','--lean','-o',wasm)
    wasm_cases=int(run('node','oracle/wasm.js',wasm))
    assert wasm_cases==len(suite)
    evidence['wasm']=wasm_cases
    tests=helpers+"\n".join(suite)
    src=work/'replay.lsrk'
    src.write_text(prod+tests)
    result=json.loads(run(laser,"test",src,"--json"))
    print(result,flush=True)
    assert result["ok"] and result["passed"]==len(suite)
    evidence['rung2']=dict(tests=result['passed'],arms=result['arms'],rejected=[])
    for row in Path('oracle/mutations.tsv').read_text().splitlines():
        kind,old,new=row.split('\t')
        assert prod.count(old)==1,old
        cases=[t for t in suite if 'test_gd_'+kind+'_' in t]
        src.write_text(prod.replace(old,new)+helpers+"\n".join(cases))
        bad=json.loads(run(laser,'test',src,'--json',reject=True))
        assert bad['failed']>0
        evidence['rung2']['rejected'].append([old,new,bad['failed']])
    from integrated import integration
    evidence['rung3']=integration(run,rust,abi,work,['repeat.rs'])
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__': main()
