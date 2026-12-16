import artifacts
import driver
import frames
import copies
import engine
import exgl
import adapter
import replay
import json, os, platform, re, subprocess, sys
from pathlib import Path

import collections, shutil
import mutations
s,r,target=[Path(os.environ[k]).resolve() for k in ("S","R","CARGO_TARGET_DIR")]
laser = os.environ["LASER"]
compiler_dir=Path(shutil.which(laser)).resolve().parent
def head(tree):
    return subprocess.check_output(["git","-C",tree,"rev-parse","HEAD"],text=True).strip()
pin=head(r.parents[1]) if (r.parents[1]/".git").exists() else os.environ["EXACT3_PIN"]
e=dict(host=platform.platform(),rust=pin,compiler=os.environ["K_PIN"],runs=[])
import snapshots
e["base"]=snapshots.check()

def check_join(body):
    names=re.findall(r"^(?:pub )?(?:fn|const|record|sum|owner) (\w+)",body,re.M)
    duplicates=[n for n,k in collections.Counter(names).items() if k>1]
    if duplicates: sys.exit("Duplicate declarations "+str(duplicates))

def run(*args, reject=False):
    args = list(map(str,args))
    if args[0]==laser and args[1] in ("build","verify","test"):
        check_join(Path(args[2]).read_text())
    if "--target=wasm32" in args:
        args+=["--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576"]
    cmd = " ".join(args).replace(laser,"$LASER").replace(str(s),"$S").replace(str(r.parents[1]),"$RUST_TREE")
    p = subprocess.run(args,capture_output=True,text=True)
    out = p.stdout + p.stderr
    e["runs"].append(dict(command=cmd,exit=p.returncode))
    if p.returncode != int(reject):
        sys.exit(cmd+"\n"+out[-3500:])
    return p.stdout

e["rustc"]=run("rustc","--version").strip()
if e["rustc"].split()[1]!="1.100.1":
    sys.exit("Use the toolchain pinned in rust-toolchain.toml")
e["compiler_command"]="K_PIN"

def test(body, name, reject=False):
    file = s/(name+".lsrk")
    file.write_text(body)
    args=["--pilot-fuel","200000000"] if name=="geometry" else []
    report=json.loads(run(laser,"test",file,*args,"--json","--native-timeout-ms","3600000",reject=reject))
    entries=report["entries"]
    if (report["test_report_version"]!=2 or report["entry_errors"] or report["fuel_exhausted"]
        or [entry["path"] for entry in entries]!=[str(file)] or entries[0]["status"]!="complete"
        or set(report["arms"])!={"native-o3","native-asan-ubsan","pilot"}):
        sys.exit(f"Incomplete test run {name} {str(report)[:1000]}")
    tests=entries[0]["tests"]
    counts=collections.Counter(case["status"] for case in tests)
    passed,total=report["passed"],len(tests)
    if (not total or counts["passed"]!=passed or counts["failed"]!=report["failed"]
        or passed+report["failed"]!=total or bool(report["failed"])!=reject or report["ok"]==reject):
        sys.exit(f"Unexpected result {name} {str(report)[:1000]}")
    e["runs"][-1].update(passed=passed,total=total,mutation=reject,report_version=2)
    print(f"{name} {passed}/{total} passed")


portable = "\n".join(Path(x+".lsrk").read_text() for x in ("lib","destination"))
src = mutations.read(*mutations.GEOM)
replay.fixture(s,r)
reference=(r/"src/gpu_blur.rs").read_text()
assert reference.count("(-kd * kd * inv_two_sigma_sq).exp()")==1
(s/"tiles_reference.rs").write_text(reference.replace("(-kd * kd * inv_two_sigma_sq).exp()","painter_math_reference::exp(-kd * kd * inv_two_sigma_sq)"))
(s/"private.rs").write_text(f'''#[path="{r}/src/glyph.rs"] mod private_glyph;
#[path="{r}/src/path.rs"] mod private_path;
#[path="{r}/src/raster.rs"] mod private_raster;
use private_raster::{{SparseStripMask,rasterize}};
#[path="{r}/src/blur.rs"] mod private_blur;
#[path="{s}/tiles_reference.rs"] mod private_tiles;
''')
k = s/"painter.lsrk"
k.write_text(src)
v = run(laser,"verify",k,"--lean")
print(v[-300:])
a,n = map(int,re.search(r"(\d+)/(\d+) sites Lean-certified",v).groups())
e["rung1"] = dict(approved=a,residual=n-a)
run(laser,"build",k,"--lean","--release","--emit-abi",s/"abi","--static-lib",s/"libgp.a")
target=s/"stock-target"
artifacts.build(run,target,r/"Cargo.toml")
artifacts.build(run,target,"oracle/math/Cargo.toml")
math_ref=artifacts.artifacts['painter_math_reference']
math_deps=["--extern","painter_math_reference="+str(math_ref),"-L","dependency="+str(artifacts.artifacts["libm"].parent)]
ops = (r/"src/lib.rs").read_text().split("pub enum CompositeOp {")[1].split("}")[0]
(s/"ops.rs").write_text("const OPS: &[CompositeOp] = &["+ops+"];")
run("rustc",*math_deps,"--edition=2024","-O","oracle/main.rs","--extern","exact_gpu_device="+str(artifacts.device()),"--extern",
    "exact_gpu_painter="+str(target/"release/libexact_gpu_painter.rlib"),"-L",
    "dependency="+str(artifacts.device().parent),"-L",s,"-lstatic=gp","-o",s/"oracle")
