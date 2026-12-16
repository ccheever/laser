"""Use the lead's harness with the complete admission join and a second vector set."""
import csv, json, os, platform, re, shutil, sys
from pathlib import Path

root = Path.cwd()
sys.path.insert(0, str(root.parent / "oracle"))
mode = sys.argv[1] if len(sys.argv)>1 else "check"
assert mode in ("record","check","bench","test")
sys.argv[1:] = ["record" if mode=="record" else "check"]
import group as g

work = g.S / "work"
work.mkdir(exist_ok=True)
(work.parent/"oracle").mkdir(exist_ok=True)
shutil.copyfile("../oracle/compare.in", work.parent/"oracle/compare.in")
files = Path("join.txt").read_text().splitlines()
providers = ["../vendor/base/006/radix.lsrk", "../vendor/device/types.lsrk", "../core/convert.lsrk"]
prefix = "\n".join(Path(p).read_text().replace("@export_abi\n","").replace("pub fn ","fn ") for p in providers)
prefix+="\n"+Path("../vendor/manifest/hash.lsrk").read_text().split("@export_abi",1)[0]
code = prefix+"\n"+"\n".join(Path(p).read_text() for p in files)
(work/"wide.lsrk").write_text(code)
g.group = "wide"
oracle = work/"oracle"
shutil.copytree("oracle",oracle,dirs_exist_ok=True)
(oracle/"guards.lsrk").write_text(Path("oracle/guards.lsrk").read_text()+Path("oracle/more_guards.lsrk").read_text())
saved = root/"oracle/expanded"
if saved.exists(): shutil.copyfile(saved,oracle/"vectors")
os.chdir(work)
compiler=g.run([g.laser,"--version"],"version").split("git=")[1].split()[0]
assert compiler==os.environ["K_PIN"]
data=dict(compiler=compiler,exact3=os.environ["EXACT3_PIN"],host=platform.system()+" "+platform.machine(),
          rustc=g.run(["rustc","--version"],"rustc").strip())
data["lean"],entries=g.build()
data["native"]=g.native(entries)
data["replay"]=g.replay(entries)
report=json.loads((g.S/"arms.log").read_text())
assert report["ok"] and [e["status"] for e in report["entries"]]==["complete"]
if mode=="record": shutil.copyfile(oracle/"vectors",saved)
os.chdir(root)
if mode in ("check","record"):
    wasm=g.S/"replay.wasm"
    log=g.run([g.laser,"build",g.S/"replay.lsrk","--target=wasm32","--release","--lean","-o",wasm],"wasm-build")
    approved,total=map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
    passed=int(g.run(["node","../oracle/wasm.cjs",wasm],"wasm-replay"))
    assert passed==report["passed"]
    data["wasm"]=dict(approved=approved,total=total,residual=total-approved,passed=passed)
    from integrated import integrated
    data["integration"]=integrated(g)
    from sweep import sweep
    data["mutations"]=sweep(g,files,prefix,entries)
    data["commands"]=g.commands
    observed=sorted((file,r["line"],r["was"],r["became"],r["source"]) for file,run in data["mutations"].items()
                    for r in run["survivors"])
    expected=[]
    with open("mutation-survivors.tsv") as f:
        for r in csv.DictReader(f,delimiter="\t"):
            assert r["reason"]
            expected.append(tuple(r[k] for k in ("file","line","was","became","source")))
    assert observed==sorted(expected),(observed,expected)
    Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
if mode=="bench":
    unit=g.S/"bench.rs"
    limits=(g.rust/"gpu/vulkan/src/preflight/limits.rs").read_text()
    footprint=limits[limits.index("pub(super) fn footprint"):limits.index("pub(super) fn binding")]
    unit.write_text((root/"oracle/bench.in").read_text()+footprint.replace("pub(super) ",""))
    libs=[json.loads(line) for line in (g.S/"cargo.log").read_text().splitlines() if line.startswith("{")]
    paths=[Path(p) for x in libs for p in x.get("filenames",[]) if p.endswith(".rlib")]
    device=next(p for p in paths if p.name.startswith("libexact_gpu_device"))
    args=["rustc","--edition=2024","-O",unit,"--extern",f"exact_gpu_device={device}",
          "-L",f"native={g.S}","-lstatic=unit","-o",g.S/"bench"]
    for folder in sorted({p.parent for p in paths}): args+=["-L",f"dependency={folder}"]
    g.run(args,"bench-build")
    import resource
    # Measure just the paired process, independently of previous build children.
    print(g.run(["python3","-c","import subprocess,resource,sys;subprocess.run([sys.argv[1]],check=True);print('maxrss',resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)",g.S/"bench"],"timing"))
