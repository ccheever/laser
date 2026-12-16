"""Rebuild one native archive, check the stock observations, replay and link it."""
from pathlib import Path
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from render import replay

env = os.environ
laser = env["LASER"]
target = Path(env["CARGO_TARGET_DIR"]).resolve()
work = target/"history"
work.mkdir(exist_ok=True, parents=True)
ws = work/"ws"
mode = sys.argv[1] if len(sys.argv) > 1 else "all"
build = Path(tempfile.mkdtemp(dir=work)) if mode in ("replay","sweep") else work
vectors = Path("oracle/vectors.jsonl")
version = subprocess.check_output([laser, "--version"], text=True).strip()
report = dict(host=platform.platform(), rust_pin=env["EXACT3_PIN"], compiler=version,
              compiler_pin=re.search("git=([a-f0-9]+)",version)[1],
              rustc=subprocess.check_output(["rustc","--version"], text=True).strip())
assert report["compiler_pin"] == env["K_PIN"]
assert report["rustc"].startswith("rustc 1.100.1 ")
phase = "rung1"


def run(*args, cwd=None, allow=False, log=None):
    cmd = shlex.join(list(map(str,args))).replace(str(work),"$BUILD").replace(laser,"$LASER").replace(str(target),"$CARGO_TARGET_DIR")
    report.setdefault(phase,{}).setdefault("commands",[]).append(cmd)
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if log:
        (work/log).write_text(p.stdout)
    if p.returncode and not allow:
        raise RuntimeError(cmd+"\n"+p.stdout[-4000:])
    return p


def stage():
    shutil.copyfile(os.getenv("SES_TYPES","../types.lsrk"),build/"types.lsrk")
    body, imports = [], {}
    for filename in Path("sources.order").read_text().splitlines():
        f = Path(filename)
        if filename.startswith("vendor/"):
            if mode not in ("replay","sweep"):
                origin = (max(Path("../../base/snapshot").glob("[0-9][0-9][0-9]")) if f.parent.name=="base" else Path("../../model"))
                assert (origin/f.name).read_bytes()==f.read_bytes(),filename
                print(filename,"matches",origin/f.name,flush=True)
            shutil.copyfile(f,build/f.name)
            continue
        for line in f.read_text().splitlines():
            if line.startswith("from "):
                src, names = line.split(" import ")
                imports.setdefault(src,set()).update(names.split(", "))
            else:
                body.append(line)
    head = [src+" import "+", ".join(sorted(names)) for src,names in imports.items()]
    return "\n".join(head+body)+"\n"


def verify(code):
    src = build/"session.lsrk"
    src.write_text(code)
    for arch in ("native64","wasm32"):
        r = json.loads(run(laser,"verify",src,"--target="+arch,"--lean","--json").stdout)
        assert r["ok"] and r["lean_certify_ok"]
        a = r["lean_approved_sites"]
        report[phase][arch] = dict(approved=a,residual=r["lean_total_sites"]-a)
    run(laser,"build",src,"--lean","--release","--emit-abi",work/"abi","--static-lib",work/"abi/libsession.a")
    run(laser,"build",src,"--lean","--release","--target=wasm32","-o",work/"session.wasm")
    print("Verified",report[phase]["native64"],flush=True)


