"""Run the two suites against the same workspace before and after installing K."""
from pathlib import Path
import hashlib, gzip, os, re, shutil, subprocess as sp, json
import workspace, capture, contacts, runtime

def artifact_flags(lines):
    libs={}
    for line in lines.splitlines():
        m=json.loads(line)
        for f in m.get("filenames",[]):
            if f.endswith(".rlib"):
                libs[m["target"]["name"]]=f
    assert set(libs)=={"exact_game_mount","exact_game_host","exact_gpu_device"}
    return [x for name,f in sorted(libs.items()) for x in ["--extern",name+"="+f,"-Ldependency="+str(Path(f).parent)]]

def cargo(game, tmp, label, member, extra=()):
    cmd=["cargo","test","--offline","--locked","-p","exact-game-"+member,*extra]
    print(label,*cmd,flush=True)
    log=tmp/(label+"-"+member+".log")
    with log.open("w") as f:
        p=sp.run(cmd,cwd=game,stdout=f,stderr=sp.STDOUT)
    if p.returncode:
        print(log.read_text()[-4000:],flush=True)
        p.check_returncode()
    return log.read_text()

def cases(text):
    tests=sorted(re.findall(r"^test (.+?) \.\.\. (ok|ignored)",text,re.M))
    assert tests and "test result: FAILED" not in text
    assert len(tests)==sum(int(a)+int(b) for a,b in re.findall(r"test result: ok. (\d+) passed; 0 failed; (\d+) ignored",text))
    return tests

def stats(results):
    return {k:sum(v==k for _,v in results) for k in ("ok","ignored")}

def mutation_cases():
    # Read only the names. Running the original script requires exact
    # Rust source text and rewrites a copy of the implementation.
    import ast
    source=Path(os.environ["RUST_TREE"])/"game/mount/tests/mutations.py"
    names={}
    def value(n):
        if isinstance(n,ast.Name): return names[n.id]
        if isinstance(n,ast.BinOp) and isinstance(n.op,ast.Add):
            return value(n.left)+value(n.right)
        return ast.literal_eval(n)
    for item in ast.parse(source.read_text()).body:
        if not isinstance(item,ast.Assign): continue
        key=item.targets[0].id
        if key=="seeds": return [value(row.elts[3]) for row in item.value.elts]
        if isinstance(item.value,ast.Constant): names[key]=value(item.value)
    raise AssertionError("missing mutation list")

def summary(tmp):
    results={}
    for key in ["mount","hosted","holder","capture","contacts"]:
        def source(tag):
            if key in ("mount","hosted"): return tmp/(tag+"-"+key+".log")
            if key=="holder": return tmp/(tag+"-holder-mount.log")
            return tmp/(key+"-"+tag)/"log"
        stock=cases(source("stock").read_text())
        adapted=cases(source("adapter").read_text())
        assert stock==adapted,(key,set(stock)^set(adapted))
        results[key]=stats(stock)
        if key=="mount":
            targets=mutation_cases()
            missing=set(targets)-{name for name,status in adapted if status=="ok"}
            assert targets and not missing,missing
            results["rust_mutation_targets"]=dict(seeds=len(targets),passing_cases=len(set(targets)))
    rows=gzip.decompress(Path("oracle/trace.gz").read_bytes())
    assert capture.upload(rows)==Path("oracle/upload.txt").read_text()
    for tag in ["stock","adapter"]:
        assert rows==(tmp/("capture-"+tag)/"observed").read_bytes()
    expected=Path('oracle/limits.txt').read_bytes()
    for tag in ["stock","adapter"]:
        assert (tmp/(tag+"-limits.txt")).read_bytes()==expected
    results["public_limits"]=len(expected.splitlines())
    results["completed_bindings"]=json.loads((tmp/'bindings.json').read_text())
    expected=Path("oracle/review.txt").read_text().splitlines()
    for tag in ["stock","adapter"]:
        found=[p.read_text() for p in (tmp/("review-"+tag)).iterdir()]
        assert sorted(found)==sorted(expected),found
    results["added_mount_cases"]=sorted(row.split()[0] for row in expected)
    results["forecast_operations"]=runtime.forecast(tmp/"operations")
    results["inline_refused"]=json.loads((tmp/"inline.json").read_text())
    results["callbacks"]=len(rows.splitlines())
    results["traced_tests"]=len(set(r.split(b' ',1)[0] for r in rows.splitlines()))
    results["sha256"]=hashlib.sha256(rows).hexdigest()
    return results

def check(tmp):
    os.environ["GM_LIB"]=str(tmp)
    game=workspace.overlay(tmp/"stock",False)
    workspace.headless(game)
    for name in ["stock","adapter"]:
        if name=="adapter":
            game=workspace.prepare(tmp,"stock")
            needed=runtime.instrument(game/'mount/src')
            (tmp/'calls').mkdir()
            os.environ["GM_CALLS"]=str(tmp/'calls')
        workspace.review(game,name)
        directory=tmp/('review-'+name)
        directory.mkdir()
        os.environ['GM_REVIEW']=str(directory)
        sp.run(["diff","-r",Path(os.environ["RUST_TREE"])/"game/mount/tests",game/"mount/tests"],check=True)
        sp.run(["diff","-r",Path(os.environ["RUST_TREE"])/"game/hosted",game/"hosted"],check=True)
        for member in ("mount","hosted"):
            print(stats(cases(cargo(game,tmp,name,member))),flush=True)
        del os.environ["GM_REVIEW"]
        holder=cargo(game,tmp,name+"-holder","mount",("--test","mutations","the_holder_returns","--","--ignored"))
        assert stats(cases(holder))["ok"]==1
        logs=sp.check_output(["cargo","build","--offline","--locked","--message-format=json","-p","exact-game-mount"],text=True,cwd=game)
        flags=artifact_flags(logs)+["-Lnative="+str(tmp)]
        runtime.limits(tmp,flags,name)
        rows=capture.capture(tmp,flags,name)
        assert rows==gzip.decompress(Path("oracle/trace.gz").read_bytes())
        contacts.contact(game,tmp,tmp,flags,name)
        if name=="adapter":
            runtime.check(tmp,needed)
            del os.environ['GM_CALLS']
            bypass(game,tmp,flags)
            runtime.alternate(game,tmp,flags)
    return summary(tmp)

def bypass(game,tmp,flags):
    # Replace the entry in a private copy. Returning immediately must fail
    # an ordinary, non-should_panic acceptance test.
    copy=tmp/"no-k"
    shutil.copytree(game/"mount/src",copy)
    source=copy/"api.rs"
    text=source.read_text()
    text,n=re.subn(r'(pub fn gm_step\([^\n]*?\{).*?\n\}',r'\1 Ok(4)\n}',text,flags=re.S)
    assert n==1
    source.write_text(text)
    base=contacts.dependencies(flags)
    lib=copy/"libexact_game_mount.rlib"
    sp.run(["rustc","--edition=2021","-Awarnings","--crate-type=rlib","--crate-name","exact_game_mount",copy/"lib.rs","-o",lib,*base],check=True)
    sp.run(["rustc","--edition=2021","--test",game/"mount/tests/drive.rs","-o",copy/"drive",*base,"--extern","exact_game_mount="+str(lib),"-lstatic=mount"],check=True)
    p=sp.run([copy/"drive","--exact","a_forecast_submits_a_picture_without_inventing_a_shown_time"],stdout=sp.PIPE,text=True)
    (copy/"result").write_text(p.stdout)
    assert p.returncode and "1 failed" in p.stdout,p.stdout
