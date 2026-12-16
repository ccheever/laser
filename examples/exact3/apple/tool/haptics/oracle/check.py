from pathlib import Path
import hashlib, os, json, platform, re, subprocess as sp, sys, shutil
env = os.environ
work = Path(env["CARGO_TARGET_DIR"]).resolve() / "at_haptics"
work.mkdir(parents=True, exist_ok=True)
tree = work / "tree"
root = Path(env["RUST_TREE"]).resolve() if env.get("RUST_TREE") else None
tool = tree / "apple/tool"
laser = env["LASER"]
from toolchain import linker_env
native=env.copy() if "build" in sys.argv or "bench" in sys.argv or "KMUTATE_ROOT" in env else linker_env(work,env)
evidence = dict(host=platform.platform(), compiler=sp.check_output([laser,"--version"],text=True).strip(),
                rustc=sp.check_output(["rustc","--version"],text=True).strip(),
                exact3_pin=env["EXACT3_PIN"], compiler_pin=env["K_PIN"], checks=[])
assert env["K_PIN"] in evidence["compiler"]
def run(cmd, name, cwd=work, expected=True):
    proc = sp.run(cmd,cwd=cwd,env=native if cmd[0]==laser else env,
                  stdout=sp.PIPE,stderr=sp.STDOUT,text=True)
    (work/(name+".log")).write_text(proc.stdout)
    row=dict(command=" ".join(map(str,cmd)).replace(laser,"laser").replace(str(work),"$WORK").replace(str(Path.cwd()),".").replace(env["CARGO_TARGET_DIR"],"$TARGET"),
             exit=proc.returncode)
    row["step"]=name
    row["rung"]=1 if name=="lean" else 3 if name in ("stock","scoped","playback","dependent","dependent_all","library","probe_build","probes","bypass_build") or name.startswith(("skip_","observe_","alter_")) else 2
    evidence["checks"].append(row)
    if expected is not None and (proc.returncode==0)!=expected:
        row["output"]=proc.stdout[-2200:].replace(str(work),"$WORK").replace(str(Path.cwd()),".").replace(env["CARGO_TARGET_DIR"],"$TARGET")
        raise RuntimeError(row)
    return proc.stdout,row

def workspace():
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=lambda path,names:{".git","target"} if Path(path)==root else set())
        sp.run(["git","init","-q"],cwd=tree,check=True)
    for name in ["haptics","ahap"]:
        rel=Path("apple/tool/src/build")/(name+".rs")
        shutil.copyfile(root/rel,tree/rel)
    os.environ["AH_WORK"]=str(work)
    shutil.copyfile("oracle/adapter/build.rs",tool/"build.rs")
    hp=tool/"src/build/haptics.rs"
    hp.write_text(hp.read_text().rstrip()[:-1]+Path("oracle/selection.rs").read_text()+Path("oracle/manifest.rs").read_text()+"}\n")
    with hp.open("a") as f:
        f.write(Path("oracle/hooks.rs").read_text())

    ah=tool/"src/build/ahap.rs"
    ah.write_text(ah.read_text().rstrip()[:-1]+Path("oracle/ahap.rs").read_text()+"}\n")

cargo=["cargo","test","--offline","--locked","-p","exact-apple-tool","--lib","--"]
def harvest():
    shutil.copyfile("oracle/adapter/value.rs",work/"value.rs")
    workspace()
    log,row=run(cargo+["haptic_vectors","build::ahap::tests::","--nocapture","--test-threads=1"],"harvest",tree)
    vectors=[json.loads(x.split("VECTOR ",1)[1]) for x in log.split("\n") if "VECTOR " in x]
    from precision import check_precision
    check_precision(log,"--refresh" in sys.argv,row)
    assert vectors
    row["vectors"]=len(vectors)
    yes,no=map(int,re.search(r"MANIFEST (\d+) (\d+)",log).groups())
    row.update(manifest_inputs=yes+no,typed_inputs=yes+no,manifest_ok=yes,manifest_refused=no)
    assert yes+no>=1000000
    print("Rust vectors",len(vectors),"manifests",yes+no,flush=True)
    actual="".join(json.dumps(v,ensure_ascii=True)+"\n" for v in vectors)
    path=Path("oracle/vectors.jsonl")
    if "--refresh" in sys.argv: path.write_text(actual)
    assert path.read_text()==actual
    return vectors

