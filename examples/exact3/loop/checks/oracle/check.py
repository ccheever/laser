from pathlib import Path
import hashlib, json, os, platform, shutil, subprocess, sys, tempfile

root = Path.cwd()
work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "loop-checks"
tree = Path(os.environ["RUST_TREE"]).resolve()
laser = os.environ["LASER"]
args = sys.argv[1:]
cargo = ["cargo","test","--offline","--locked","-p","exact-loop","--lib"]
def run(cmd, cwd=root, **kw):
    r = subprocess.run(cmd, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, **kw)
    if r.returncode:
        print(r.stdout[-4000:])
        raise RuntimeError(cmd)
    return r.stdout

def overlay():
    dest = work / "overlay"
    dest.mkdir(exist_ok=True)
    for p in tree.iterdir():
        if p.name not in [".git","target","loop"] and not (dest/p.name).is_symlink():
            (dest/p.name).symlink_to(p)
    if not (dest/"loop").exists():
        shutil.copytree(tree/"loop",dest/"loop",symlinks=True)
    return dest

def harvest():
    dest = overlay()
    for stem,fixture in [("checks","harvest"),("checks/declared","paths"),("checks/format","hunks"),("checks/file_cache","names")]:
        rel="loop/src/"+stem+".rs"
        original=(tree/rel).read_text()
        extra=Path("oracle/"+fixture+".rs").read_text()
        if fixture=="harvest":
            extra+="\n"+Path("oracle/extra.rs").read_text()
        if fixture=="paths":
            expr=original[original.index("let include ="):original.index("let mut findings")]
            extra=extra.replace("// INCLUDE_EXPRESSION",expr)
        if fixture=="hunks":
            expr=original[original.index("let (mut changed,"):original.index("let fix =\n            format!(\"rustfmt changes")]
            extra=extra.replace("// RUSTFMT_HUNKS",expr)
        wanted=original+"\n"+extra
        if (dest/rel).read_text()!=wanted: (dest/rel).write_text(wanted)
    cmd = cargo+["--","--exact","checks::harvest","checks::harvest_extra"]
    output = run(cmd,dest,env=dict(os.environ, CHECKS_VECTOR_DIR=str(work),CARGO_PROFILE_TEST_DEBUG="0"))
    assert "2 passed" in output
    for name in ["word.lsrk","substitutes.jsonl","extra.jsonl"]:
        path = Path("oracle",name) if name.endswith("jsonl") else Path(name)
        if "record" in args:
            shutil.copy(work/name,path)
        assert path.read_bytes()==(work/name).read_bytes(), name
    return " ".join(cmd)

if __name__=="__main__" and "record" in args:
    print(harvest())
    sys.exit()

def literal(b):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in [34,92] else f'\\x{x:02x}' for x in b)+'"'

def tests():
    rows = [json.loads(s) for s in Path("oracle/substitutes.jsonl").read_text().splitlines()]
    body = []
    for i, (p,t,lines) in enumerate(rows):
        if i%12==0:
            if i: body.append("\treturn true")
            body.extend([f"pub fn test_lo_checks_sub_{i}() -> bool:", "\tvar dst: FixedArray[u32, 32]=fixed_new()"])
        body.append(f'\tif lo_checks_substitutes(file: {literal(p.encode())}, text: {literal(t.encode())}, edit lines: dst.as_mut_slice())!={len(lines)}: return false')
        for j,n in enumerate(lines):
            body.append(f'\tif dst[{j}]!={n}: return false')
    body.append("\treturn true")
    body.append(r'''pub fn test_lo_checks_sub_loan() -> bool:
	var dst: FixedArray[u32, 1]=fixed_new()
	if lo_checks_substitutes(file: b"web/", text: b"AgentClip\nAgentClip", edit lines: dst.as_mut_slice())!=2 or dst[0]!=1: return false
	if lo_checks_substitutes(file: b"web/\xff", text: b"", edit lines: dst.as_mut_slice())!=-1: return false
	return lo_checks_substitutes(file: b"web/", text: b"\xff", edit lines: dst.as_mut_slice())==-1''')
    return "\n".join(body)+"\n", len(rows)

def stage(d):
    for p in Path('vendor/base').glob("*.lsrk"):
        shutil.copy(p,d)
    source="".join(Path(name).read_text()+"\n" for name in Path("order").read_text().splitlines())
    source="".join(line for option in (True,False) for line in source.splitlines(True) if line.startswith("from ")==option)
    (d/"checks.lsrk").write_text(source)
    t,n=tests()
    if Path("oracle/extra.jsonl").exists():
        from replay import extra
        part,m=extra(literal)
        t+=part
        n+=m
    else:
        t+=Path("oracle/state.lsrk").read_text()
    (d/"replay.lsrk").write_text(source+t)
    return n

def check(d):
    count=stage(d)
    cmd=[laser,"test","replay.lsrk","--json"]
    report=json.loads(run(cmd,d))
    assert report["ok"] and report["entry_errors"]==0 and report["passed"]>0
    assert [e["status"] for e in report["entries"]]==["complete"]
    result=dict(command="laser "+" ".join(cmd[1:]),tests=report["passed"],vectors=count)
    print(result,flush=True)
    return result

def build(d):
    builds={}
    for name,extra in (("native",["--static-lib","libchecks.a","--emit-abi","abi"]),("wasm32",["--target=wasm32","-o","checks.wasm"])):
        cmd=[laser,"build","checks.lsrk","--release","--lean","--json"]+extra
        r=json.loads(run(cmd,d))
        assert r["ok"] and r["verification_mode"]=="lean4"
        builds[name]=dict(command="laser "+" ".join(cmd[1:]),approved=r["lean_approved"],residual=r["lean_total"]-r["lean_approved"])
    print(builds,flush=True)
    return builds

if __name__=="__main__":
    if args==["fault"]:
        with tempfile.TemporaryDirectory() as d:
            check(Path(d))
        sys.exit()
    d=work/"stage"
    d.mkdir(exist_ok=True)
    results=check(d)
    builds=build(d)
    if args==["dev"]: sys.exit()
    if args==["bench"]:
        from bench import bench
        Path("oracle/baseline.json").write_text(json.dumps(bench(tree,work,d,run),indent=2)+"\n")
        sys.exit()
    for p in Path("vendor/base").glob("*.lsrk"):
        snapshot=max(Path("../../base/snapshot").iterdir())
        assert p.read_bytes()==(snapshot/p.name).read_bytes()
        print(p.name,snapshot.name)
    results["oracle"]=harvest()
    evidence=dict(exact3=os.environ["EXACT3_PIN"],compiler=os.environ["K_PIN"],host=platform.platform(),
                  rustc=run(["rustc","--version"]).strip(),lean=builds,differential=results,passed=True)
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