if sys.argv[1:] == ["bench"]:
    run("cc","-O2","oracle/peak.c","-o",s/"peak")
    raw = run(s/"oracle","bench")
    print(raw)
    Path("oracle/bench.csv").write_text(raw)
    memory = "mode,checksum,process_peak_kib\n"
    for mode in ("rust_memory","k_memory"):
        memory += run(s/"peak",s/"oracle",mode)
    print(memory)
    Path("oracle/memory.csv").write_text(memory)
    sys.exit(0)
vectors = run(s/"oracle")
tests = "\npub fn test_gp_ops() -> bool:\n\tfacets no_gc\n"
for line in vectors.splitlines():
    tag,i,u,d = line.split()
    tests += f"\tif gp_unbounded({i})!={u}: return false\n"
    tests += f"\tif gp_reads_destination({i})!={d}: return false\n"
tests += "\treturn true\n"
test(portable+tests,"replay")
seeds = [("op==2 ","op==3 "),("op>=12","op>=13")]
for i,(before,after) in enumerate(seeds):
    assert src.count(before)==1
    test(portable.replace(before,after)+tests,f"seed{i}",True)
e["rung2"] = dict(vectors=len(vectors.splitlines()),mutations=len(seeds),arms=3)
Path("oracle/vectors.txt").write_text(vectors)
wasm = s/"portable.lsrk"
wasm.write_text(portable)
run(laser,"build",wasm,"--lean","--release","--target=wasm32","-o",s/"painter.wasm")
print(run("node","oracle/wasm.js"))
e["wasm"] = len(vectors.splitlines())
data=run(s/"oracle","geometry").replace(" \n"," []\n")
Path("oracle/geometry.txt").write_text(data)
lines=data.splitlines()
# Keep the original numbered fault fixtures stable as we add edge cases.
special_sigma=("8 0 0 7fc00000 ","8 0 0 7f800000 ","8 0 0 ff800000 ")
lines.sort(key=lambda x:5 if x.startswith(special_sigma) else 4 if int(x.split()[0])>=19 else 3 if x.startswith("2 99 ") else 0 if int(x.split()[0])<3 else 1 if int(x.split()[0])<8 else 2)
cases=list(replay.generate("\n".join(lines)))
body=src+"\n"+Path("oracle/replay.lsrk").read_text()
test(body+"\n".join(cases),"geometry")
e["rung2"]["geometry"]=len(cases)
# Give Lean one replay entry per mode so it can check the loop cutpoints.
# The same rows drive the full native dispatcher and the Wasm entries.
modes={int(line.split()[0]) for line in lines}
joined,names=mutations.focus(mutations.geometry(modes,lines))
assert len(names)==len(cases)
(s/"geometry_wasm.lsrk").write_text(joined)
run(laser,"build",s/"geometry_wasm.lsrk","--lean","--release","--target=wasm32","-o",s/"geometry.wasm")
run("node","oracle/engine_wasm.js",len(cases),"geometry")
e["rung2"]["geometry_wasm"]=len(cases)
e["wasm"]+=len(cases)
assert lines[384].startswith("18 ") and lines[386].startswith("2 99 ")
for j,(old,new,idx) in enumerate([
    ("index: base+size/2","index: base+(size+1)/2",next(i for i,row in enumerate(lines) if row.startswith("29 0 0 000000050000000900000006"))),
    ("half<=gp_zero","half<gp_zero",next(i for i,row in enumerate(lines) if row.startswith("27 "))),
    ("left=left-n","left=left",0),
    ("gp_tol2: f32=0.000244140625","gp_tol2: f32=0.25",7),
    ("sum.y+err+f","gp_z",40),
    ("t.a*p.x+t.c*p.y","t.a*p.x-t.c*p.y",3),
    ("if turn>gp_zero","if turn<gp_zero",59),
    ("if i+1==segments: b=","if i==0: b=",98),
    ("winding&1","winding&0",113),
    ("clamped*gp_float(255)","clamped*gp_float(254)",112),
    ("s.y==y and s.x+s.width==x","false and s.x+s.width==x",112),
    ("alpha, x:))+127)/255","alpha, x:))+0)/255",145),
    ("gp_max(a: s.x, b: r.x)","s.x",142),
    ("3*(d/2+1)\n\tvar verbs","2*(d/2+1)\n\tvar verbs",146),
    ("if sigma<gp_two:", "if sigma<gp_one:",161),
    ("sum/size","sum/(size+gp_one)",163),
    ("sum=sum+(gp_d1+gp_d1)*w","sum=sum+gp_d1*w",170),
    ("if column:","if not column:",181),
    ("src[52]&65535","src[52]&255",188),
    ("if mode==1: r=gp_intersect","if mode==0: r=gp_intersect",190),
    ("depth=depth-1","depth=0",195),
    ("factor=gp_lo(a: factor,b: side/sum)","factor=gp_one",197),
    ("return -gp_one","return gp_one",203),
    ("sine: c, cosine: -s","sine: c, cosine: s",229),
    ("x+f64_to_f32(i32_to_f64(bx))","x",336),
    ("size*through","size*under",347),
    ("keys[at+1]==gid","true",336),
    ("a*as_u32(coverage)+127","a*as_u32(coverage)+0",358),
    ("if not nonzero: continue","if nonzero: continue",375),
    ("return total/(hi-lo)","return area/(hi-lo)",384),
    ("return sign*rest","return sign",385),
    ("k: square/denom","k: square",386),
    ("if sigma<=gp_half:", "if sigma<gp_half:",next(i for i,row in enumerate(lines) if row.startswith("7 0 0 000000083f000000"))),
    ("sigma<=gp_limit","sigma<gp_limit",389),
    ("width>0 and height>0 and height-1>(gp_unavailable-width)/width","false and height>0 and height-1>(gp_unavailable-width)/width",388),
    ("gp_norm(m)<=limit*limit","gp_norm(m)<limit*limit",391),
    ("v.tag>=2 and v.tag<=4","v.tag>=3 and v.tag<=4",393),
    ("if sigma!=sigma: return 0","if sigma!=sigma: return 1",next(i for i,row in enumerate(lines) if row.startswith(special_sigma[0]))),
    ("let w=f64_from_bits(base_exp(f64_to_bits(-kd*kd*inv)))","let w=gp_z",394),
]):
    assert body.count(old)==1,old
    mode=int(lines[idx].split()[0])
    focused=mutations.geometry({mode},[lines[idx]])
    assert old in focused
    test(mutations.focus(focused.replace(old,new))[0],f"geom_seed{j}",True)
    e["rung2"]["mutations"]+=1
