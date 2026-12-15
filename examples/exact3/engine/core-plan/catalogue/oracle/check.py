from concurrent.futures import ThreadPoolExecutor
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
work = target / "cp_catalogue"
work.mkdir(parents=True, exist_ok=True)
os.environ["TMPDIR"] = str(work)
laser = os.environ["LASER"]
evidence = {"host": platform.platform(), "rungs": {"1": [], "2": [], "3": []}}

def run(rung, *cmd, cwd=work, **kwargs):
    label = shlex.join(map(str,cmd))
    for k in ["RUST_TREE","LASER","CARGO_TARGET_DIR"]:
        if os.getenv(k):
            label = label.replace(os.environ[k], "$"+k)
    label = label.replace(str(target), "$CARGO_TARGET_DIR").replace(str(root), ".")
    if cmd[0]=="rustc":
        label=re.sub(r"(-Ldependency=\S+ )+", "@cargo-dependencies ", label)
    p = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, **kwargs)
    log = p.stdout + p.stderr
    if rung:
        step = dict(command=label, exit=p.returncode)
        evidence["rungs"][str(rung)].append(step)
        m = re.search(r'(\d+)/(\d+) CheckIr sites', log)
        m=m or re.search(r'LEAN (\d+)/(\d+)',log)
        if m: step.update(approved=int(m[1]), residual=int(m[2])-int(m[1]))
        m=re.search(r'(\d+)/(\d+) passed',log)
        if m: step.update(passed=int(m[1]),tests=int(m[2]))
    if p.returncode:
        print(log[-3000:])
        raise RuntimeError(label)
    if cmd[0]==laser: print(log[-400:],flush=True)
    return p.stdout

def harvest(bench=False,compare=False,rounds=0):
    tree = Path(os.environ["RUST_TREE"]).resolve()
    env = dict(os.environ, CARGO_TARGET_DIR=str(target/"catalogue"))
    raw = run(2,"cargo","build","--offline","--locked","--config",'profile.dev.package."*".opt-level=0',
              "-p","exact-core-plan","--message-format=json", cwd=tree, env=env)
    items = [json.loads(line) for line in raw.splitlines()]
    libs = [Path(f) for i in items for f in i.get("filenames",[]) if f.endswith((".rlib",".so",".dylib"))]
    modules = ["exact_core_plan", "exact_plan", "exact_core", "exact_schema", "exact_core_data", "exact_core_eval", "libm"]
    args = sorted({f"-Ldependency={f.parent}" for f in libs})
    for name in modules:
        lib, = [f for f in libs if f.stem.split("-")[0]=="lib"+name]
        args.extend(["--extern",f"{name}={lib}"])
    if bench:
        from bench import benchmark
        return benchmark(work,tree,run,args)
    env["OUT_DIR"], = [i["out_dir"] for i in items if "out_dir" in i and "exact-core-plan" in i["package_id"]]
    src = (root/"oracle/harvest.rs").read_text().replace('"src/',f'"{tree}/engine/core-plan/src/')
    src = src.replace('"tests/',f'"{tree}/engine/core-plan/tests/')
    serde=next(f for f in libs if f.stem.split("-")[0]=="libserde_json")
    if compare or rounds:
        probe=src.replace("fn main() {","fn harvest_vectors() {")+"\n"+(root/"oracle/generated.rs").read_text()
        (work/"generated.rs").write_text(probe)
        run(2,"rustc","--edition=2021","-Copt-level=3",*args,"--extern",f"serde_json={serde}",
            "generated.rs","-L","abi","-lstatic=catalogue","-o","generated",env=env)
        rows=run(2,"./generated",str(rounds or 1000000))
        print(rows,flush=True)
        a,b=rows.splitlines()
        count,p,q=map(int,a.split()[1:])
        assert count==int(b.split()[1])==int(rounds or 1000000)
        evidence["rungs"]["2"][-1].update(seed="0x174cb562a0d39",plan_inputs=count,scene_inputs=count,
                plan_refused=p,scene_refused=q,text_inputs=count)
        if rounds: return
    (work/"harvest.rs").write_text(src)
    run(2,"rustc","--edition=2021",*args,"harvest.rs","-o","harvest",env=env)
    from flags import flags
    data=run(2,"./harvest")
    evidence["platform_comparison"]=(work/"platform.txt").read_text()
    flags_data=flags(tree,work,items,evidence,run if compare else None,args,env)
    if compare:
        from adapter.probe import probe as adapter_probe
        adapter_probe(work,tree,run,args,data,evidence)
    run(2,"rustc","--edition=2021",*args,"--extern",f"serde_json={serde}",
        root/"oracle/errors.rs","-o","errors",env=env)
    return data+flags_data+run(2,"./errors")