def lit(s):
    return 'b"'+''.join(chr(x) if 32<=x<=126 and x not in (34,92) else f'\\x{x:02x}' for x in (s.encode() if isinstance(s,str) else s))+'"'

def case(v):
    if v[0] in ("link","select","manifest"):
        if v[0]=="manifest":
            _,manifest,log,value=v
            data=bytes.fromhex(value)
            call=f'at_haptics_for_manifest(manifest: {lit(manifest)}, log: {lit(bytes.fromhex(log))}, edit dst: dst.as_mut_slice())'
        elif v[0]=="link":
            _,packed,prefix,native,value=v
            data=value.encode()
            call=f'at_haptics_link(selection: {lit(bytes.fromhex(packed))}, prefix: {lit(prefix or "")}, actions: {str(prefix is not None).lower()}, native: {str(native).lower()}, edit dst: dst.as_mut_slice())'
        else:
            _,mapping,bindings,log,value=v
            data=bytes.fromhex(value)
            call=f'at_haptics_select(mapping: {str(mapping).lower()}, bindings: {lit(bytes.fromhex(bindings))}, log: {lit(bytes.fromhex(log))}, edit dst: dst.as_mut_slice())'
        return f"""var dst: FixedArray[u8, {len(data)}]=fixed_new()
	let n={call}
	return n=={len(data)} and dst.as_slice().eq_at(0,{lit(data)})"""
    if v[0]=="ahap":
        _,src,value=v
        data=bytes([2])+value.encode() if isinstance(value,str) else bytes([value[0]])+b"".join(len(p.encode()).to_bytes(4,"little")+p.encode() for p in value[1])
        return f"""var dst: FixedArray[u8, {len(data)}]=fixed_new()
	let n=at_ahap_validate(src: {lit(src)}, edit dst: dst.as_mut_slice())
	return n=={len(data)} and dst.as_slice().eq_at(0,{lit(data)})"""
    op,a,b,value=v
    args=f"universal: {str(a).lower()}, selected: {str(b).lower()}"
    if op=="prefix":
        slot=["exact_session_","exact_clock_shown_","exact_origin_view_","exact_worker_"].index(value)
        return f"return at_haptics_prefix(origin: false, captured: {str(a).lower()}, worker: {str(b).lower()})=={slot}"
    assert op=="press"
    return f"""var dst: FixedArray[u8, {len(value)}]=fixed_new()
	let n=at_haptics_press({args}, edit dst: dst.as_mut_slice())
	return n=={len(value)} and dst.as_slice().eq_at(0,{lit(value)})"""

def assemble():
    declaration=next(line for line in Path("vendor/plan/sources.lsrk").read_text().splitlines() if line.startswith("const PLAN_HAPTIC_KINDS:"))
    assert declaration in Path("../vendor/plan/semantics/sources.lsrk").read_text().splitlines()
    snapshot=sorted(Path("../../../base/snapshot").iterdir())[-1]
    for path in Path("vendor/base").glob("*.lsrk"):
        assert (snapshot/path.name).read_bytes()==path.read_bytes()
        shutil.copyfile(path,work/path.name)
    evidence["base"]=snapshot.name
    print("base",snapshot.name,flush=True)
    if "build" in sys.argv: return "\n".join(Path(p).read_text() for p in Path("order").read_text().splitlines())
    run(["rustc","--edition=2021","-O",Path("oracle/unicode.rs").resolve(),"-o","unicode"],"unicode_compile")
    table,_=run(["./unicode"],"unicode")
    assert table==Path("escapes.lsrk").read_text()
    return "\n".join(Path(p).read_text() for p in Path("order").read_text().splitlines())
def build(source):
    (work/"haptic.lsrk").write_text(source)
    log,row=run([laser,"build","haptic.lsrk","--release","--lean","--static-lib","libhaptic.a","--emit-abi","abi"],"lean")
    a,b=map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
    row.update(approved=a,residual=b-a)
    print("Lean",a,b-a,flush=True)
