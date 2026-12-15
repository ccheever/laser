import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path

root = Path.cwd()
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
rust = Path(os.environ.get("RUST_TREE", ".")).resolve()
laser = os.environ["LASER"]
work = Path(tempfile.mkdtemp(dir=target, prefix="place_"))
os.environ["GRID_REF"] = str(rust / "layout/grid")
evidence = dict(rust="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
                compiler="dc92ac9bdf9c69cb80b57c2959c232341494323a",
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
    raw = run("cargo", "build", "--offline", "--locked", "--release", "-p", "exact-layout-grid",
              "--message-format=json", cwd=rust)
    deps = {}
    for line in raw.splitlines():
        if line.startswith("{"):
            for f in json.loads(line).get("filenames", []):
                if f.endswith(".rlib"):
                    deps[Path(f).stem[3:].split("-")[0]] = Path(f)
    return ["--edition=2021", "-O", "-Cpanic=abort", *["-Ldependency="+str(d) for d in sorted({f.parent for f in deps.values()})],
            *["--extern="+n+"="+str(deps[n]) for n in ["exact_layout","exact_layout_grid"]]]

def portable():
    return Path('../shared.lsrk').read_text()+Path('lines.lsrk').read_text()+Path('repeat.lsrk').read_text()

def source():
    files=["../vendor/layout/api/shared.lsrk","../vendor/layout/unit/lib.lsrk"]
    files+=["../vendor/layout/api/core/"+n+".lsrk" for n in ("types","ratio","host","budget")]
    files+=["../shared.lsrk",*Path("SOURCES").read_text().split()]
    code="\n".join(Path(f).read_text() for f in files)
    names=re.findall(r"(?m)^(?:pub )?(?:fn|record|sum|const|owner) +(\w+)",code)
    assert len(set(names))==len(names)
    return code

def helpers():
    return "".join(Path("oracle/"+n+".lsrk").read_text() for n in ("edges","replay","trace"))

def literal(values):
    data=b''.join(int(v).to_bytes(8,'little',signed=True) for v in values)
    return 'b"'+''.join('\\x%02x'%i for i in data)+'"'

def replay(rows):
    for i, row in enumerate(rows):
        kind,*values=row.split()
        if kind in ('repeat','place','probe'):
            yield f'pub fn test_gd_{kind}_{i}() -> bool:\n\treturn gd_replay_{kind}({literal(values)})\n'
            continue
        assert kind=='line'
        args=', '.join(k+': '+v for k,v in zip('explicit first end a x b y mask l r definite start span'.split(),values,strict=True))
        yield f'pub fn test_gd_line_{i}() -> bool:\n\treturn gd_line_test({args})\n'

def wasm(prod):
    src=work/'portable.lsrk'
    src.write_text(portable()+Path("oracle/replay.lsrk").read_text())
    out=work/'portable.wasm'
    flags=['--target=wasm32','--release','--lean']
    run(laser,'build',src,*flags,'-o',out)
    matched=json.loads(run('node','oracle/wasm.js',out))
    for kind in matched:
        assert matched[kind]==sum(row.startswith(kind+" ") for row in Path('oracle/vectors.txt').read_text().splitlines())
    src=work/'complete.lsrk'
    src.write_text(prod)
    errors=[]
    for f in (src,'oracle/arena.lsrk'):
        message=run(laser,'build',f,*flags,'-o',work/'full.wasm',reject=True)
        assert "LaserArena" in message,message[:500]
        errors.append(message.splitlines()[:2])
    return dict(wasm32=matched,wasm_placement_error=errors)

def mutate(prod,suite):
    failures=[]
    killed=[]
    for i,row in enumerate(Path('oracle/mutations.tsv').read_text().splitlines()):
        kind,old,new=row.split('\t')
        if prod.count(old)!=1:
            failures.append((old,prod.count(old)))
            continue
        src=work/f'mutant_{i}.lsrk'
        cases=[t for t in suite if 'test_gd_'+kind+'_' in t]
        if kind in ('line','repeat'):
            code=portable()
            tests=Path("oracle/edges.lsrk").read_text()+Path("oracle/replay.lsrk").read_text()
        else:
            code=prod
            tests=helpers()
        src.write_text(code.replace(old,new)+tests+"\n".join(cases))
        try:
            bad=json.loads(run(laser,'test',src,'--json',reject=True))
            assert bad['failed']>0
            killed.append([old,new,bad['failed']])
        except (RuntimeError, ValueError, AssertionError):
            failures.append(row)
        print('mutation',i,old,'failed checks',failures,flush=True)
    assert not failures,failures
    return killed

def replay_batch(prod, rows, name):
    suite=list(replay(rows))
    src=work/(name+'.lsrk')
    src.write_text(prod+helpers()+'\n'.join(suite))
    result=json.loads(run(laser,"test",src,"--json"))
    print(result,flush=True)
    assert result["ok"] and result["passed"]==len(suite)
    return result

def main():
    if sys.argv[1:] not in ([],["build"],["bench"]):
        raise SystemExit("usage: ./check.sh [build|bench]")
    src=work/'place.lsrk'
    prod=source()
    src.write_text(prod+Path("oracle/adapter/owner.lsrk").read_text())
    abi=work/'abi'
    proof=json.loads(run(laser,"build",src,"--owner","GdPlace","--lean","--release","--emit-abi",abi,"--static-lib",abi/'libplace.a',"--json"))
    assert proof["verification_mode"]=="lean4"
    sites=proof["lean_ir"]
    evidence["rung1"]=dict(approved=sites["approved"],residual=sites["total"]-sites["approved"],
                           source_sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    print(evidence["rung1"],flush=True)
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
    from fixtures import harvest_fixtures
    fixtures,counts=harvest_fixtures(run,rust,work)
    targeted=vectors.splitlines()
    rows=targeted+fixtures
    import gzip
    archive="\n".join(fixtures)+"\n"
    Path("oracle/fixtures.txt.gz").write_bytes(gzip.compress(archive.encode(),mtime=0))
    Path("oracle/vectors.txt").write_text(vectors)
    small=[row for row in rows if len(row.split())<=5000]
    large=[row for row in rows if len(row.split())>5000]
    result=replay_batch(prod,small,"replay")
    for i,row in enumerate(large):
        batch=replay_batch(prod,[row],f"checkpoint_{i}")
        assert batch["arms"]==result["arms"]
    suite=list(replay(targeted))
    evidence["rung2"]=dict(tests=len(rows),arms=result["arms"],targeted=len(targeted),
        fixture_harvest=counts,large=len(large),sha256=hashlib.sha256((vectors+archive).encode()).hexdigest())
    evidence["rung2"]["rejected"]=mutate(prod,suite)
    evidence["targets"]=wasm(prod)
    from integrated import integration
    evidence['rung3']=integration(run,rust,abi,work,['repeat.rs','placement.rs'])
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__': main()
