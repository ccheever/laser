import os, sys, json, shutil
from pathlib import Path
sys.path.insert(0,str(Path("../oracle").resolve()))
mode=sys.argv[1] if len(sys.argv)>1 else "check"
if mode=="bench": sys.argv[1]="test"
import group as g
from group import run, S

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
        g.main()
        data=json.loads(Path("evidence.json").read_text())
    else: data={}
    extra.extra(data,mode)
    if mode=="check":
        data["extended_mutations"]={p:extra.sweep(p) for p in Path("join.txt").read_text().splitlines()[1:]}
        import integrate
        data["integration"]=integrate.integrated()
        data["commands"]=g.commands
        Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
