"""Replay the changed adapter entry points on the original observations."""
from pathlib import Path
import sys,os,json,hashlib,subprocess,csv,shutil
working=Path.cwd()
if "GEOMETRY_ROOT" in os.environ: os.chdir(os.environ["GEOMETRY_ROOT"])
sys.path.insert(0,"oracle")
from check import build,root,run,laser,evidence,wasm_linker
from laser_tests import complete
from seam_build import accepted

group=root/"geometry"
vectors=group/"oracle/vectors.txt"
stage,mode=sys.argv[1:]
source=group/"seams"/(stage+".lsrk")
if mode in ("fast","full"): source=working/"seams"/source.name

def replay():
    probe=(group/"oracle/replay.lsrk").read_text()
    helpers=[]
    for module,name in (("body","body_loan"),("proxy","proxy")):
        text=Path("shared/check_"+module+".lsrk").read_text()
        helpers.append(text[text.index("fn "+name+"("):text.index("pub fn test_")].replace("fn "+name+"(","fn p3_obs_"+name+"("))
    helpers.append((group/"oracle/seams/accepted.lsrk").read_text())
    for old,new in [
        ("p3_geo_place(frame:, origin: local.t, q:)","p3_geo_accepted_place(frame:, s:, body: p3_obs_body(pose: local, rot: q))"),
        ("p3_geo_len(frame:, s:)","p3_geo_accepted_len(frame:, s:)"),
        ("p3_capsule_travel(frame: a,","p3_obs_travel(frame: a,"),
        ("let axis=p3_local_plane(pose:, relative: pose,", """let body=p3_obs_body(pose:, rot: gm_identity())
	let child=p3_obs_proxy(key: 4, root: body.id)
	let axis=p3_geo_accepted_plane(child:, body:, relative: pose,"""),
        ("p3_authored_support(frame:, s:, part: 0, axis:)","p3_geo_accepted_support(child:, body:, relative: pose, offset:, origin: centre, n:, frame:, s:, part: 0)"),
        ("let best=p3_sweep_pick(","""if not p3_obs_generations(): return 711
		let none=p3_geo_ranked(frame: a, s: sa, shape: b, points: sb, scan:, request:, axes: axes.as_slice().take(0), winner: p3_region_begin(), edit hits: hits.as_mut_slice().take_mut(0))
		if none.count!=0 or none.share!=1.0 or none.time!=f32_from_bits(0xff800000): return 712
		let best=p3_geo_ranked("""),
        ("axes: axes.as_slice(), ranks: ranks.as_slice(), edit poly: poly.as_mut_slice(), edit buffer: buffer.as_mut_slice(), edit hits:", "axes: axes.as_slice(), winner: p3_obs_rank(scan:, ranks: ranks.as_slice()), edit hits:")]:
        assert probe.count(old)==1,old
        probe=probe.replace(old,new)
    probe="\n".join([*helpers,probe])
    if stage=="accepted": return accepted(probe,source.parent)+"\n"+probe
    from visit_check import visits
    return visits(source,probe)

def wasm(code,debug):
    wasm_linker()
    (build/"row.lsrk").write_text(code)
    run(laser,"build","row.lsrk","--lean","--target=wasm32","--dev" if debug else "--release","-o","row.wasm")
    count=int(run("node",root/"oracle/group.mjs","row.wasm",vectors,"p3_probe_geometry"))
    assert count==len(vectors.read_text().splitlines())
    return count

def three(code):
    tests=[]
    for line in vectors.read_text().splitlines():
        name,data=line.split()
        if name in ("schema","table","footprint"): continue
        literal="".join(f"\\x{v:02x}" for v in bytes.fromhex(data))
        tests.append(f'pub fn test_row_{len(tests)}() -> bool:\n\tfacets fuel\n\treturn p3_probe_geometry(b"{literal}")==0')
    (build/"rowtest.lsrk").write_text(code+"\n"+"\n".join(tests))
    doc=complete(json.loads(run(laser,"test","rowtest.lsrk","--native-timeout-ms","3600000","--json")),"rowtest.lsrk")
    assert doc["passed"]==len(tests)
    return len(tests)

def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()

def sweep(code):
    files=[source,vectors,Path(__file__),Path("geometry/oracle/seam_build.py"),Path("mesh/oracle/exchange.py"),
           *(Path("oracle")/p for p in ("group.mjs","check.py","join.py","contact_arenas.py","laser_tests.py"))]
    if stage!="accepted": files.extend([Path("geometry/oracle/visit_check.py"),Path("geometry/oracle/specialize.py")])
    inputs=dict(closure=hashlib.sha256(code.encode()).hexdigest(),compiler=run(laser,"--version").strip(),
                files={f.name:digest(f) for f in files})
    path=group/(stage+"-sweep.json")
    saved=json.loads(path.read_text()) if path.exists() else {}
    if saved.get("inputs")!=inputs:
        assert mode=="mutate","changed "+stage+" inputs"
        folder=build/("sweep-"+stage)
        work=folder/"input/seams"
        work.mkdir(exist_ok=True,parents=True)
        shutil.copyfile(source,work/source.name)
        driver='P3_BUILD="$PWD" python3 -B "$GEOMETRY_ROOT/geometry/oracle/seam_check.py" '+stage+' '
        cmd=["kmutate","seams/"+source.name,"--root",".","--max","8","--jobs","2","--fast",driver+"fast","--run",driver+"full","--out",str(folder/"report.tsv")]
        proc=subprocess.run(cmd,cwd=work.parent,env=dict(os.environ,GEOMETRY_ROOT=str(root)),capture_output=True,text=True)
        report=(proc.stdout+proc.stderr).replace(str(folder),"$SWEEP")
        print(report,flush=True)
        assert proc.returncode in (0,1)
        saved=dict(inputs=inputs,command=cmd[:-2],report=report,rows=list(csv.DictReader((folder/"report.tsv").read_text().splitlines(),delimiter="\t")))
        path.write_text(json.dumps(saved,indent=2)+"\n")
    assert len(saved["rows"])==8
    with (group/"mutation-survivors.tsv").open() as f:
        exempt={(r["file"],r["line"],r["was"],r["became"]) for r in csv.DictReader(f,delimiter="\t") if r["reason"]}
    for row in saved["rows"]:
        assert row["file"]=="seams/"+source.name
        if row["result"]!="refused":
            assert row["result"]=="SURVIVED" and ("geometry/"+row["file"],row["line"],row["was"],row["became"]) in exempt,row
    return digest(path)

code=replay()
if mode=="fast": print(wasm(code,True))
elif mode=="full": print(three(code))
elif mode=="control": print(wasm(code,True))
else:
    evidence["sweep_sha256"]=sweep(code)
    if mode=="verify":
        evidence.update(wasm_vectors=wasm(code,False),three_arm_tests=three(code))
        print(stage,evidence["wasm_vectors"],evidence["three_arm_tests"],flush=True)
        (group/(stage+".json")).write_text(json.dumps(evidence,indent=2)+"\n")
