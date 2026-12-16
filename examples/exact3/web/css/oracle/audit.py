"""Run focused, closed subsets of the same K vector tests under Wasm."""
from pathlib import Path as P
import csv, hashlib, json, os, re, shlex, shutil, subprocess, sys
import providers

ROOT=P(__file__).resolve().parents[1]
GROUPS={
    "motion_files": "assets_",
    "plan": "plan_", "publication": "publish_",
    "numeric": "num",
    "normalize": "normal invalid",
    "properties": "normal",
    "motion": "motion",
    "runtime": "motion",
    "exports": "exports",
    "javascript": "js",
    "attributes": "attr fold trace resolve js retry",
    "resolve": "resolve trace",
    "state": "trace resolve retry binding",
}
FAULTS=[
    ("motion_files",'path: b"motion.wasm"','path: b"Motion.wasm"'),
    ("motion_files","if request!=0:","if request==0:"),
    ("plan","kind: 1, id:","kind: 0, id:"), ("plan","status==PLAN_OK","status!=PLAN_OK"),
    ("publication","kind>geometry","kind<geometry"),
    ("numeric","f32_to_f64(f)==x","f32_to_f64(f)!=x"),("numeric","dst[0]=48","dst[0]=49"),
    ("normalize","prev.order<=order","prev.order<order"),("normalize","(ready&15)==15","(ready&15)!=15"),
    ("properties","padding-top","padding-toq"),
    ("motion","kind==85","kind==84"),("motion","prop==241","prop==240"),
    ("motion",'b"rotate"','b"rotateX"'),("motion","digest.len<32","digest.len<=32"),
    ("runtime","if photo:","if not photo:"),("exports","kind!=2","kind!=1"),
    ("attributes","radix: 36","radix: 2"),
    ("attributes","if added>=0:","if added>0:"),
    ("javascript","not development and not link","not development or not link"),
    ("state","payload>=pool-s[4]","payload>pool-s[4]"),
    ("state","overhead<saved","overhead>saved"),("state","tuples>1","tuples>2"),
    ("resolve","c>57","c<57"),("resolve","cursor=as_u32(slot)+3","cursor=as_u32(slot)+2"),
]