def test_source(vectors):
    tests="".join(f"\npub fn test_{v[0]}_{i}() -> bool:\n\tfacets no_gc, fuel\n\t{case(v)}\n" for i,v in enumerate(vectors))
    return "\npub fn test_haptics_unicode_end() -> bool:\n\tfacets no_gc, fuel\n\treturn not at_haptics_escape(0x110000)\n"+tests+"\n"+Path("oracle/private.lsrk").read_text()+"\n"+Path("oracle/boundaries.lsrk").read_text()
def native_tests(run,path,name,total):
    log,row=run([laser,"test",path,"--json","--native-timeout-ms","3600000"],name)
    report=json.loads(log)
    assert report["test_report_version"]==2 and report["ok"] and not report["entry_errors"]
    entry,=report["entries"]
    assert entry["status"]=="complete" and entry["path"]==path and not entry["error"]
    assert len(entry["tests"])==report["passed"]==total and all(t["status"]=="passed" for t in entry["tests"])
    assert report["arms"]==["native-o3","native-asan-ubsan","pilot"]
    row.update(passed=report["passed"],arms=report["arms"],status=entry["status"])
    print(path,report["passed"],report["arms"],flush=True)

def replay(source,vectors):
    from typed import typed_tests
    from precision import precision_tests
    tests=test_source(vectors)+typed_tests(vectors,lit)+precision_tests(lit)
    total=tests.count("pub fn test_")
    (work/"replay.lsrk").write_text(source+tests)
    native_tests(run,"replay.lsrk","replay",total)
    log,row=run([laser,"build","replay.lsrk","--release","--lean","--target=wasm32","-o","suite.wasm"],"wasm")
    a,b=map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
    row.update(approved=a,residual=b-a)
    log,row=run(["node",Path("oracle/wasm.js").resolve(),"suite.wasm",str(total)],"wasm_run")
    print(log,flush=True)
    row["passed"]=int(log.split()[0])
def main():
    source=assemble()
    evidence["joined_sha256"]=hashlib.sha256(source.encode()).hexdigest()
    from integrate import stamp
    build(source+"\n"+stamp()+"\n"+Path("oracle/probe.lsrk").read_text())
    if "build" in sys.argv: return
    from compare import compare
    if "bench" in sys.argv: return compare(work,root,run,True)
    replay(source,harvest())
    from playback import playback
    playback(work,root,source,lit,run,native_tests)
    evidence["vectors_sha256"]=hashlib.sha256(Path("oracle/vectors.jsonl").read_bytes()).hexdigest()
    compare(work,root,run,False)
    replayed=next(r["passed"] for r in evidence["checks"] if r["step"]=="wasm_run")
    log,row=run(["node",Path("oracle/wasm.js").resolve(),"suite.wasm",str(replayed),work],"generated_wasm")
    for kind in ("ahap","manifest"):
        row[kind]=int(re.search(kind+r" (\d+) generated samples",log)[1])
    row["typed"]=row["manifest"]
    print(log,flush=True)
    from integrate import suites,stock,bypass
    (tool/"build.rs").unlink(missing_ok=True)
    stock(tree,root,run)
    if sys.platform!="darwin":
        evidence["not_run"]=["macOS playback", "K-driven Swift probes", "macOS integration targets"]
    passed=suites(work,tree,root,run)
    bypass(work,tree,root,run)
    from mutate import audit,explicit
    explicit(work,run)
    os.environ["TMPDIR"]=str(work)
    audits=audit(work,run,[Path(p).stem for p in Path("order").read_text().splitlines() if not p.startswith("vendor/")])
    if not passed or any(r["timeout"] or r["unexplained"] for r in audits.values()): raise SystemExit(1)
if __name__=="__main__":
    # The parent tool join invokes this Python entry point directly.
    if "build" not in sys.argv and "bench" not in sys.argv:
        sp.run([sys.executable,"-B","oracle/storage.py"],check=True)
        if "storage" in sys.argv: raise SystemExit(0)
    try: main()
    finally:
        if "bench" not in sys.argv: (work/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
