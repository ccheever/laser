"""Access group runner. Share the lead's vector format and native comparison."""
import os, sys, re, json, shutil, platform, csv
from pathlib import Path
sys.path.insert(0,str(Path("../oracle").resolve()))
mode=sys.argv[1] if len(sys.argv)>1 else "check"
if mode=="bench": sys.argv[1]="test"
import group as g
from mutation import prepare
from group import S,run,laser,rust

def bench():
    ticks=(rust/"gpu/vulkan/src/timestamps.rs").read_text()
    (S/"conversion.rs").write_text(ticks[ticks.index("pub(super) fn convert_ticks"):].split("#[cfg(test)]")[0])
    shutil.copyfile("oracle/bench.rs",S/"bench.rs")
    run(["rustc","--edition=2024","-O",S/"bench.rs","-L",S,"-lstatic=unit","-o",S/"bench"],"benchmark-build")
    print(run([S/"bench"],"samples"))

def build():
    source="\n".join(Path(f).read_text() for f in files)
    shutil.copyfile("../shared.lsrk",S/"shared.lsrk")
    (S/"unit.lsrk").write_text(source)
    out=run([laser,"build",S/"unit.lsrk","--release","--lean","--emit-abi",S/"abi","--static-lib",S/"libunit.a"],"lean")
    yes,total=map(int,re.search(r"LEAN (\d+)/(\d+)",out).groups())
    binding=(S/"abi/unit.rs").read_text()
    entries=[]
    def inject(m):
        entries.append(m[1])
        return m[0]+'\n    if std::env::var("GV_BYPASS").as_deref()==Ok("'+m[1]+'"){return Ok(Default::default())}\n'
    binding=re.sub(r"(?m)^pub fn (gv_\w+)\([^\n]+\{",inject,binding)
    assert entries and len(entries)==source.count("@export_abi")
    (S/"bridge.rs").write_text(binding)
    run(["rustc","--edition=2024","--crate-type=rlib","--crate-name","bridge",S/"bridge.rs","-L",f"native={S}","-lstatic=unit","-o",S/"libbridge.rlib"],"bridge")
    return dict(approved=yes,total=total,residual=total-yes,sha256=g.hashlib.sha256(source.encode()).hexdigest()),entries

def wasm():
    src=(S/"replay.lsrk").read_text().replace("pub fn test_", "@export_abi\npub fn test_")
    (S/"portable.lsrk").write_text(src)
    stats=run([laser,"build",S/"portable.lsrk","--target=wasm32","--release","--lean","-o",S/"portable.wasm"],"wasm")
    passed=int(run(["node","../oracle/wasm.cjs",S/"portable.wasm"],"node"))
    assert passed==src.count("pub fn test_")
    return dict(passed=passed,lean=re.search(r"(\d+)/(\d+)",stats.split("LEAN ")[-1]).group())

def mutation(file):
    import csv
    name=Path(file).stem
    folder=S/("seed_"+name)
    folder.mkdir(exist_ok=True)
    for f in files: shutil.copyfile(f,folder/f)
    shutil.copyfile("../shared.lsrk",folder/"shared.lsrk")
    command=('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cat '+
             ' '.join(files)+' "$S/guards" > mutated.lsrk && "$LASER" build mutated.lsrk --release --lean --static-lib libmut.a && cc "$S/sweep.o" libmut.a -lm -o compare && ./compare')
    table=S/(name+".tsv")
    table.unlink(missing_ok=True)
    run(["kmutate",folder/file,"--root",folder,"--jobs","2","--timeout","120","--run",command,"--out",table],"mutate-"+name,(0,1))
    with table.open() as f: rows=list(csv.DictReader(f,delimiter="\t"))
    bad=[r for r in rows if r["result"]!="refused"]
    print(file,len(rows),bad,flush=True)
    assert rows
    return dict(total=len(rows),refused=len(rows)-len(bad),survivors=bad)

files=Path("join.txt").read_text().splitlines()
if mode=="bench":
    build()
    bench()
else:
    version=run([laser,"--version"],"compiler")
    pin=re.search("git=([a-f0-9]+)",version)[1]
    assert pin==os.environ["K_PIN"]
    data=dict(compiler=pin,exact3=os.environ["EXACT3_PIN"],host=platform.system()+" "+platform.machine(),rustc=run(["rustc","--version"],"rustc").strip())
    data["lean"],entries=build()
    data["native"]=g.native(entries)
    data["replay"]=g.replay(entries)
    report=json.loads((S/"arms.log").read_text())
    assert len(report["entries"])==1 and report["entries"][0]["status"]=="complete"
    data["wasm"]=wasm()
    if mode in ("test","record"): sys.exit(0)
    prepare(S,run)
    data["mutations"]={f:mutation(f) for f in files}
    with open("mutation-survivors.tsv") as f:
        expected=list(csv.DictReader(f,delimiter="\t"))
    keys=("file","line","was","became","source")
    def key(r): return tuple(r[k] for k in keys)
    found=[r for row in data["mutations"].values() for r in row["survivors"]]
    assert all(r["reason"] for r in expected) and all(r["result"]=="SURVIVED" for r in found)
    assert sorted(map(key,expected))==sorted(map(key,found)),found
    data["commands"]=g.commands
    Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