exgl.check(s,r,target,run,test,e,laser)
engine.check(s,r,target,run,test,e,laser)
copies.check(s,r,target,run,test,e,laser)
driver.check(s,r,target,run,test,e,laser)
import sweep_hashes
e['mutation_sweeps']=sweep_hashes.verify()
import extended
extended.check(s,r,target,run,test,e,laser,math_deps)
if platform.system()=='Linux' and shutil.which('vulkaninfo'):
    info=subprocess.run(['vulkaninfo','--summary'],capture_output=True,text=True)
    e['vulkan']=dict(exit=info.returncode,devices=[
        line.strip() for line in info.stdout.splitlines()
        if line.strip().startswith(('deviceType','deviceName','driverInfo','apiVersion'))])
adapter.integrate(s,r,run,e)
extended.verify_adapter(s,r,target,run,e)
frames.compare(s,r,target,run,e)
e["totals"] = dict(
    vectors=e["rung2"]["vectors"]+e["rung2"]["geometry"]+sum(e[k]["vectors"] for k in ("engine","copies","exgl","driver")),
    rejected_mutations=sum(x.get("mutation",False) for x in e["runs"]),
    wasm=e["wasm"]+sum(e[k]["wasm"] for k in ("engine","copies","exgl","driver")),
    frames=sum(x["frames"] for x in e["frames"]),
    wire_bytes=sum(x["bytes"] for x in e["frames"]))
Path("evidence.json").write_text(json.dumps(e,indent=2)+"\n")
if not e["integration_match"]:
    sys.exit(1)