from join import join

from replay import tests

def main(mode):
    import provenance
    evidence.update(provenance.compiler(laser))
    evidence["snapshots"]=provenance.snapshots()
    if mode not in ("build","bench","harvest","regenerate"):
        provenance.linker()
    if mode not in ("all","replay","build","harvest","bench","differential","integrated","mutations","regenerate"):
        raise SystemExit("unknown check mode")
    vectors=root/"oracle/vectors.tsv"
    if mode=="harvest":
        print(harvest(),end="")
        return
    if mode=="mutations":
        from faults import mutations
        mutations(work,evidence)
        return
    src=join("../types.lsrk")
    evidence["source_sha256"]=hashlib.sha256(src.encode()).hexdigest()
    shutil.copy(root/"../types.lsrk",work)
    shutil.copy(root/"catalog.lsrk",work)
    run(1,laser,"check","catalog.lsrk")
    (work/"catalogue.lsrk").write_text(src)
    run(1,laser,"build","catalogue.lsrk","--release","--lean","--emit-abi","abi","--static-lib","abi/libcatalogue.a")
    if mode=="build": return
    if mode=="regenerate":
        import cache,matrix
        image=cache.regenerate(matrix.emit(work,run),run)
        (work/"schema.lsrk").write_text(image)
        print("Regenerated schema.lsrk in CARGO_TARGET_DIR/cp_catalogue")
        return
    if mode=="bench": return harvest(True)
    data=vectors.read_text()
    if mode!="replay":
        tree=Path(os.environ["RUST_TREE"]).resolve()
        evidence["rustc"]=run(None,"rustc","--version").strip()
        assert evidence["rustc"].split()[1]=="1.100.1"
        evidence["exact3"]=os.environ.get("EXACT3_PIN") or run(None,"git","rev-parse","HEAD",cwd=tree).strip()
        assert harvest(compare=True)==data, "reference vectors changed"
    evidence["vectors"]=len(data.splitlines())
    evidence["vectors_sha256"]=hashlib.sha256(data.encode()).hexdigest()
    suite=tests(data)
    (work/"tests.lsrk").write_text(src+suite)
    run(2,laser,"test","tests.lsrk")
    run(1,laser,"build","tests.lsrk","--target=wasm32","--lean","--release","-o","replay.wasm")
    print(run(2,"node",root/"oracle/wasm.js","replay.wasm",str(suite.count("pub fn test_"))))
    if mode=="replay": return
    ok=True
    # Two mutation workers and the two Cargo jobs have disjoint outputs.
    with ThreadPoolExecutor(max_workers=1) as pool:
        if mode in ("all","differential"):
            from faults import mutations
            seeded=pool.submit(mutations,work,evidence)
        if mode in ("all","integrated"):
            from adapter.integrate import integrated
            ok=integrated(work,tree,run,evidence)
        if mode in ("all","differential"):
            evidence["mutations"]=seeded.result()
    if evidence["compiler_sha256"] != provenance.compiler(laser)["compiler_sha256"]:
        raise RuntimeError("compiler changed during this run")
    if not ok: raise SystemExit("Rust integration failed, see evidence.json")

if __name__=="__main__":
    mode=sys.argv[1] if len(sys.argv)>1 else "all"
    try:
        main(mode)
    except BaseException as e:
        evidence["failure"]=str(e)
        raise
    finally:
        if mode in ("all","differential","integrated","mutations"):
            name="evidence.json" if mode=="all" else mode+".json"
            (root/name).write_text(json.dumps(evidence,indent=2)+"\n")