def closure(directory, name, work):
    parts=[(ROOT/"../types.lsrk").read_text()]
    for f in sorted((ROOT/"vendor/base").glob("*.lsrk")):
        parts.append(re.sub(r"(?m)^(?:  )+", lambda m: "\t"*(len(m[0])//2), f.read_text()))
    parts.extend((work/(f+".lsrk")).read_text() for f in ("mode","sanitize","escape","plan_view","file_map","elements","view"))
    parts.append(providers.plan())
    parts.extend(p.read_text() for p in sorted(directory.glob("*.lsrk")))
    parts.append((work/"cases.txt").read_text())
    all_defs={}
    for raw in parts:
        for m in re.finditer(r'(?m)^(?:pub )?(?:fn|record|const|sum) (\w+)\b[^\n]*(?:\n+\t[^\n]*)*',raw):
            decl=m[0].removeprefix("pub ")
            assert m[1] not in all_defs or all_defs[m[1]]==decl, m[1]
            all_defs[m[1]]=decl
    roots=tuple("test_web_css_"+s for s in GROUPS[name].split())
    todo=[k for k in all_defs if k.startswith(roots)]
    assert todo
    keep=set()
    while todo:
        k=todo.pop()
        if k in keep: continue
        keep.add(k)
        todo.extend(w for w in re.findall(r'\b\w+\b',all_defs[k]) if w in all_defs and w not in keep)
    return "\n\n".join(("@export_abi\npub " if k.startswith(roots) else "")+v for k,v in all_defs.items() if k in keep)+"\n"


def replay(directory,name,work):
    src=closure(directory,name,work)
    key=hashlib.sha256(src.encode()).hexdigest()
    path=work/(key+".lsrk")
    binary=path.with_suffix(".wasm")
    if not binary.exists():
        path.write_text(src)
        build=subprocess.run([os.environ["LASER"],"build",path,"--lean","--release","--target=wasm32",
            "--wasm-ld-arg","-zstack-size=1048576","-o",binary],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        if build.returncode:
            # An operator edit can change the range token itself.
            reason="expected exclusive upper bound '..<'"
            if "..<=" in src and reason in build.stdout:
                (work/"range-error").write_text(reason)
                return False
            raise RuntimeError(build.stdout[-2000:])
    result=subprocess.run(["node",ROOT/"oracle/audit.mjs",binary],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if result.returncode:
        assert "AssertionError" in result.stdout or "RuntimeError" in result.stdout,result.stdout
        print(result.stdout[:500],flush=True)
        return False
    print(name,result.stdout.strip(),flush=True)
    return True


def audit(stage,base,tests,only=None):
    work=base/"audit"
    work.mkdir(exist_ok=True)
    stamp=work/"compiler"
    if not stamp.is_file() or stamp.read_text()!=os.environ["K_PIN"]:
        for f in work.glob("*.wasm"):
            f.unlink()
        stamp.write_text(os.environ["K_PIN"])
    providers.stage(work)
    folder=work/"production"
    folder.mkdir(exist_ok=True)
    (work/"cases.txt").write_text(tests)
    for f in sorted(P(".").glob("*.lsrk")):
        shutil.copyfile(f,folder/f.name)
    assert set(GROUPS)=={p.stem for p in P(".").glob("*.lsrk")}
    stage["audit_replay"]="python3 -B oracle/check.py audit"
    stage["commands"].extend([
        "$LASER build <focused-tests.lsrk> --lean --release --target=wasm32 --wasm-ld-arg -zstack-size=1048576 -o <focused-tests.wasm>",
        "node oracle/audit.mjs <focused-tests.wasm>"])
    refused=stage["refused"]=[]
    counts=stage["kmutate"]={}
    pins=stage["mutation_compilers"]={}
    prior=os.environ.get("CSS_PREVIOUS_SWEEP")
    if prior:
        previous=P(prior)
        report=json.loads((previous/"evidence.json").read_text())
        assert report["rust_pin"]==os.environ["EXACT3_PIN"]
        assert (previous/"audit.mjs").read_bytes()==(ROOT/"oracle/audit.mjs").read_bytes()
    for name in GROUPS:
        if only and name not in only: continue
        filename=name+".lsrk"
        path=folder/filename
        raw=path.read_text()
        # A compiler-only refresh may carry a completed sweep when both
        # the whole file and the exact executable test closure are unchanged.
        if prior and (previous/"production"/filename).is_file() and (previous/"production"/filename).read_text()==raw and (
                previous/(name+".closure")).read_text()==closure(folder,name,work):
            earlier=report["rung2"]
            assert [tuple(r) for r in earlier["refused"] if r[0]==name]==[r for r in FAULTS if r[0]==name]
            prior_rows=earlier["kmutate"][name]
            assert all(r["result"] in ("refused","syntax") for r in prior_rows)
            pins[name]=earlier.get("mutation_compilers",{}).get(name,report["compiler_pin"])
            counts[name]=prior_rows
            refused.extend(r for r in earlier["refused"] if r[0]==name)
            stage["commands"].extend(cmd for cmd in earlier["commands"] if cmd.startswith("kmutate "+filename+" "))
            print("Retaining",name,pins[name],flush=True)
            continue
        pins[name]=os.environ["K_PIN"]
        print("Baseline",name,flush=True)
        assert replay(folder,name,work)
        for target,old,new in FAULTS:
            if name!=target: continue
            assert old in raw
            print("Changing",name,old,flush=True)
            path.write_text(raw.replace(old,new,1))
            try:
                assert not replay(folder,name,work), (name,old)
            finally:
                path.write_text(raw)
            refused.append([name,old,new])
        command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B "$CSS_AUDIT"'
        out=work/(filename+".tsv")
        error=work/"audit-error"
        error.unlink(missing_ok=True)
        (work/"range-error").unlink(missing_ok=True)
        args=["kmutate",filename,"--root",".","--max","3" if name=="resolve" else "2","--seed","1055","--timeout","1800","--out",str(out),"--run",command]
        env=dict(os.environ,CSS_AUDIT=str(P(__file__).resolve()),CSS_EDIT=name,CSS_WORK=str(work),TMPDIR=str(work))
        stage["commands"].append(shlex.join(args).replace(str(work),"$TMPDIR/audit"))
        proc=subprocess.run(args,cwd=folder,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        print(proc.stdout[-1000:],flush=True)
        assert not error.exists() and proc.returncode in [0,1],name
        with out.open() as f: rows=list(csv.DictReader(f,delimiter="\t"))
        assert all(r["result"] in ("refused","SURVIVED") for r in rows)
        if (work/"range-error").exists():
            bad=[r for r in rows if "..<" in r["source"] and r["was"]=="<" and r["became"]=="<="]
            assert len(bad)==1 and bad[0]["result"]=="refused"
            bad[0]["result"]="syntax"
            bad[0]["diagnostic"]=(work/"range-error").read_text()
        counts[name]=[{k:v for k,v in r.items() if k!="seconds"} for r in rows]
        (work/(name+".json")).write_text(json.dumps(dict(kmutate=rows,refused=[r for r in refused if r[0]==name])))
    for name in GROUPS:
        (work/(name+".closure")).write_text(closure(folder,name,work))
    shutil.copyfile(ROOT/"oracle/audit.mjs", work/"audit.mjs")
    return counts


if __name__=="__main__":
    work=P(os.environ["CSS_WORK"])
    try:
        ok=replay(P.cwd(),os.environ["CSS_EDIT"],work)
    except Exception:
        (work/"audit-error").touch()
        raise
    sys.exit(0 if ok else 1)
