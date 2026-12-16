"""Use the lead's harness with the complete admission join and a second vector set."""
import csv, hashlib, json, os, platform, re, shutil, sys
from pathlib import Path

root = Path.cwd()
sys.path.insert(0, str(root.parent / "oracle"))
mode = sys.argv[1] if len(sys.argv)>1 else "check"
sys.argv[1:] = ["record" if mode=="record" else "check"]
import group as g

work = g.S / "work"
work.mkdir(exist_ok=True)
(work.parent/"oracle").mkdir(exist_ok=True)
shutil.copyfile("../oracle/compare.in", work.parent/"oracle/compare.in")
files = Path("join.txt").read_text().splitlines()
providers = ["../vendor/device/types.lsrk", "../core/convert.lsrk"]
prefix = "\n".join(Path(p).read_text().replace("@export_abi\n","").replace("pub fn ","fn ") for p in providers)
code = prefix+"\n"+"\n".join(Path(p).read_text() for p in files)
(work/"wide.lsrk").write_text(code)
g.group = "wide"
oracle = work/"oracle"
shutil.copytree("oracle",oracle,dirs_exist_ok=True)
(oracle/"stage.py").write_text(Path("oracle/stage.py").read_text().replace("def stage(","def initial(")+'''
def stage(crate):
    text=initial(crate)
    fixture=(crate/"tests/support/preflight_tests.rs").read_text()
    fixture=fixture[fixture.index("fn limits()"):fixture.index("#[test]")]
    inline=(crate/"src/preflight/limits.rs").read_text()
    fixture+="use exact_gpu_manifest::vulkan::StageInterface;"+inline[inline.index("fn f16_artifact()"):inline.index("    #[test]")]
    text+=Path("oracle/extended.in").read_text()
    text+="mod fixtures { use super::*;"+fixture.replace("fn ","pub fn ")+"}"
    return text
''')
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
if mode in ("check","sweep","record"):
    from sweep import sweep
    data["mutations"]=sweep(g,files,prefix,entries)
data["commands"]=g.commands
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
