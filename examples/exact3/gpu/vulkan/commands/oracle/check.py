import os, sys, json, shutil, re
from pathlib import Path
sys.path.insert(0,str(Path("../oracle").resolve()))
mode=sys.argv[1] if len(sys.argv)>1 else "check"
if mode=="bench": sys.argv[1]="test"
import group as g
from group import run, S

def vendor():
    root=Path("../../../base/snapshot")
    if not root.exists() and "LANE_ROOT" in os.environ:
        root=Path(os.environ["LANE_ROOT"])/"laser/examples/exact3/base/snapshot"
    current=max(p for p in root.iterdir() if p.name.isdigit())
    checked={}
    for path in sorted(Path("../vendor/base").glob("*/**/*.lsrk")):
        ref=current/Path(*path.parts[4:])
        assert path.read_bytes()==ref.read_bytes(),(path,ref)
        checked[str(path)]=current.name
        print("Base snapshot",current.name,path,flush=True)
    assert checked
    return checked

def bench():
    g.build()
    args=["cargo","build","--offline","--locked","--release","--manifest-path",g.rust/"gpu/Cargo.toml",
          "-p","exact-gpu-vulkan","--message-format=json"]
    ash=next(a["filenames"][0] for a in map(json.loads,run(args,"dependencies").splitlines())
             if a.get("target",{}).get("name")=="ash" and "filenames" in a)
    deps={Path(f).parent for a in map(json.loads,(S/"dependencies.log").read_text().split("\n\n")[0].splitlines()) for f in a.get("filenames",[]) if f.endswith(".rlib")}
    paths=[f"-Ldependency={d}" for d in sorted(deps)]
    render=(g.rust/"gpu/vulkan/src/render.rs").read_text()
    (S/"viewport.rs").write_text(render[render.index("fn viewport("):render.index("/// What a draw reads")])
    shutil.copyfile("oracle/bench.rs",S/"bench.rs")
    run(["rustc","--edition=2024","-O",S/"bench.rs","--extern",f"ash={ash}",*paths,
          "-L",S,"-lstatic=unit","-o",S/"bench"],"bench-build")
    print(run([S/"bench"],"samples"))
    if Path("/proc/self/status").exists():
        for arm in ("idle","rust","k"):
            print(run([S/"bench",arm],"memory-"+arm).strip())

if mode=="bench": bench()
else:
    import extra
    if mode=="check":
        verified=vendor()
        version=run([g.laser,"--version"],"compiler").strip()
        assert "git="+os.environ["K_PIN"] in version
        g.main()
        data=json.loads(Path("evidence.json").read_text())
        data["laser"]=version
        (S/"portable.lsrk").write_bytes(extra.fault.test_exports((S/"replay.lsrk").read_bytes()))
        run([g.laser,"build",S/"portable.lsrk","--target=wasm32","--release","--lean","-o",S/"portable.wasm"],"base-wasm")
        data["replay"]["wasm"]=int(run(["node","../oracle/wasm.cjs",S/"portable.wasm"],"base-node"))
        assert data["replay"]["wasm"]==data["replay"]["tests"]
    else: data={}
    extra.extra(data,mode)
    if mode=="check":
        data["extended_mutations"]={p:extra.sweep(p) for p in Path("join.txt").read_text().splitlines()[1:]}
        import qualify
        data["base_snapshots"]=verified
        entries=data["native"]["bypasses_refused"]+data["extended"]["bypasses_refused"]
        data["generated"]=qualify.check(entries)
        import graph
        result=graph.build()
        data["manifest_graph"]={"sources":int(re.search(r"Joining (\d+) sources",result)[1])}
        sites=re.findall(r"LEAN (\d+)/(\d+)",result)
        for target,(a,t) in zip(("native64","wasm32"),sites,strict=True):
            data["manifest_graph"][target]=dict(approved=int(a),total=int(t),residual=int(t)-int(a))
        import integrate
        data["integration"]=integrate.integrated()
        data["commands"]=g.commands
        data["totals"]={key:sum(data[unit][key] for unit in ["replay","extended_replay"]) for key in ["vectors","tests","wasm"]}
        all_sweeps=[data["mutations"],*data["extended_mutations"].values()]
        for key in ("seeded","refused"):
            data["totals"][key]=sum(report[key] for report in all_sweeps)
        data["totals"]["bypasses_refused"]=sum(len(data[k]["bypasses_refused"]) for k in ("native","extended"))
        print("Observed",data["totals"],"rung 3",data["integration"]["rung3"],flush=True)
        Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