def workspace():
    ref = Path(env["RUST_TREE"]).resolve()
    if not ws.exists():
        shutil.copytree(ref,ws,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    else:
        shutil.copyfile(ref/"Cargo.lock",ws/"Cargo.lock")
        shutil.rmtree(ws/"session")
        shutil.copytree(ref/"session",ws/"session",symlinks=True)
    (ws/"session/src/record.rs").touch()


def harvest():
    src = ws/"session/src/record.rs"
    original = src.read_text()
    env["HISTORY_ROWS"] = str(work/"rows.jsonl")
    try:
        source = "\n".join((Path("oracle")/file).read_text() for file in ("harvest.rs","observe.rs","queries.rs","messages.rs"))
        src.write_text(original+"\n"+Path("oracle/short.rs").read_text()+"\n#[cfg(test)] mod harvest {\n"+source+"\n}\n")
        result = run("cargo","test","--offline","--locked","-p","exact-session","--lib",
                     "state::record::harvest::history_oracle","--","--exact",cwd=ws,log="harvest.log")
        assert "1 passed" in result.stdout
    finally:
        src.write_text(original)
    rows = (work/"rows.jsonl").read_bytes()
    if mode=="freeze":
        vectors.write_bytes(rows)
    assert rows == vectors.read_bytes(), "stock history observations changed"
    report[phase].update(vectors=len(rows.splitlines()),sha256=hashlib.sha256(rows).hexdigest())
    print("Rust observations", len(rows.splitlines()), flush=True)


def tests(code):
    cases = replay()
    suite = build/"cases.lsrk"
    suite.write_text(code+cases)
    def check(path, reject=False):
        p = run(laser,"test",path,"--json",allow=reject)
        r = json.loads(p.stdout)
        assert len(r["entries"]) == 1 and r["entries"][0]["status"]=="complete",r
        if reject:
            assert p.returncode and r["failed"]>0 and not r["ok"],path
        else:
            assert r["ok"] and r["passed"]==cases.count("pub fn test_")>0
            assert set(r["arms"])=={"native-o3","native-asan-ubsan","pilot"}
        return r
    r = check(suite)
    print(r["passed"],r["arms"],flush=True)
    if mode=="replay": return
    run(laser,"build",suite,"--lean","--release","--target=wasm32","-o",work/"cases.wasm")
    n = int(run("node","oracle/wasm.js",work/"cases.wasm").stdout)
    assert n==r["passed"]
    seeds = []
    for i,line in enumerate(Path("oracle/seeds.tsv").read_text().splitlines()):
        old,new = line.split("\t")
        assert code.count(old)==1,old
        path = work/f"fault{i}.lsrk"
        path.write_text(code.replace(old,new)+cases)
        check(path,True)
        seeds.append(old)
    report[phase].update(passed=n,arms=r["arms"],wasm=n,rejected=seeds)
    print("wasm",n,"mutations rejected",len(seeds),flush=True)


def main():
    global phase
    assert mode in ("all","replay","sweep","focus","freeze","bench","k-only"),mode
    code = stage()
    if mode in ("replay","sweep"):
        try:
            if mode=="sweep":
                path=build/"mutant.lsrk"
                cases=replay()
                if len(sys.argv)>2:
                    assert sys.argv[2]=="pages"
                    cases=cases[cases.index("fn ses_history_scan_at("):]
                path.write_text(code+cases)
                run(laser,"build",path,"--target=wasm32","--release","--lean","-o",build/"mutant.wasm")
                assert int(run("node","oracle/wasm.js",build/"mutant.wasm").stdout)==cases.count("pub fn test_")>0
                return
            tests(code)
        finally:
            shutil.rmtree(build)
        return
    import gates
    gates.generated_table(work,run,report.setdefault(phase,{}))
    if mode=="focus":
        src=build/"session.lsrk"
        src.write_text(code)
        run(laser,"build",src,"--lean","--release","--emit-abi",work/"abi","--static-lib",work/"abi/libsession.a")
        workspace()
        gates.focused(work,ws,run,report[phase],sys.argv[2])
        return
    import sweeps
    report[phase]['sweeps']=sweeps.verify(report['compiler_pin'])
    verify(code)
    phase = "rung2"
    if mode!="k-only":
        workspace()
        if mode=="bench":
            from measure import baseline
            phase = "bench"
            baseline(work,ws,run,report)
            return
        harvest()
        if mode=="all":
            import generated
            generated.compare(work,ws,run,report[phase],1_000_000,"all")
    tests(code)
    (work/"portable.json").write_text(json.dumps(report,indent=2))
    if mode=="k-only": return
    if mode=="all":
        import integration, walks
        for phase in ["stock","rung3"]:
            integration.suite(work,ws,run,report.setdefault(phase,{}),phase=="rung3")
            report[phase]["walks"]=walks.observe(work,ws,phase=="rung3")
            if phase=="rung3":
                report[phase]["ok"] &= all(r["matches_stock"] for r in report[phase]["walks"].values())
            integration.dialogs(work,ws,run,report[phase],phase=="rung3")
            integration.dialog_control(work,ws,run,report[phase],phase=="rung3")
            (work/(phase+"-stage.json")).write_text(json.dumps(report,indent=2))
        integration.individual(work,ws,run,report["rung3"])
        integration.compare(report)
        integration.probes(work,ws,run,report["rung3"])
        import substitute
        substitute.exercise(work,ws,run,report["rung3"],ws/"session/src/record.rs")
        from publication import negative_controls
        report["publication_controls"]=negative_controls(report,publish)
        publish(report)
        print("Stock parity passed",flush=True)


def publish(data, path=Path("evidence.json")):
    import audit
    audit.audit(data)
    data["parity"]=True
    # Atomic replacement only after the complete evidence passes validation.
    with tempfile.NamedTemporaryFile(mode="w",dir=path.parent,delete=False) as f:
        json.dump(data,f,indent=2)
        f.write("\n")
    pending=Path(f.name)
    pending.chmod(0o644)
    pending.replace(path)


if __name__=="__main__":
    main()
