"""Compare query packets by word and sweep only the new delivery code."""
import csv,hashlib,json,os,re,shutil,subprocess,sys
from pathlib import Path
copy=Path.cwd()
if "PACKET_ROOT" in os.environ: os.chdir(os.environ["PACKET_ROOT"])
sys.path.insert(0,"oracle")
from check import root,build,run,laser,wasm_linker,evidence
from laser_tests import complete
from join import library
from specialize import specialize

group=root/"geometry"
source=Path(os.environ.get("PACKET_SRC",group/"retained"))
probe_file=Path(os.environ.get("PACKET_PROBE",group/"oracle/retained/probe.lsrk"))
vectors=group/"oracle/vectors.txt"
result=Path(os.environ.get("PACKET_RESULTS",group))
def program(folder):
    ctor=Path("vendor/game/physics/core/query/geometry.lsrk").read_text().split("fn pc_has(")[0]
    probe=Path("geometry/oracle/replay.lsrk").read_text()
    probe=probe.replace("p3_query_reach(frame: basis,","p3_geo_query_extent(frame: basis,")
    for marker,test in [
        ("if visit.mode!=1 or visit.next!=1: return 307","if not p3_gt_packet_end(frame:, s:, pose:, area:): return 602"),
        ("if not p3_query_finite(xyz.as_slice().take(n)): return 309","if not p3_gt_core_packet(d:, frame:, s:, pose:, area:, i:, core:): return 600"),
        ("if visit.mode!=2 or visit.next!=node+1: return 318","\tif not p3_gt_sheet_packet(d:, frame: a, s: sa.as_slice(), pose:, area:, start:, next: visit.next, cursor:): return 601")]:
        assert probe.count(marker)==1
        probe=probe.replace(marker,marker+"\n\t"+test)
    deps=set(re.findall(r"\b(pc_\w+)\(",ctor))-set(re.findall(r"fn (pc_\w+)\(",ctor))
    body=library(groups="rotation convex mesh geometry".split(),extra=probe+" ".join(name+"(" for name in sorted(deps)))
    return "\n".join([body,ctor,specialize(ctor),(folder/"packet.lsrk").read_text(),probe_file.read_text(),probe])

def wasm(code,release):
    (build/"delivery.lsrk").write_text(code)
    wasm_linker()
    run(laser,"build","delivery.lsrk","--lean","--target=wasm32","--release" if release else "--dev","-o","delivery.wasm")
    count=int(run("node",root/"oracle/group.mjs","delivery.wasm",vectors,"p3_probe_geometry"))
    assert count==len(vectors.read_text().splitlines())
    return count

def arms(code):
    cases=[]
    for row in vectors.read_text().splitlines():
        label,data=row.split()
        if label not in ("query","mesh_contact","shadow","sweep"): continue
        value="".join(f"\\x{b:02x}" for b in bytes.fromhex(data))
        cases.append(f'pub fn test_delivery_{len(cases)}() -> bool:\n\tfacets fuel\n\treturn p3_probe_geometry(b"{value}")==0')
    (build/"deliveries.lsrk").write_text(code+"\n"+"\n".join(cases))
    tests=complete(json.loads(run(laser,"test","deliveries.lsrk","--native-timeout-ms","3600000","--json")),"deliveries.lsrk")
    assert tests["passed"]==len(cases)
    return tests["passed"]

def hashfile(p): return hashlib.sha256(p.read_bytes()).hexdigest()

def sweep(code,mode):
    base=build/"delivery-sweep"
    scripts=[Path(__file__),Path(__file__).with_name("specialize.py"),root/"oracle/check.py",
             root/"oracle/join.py",root/"oracle/contact_arenas.py",root/"oracle/group.mjs",
             root/"oracle/laser_tests.py",probe_file,source/"packet.lsrk",vectors]
    inputs=dict(compiler=run(laser,"--version").strip(),closure=hashlib.sha256(code.encode()).hexdigest(),
                files={f.name:hashfile(f) for f in scripts})
    path=result/"packet-sweep.json"
    saved=json.loads(path.read_bytes()) if path.exists() else {}
    if saved.get("inputs")!=inputs:
        assert mode=="mutate","run geometry/check.sh mutate for changed query delivery"
        work=base/"input/retained"
        work.mkdir(exist_ok=True,parents=True)
        shutil.copyfile(source/"packet.lsrk",work/"packet.lsrk")
        driver='P3_BUILD="$PWD" python3 -B "$PACKET_DRIVER" '
        cmd=["kmutate","retained/packet.lsrk","--root",".","--jobs","2","--max","10",
             "--fast",driver+"fast","--run",driver+"full","--out",str(base/"packet.tsv")]
        proc=subprocess.run(cmd,cwd=work.parent,env=dict(os.environ,PACKET_ROOT=str(root),
            PACKET_DRIVER=str(Path(__file__).resolve())),text=True,capture_output=True)
        text=(proc.stdout+proc.stderr).replace(str(base),"$PACKET")
        print(text,flush=True)
        assert proc.returncode in (0,1)
        rows=list(csv.DictReader((base/"packet.tsv").read_text().splitlines(),delimiter="\t"))
        saved=dict(inputs=inputs,rows=rows,command=cmd[:-2],report=text)
        path.write_text(json.dumps(saved,indent=2)+"\n")
    assert len(saved["rows"])==10
    with (group/"mutation-survivors.tsv").open() as f:
        exempt={(r["file"],r["line"],r["was"],r["became"]) for r in csv.DictReader(f,delimiter="\t") if r["reason"]}
    refused=0
    for row in saved["rows"]:
        assert row["file"]=="retained/packet.lsrk"
        if row["result"]=="refused": refused+=1
        else: assert row["result"]=="SURVIVED" and ("geometry/"+row["file"],row["line"],row["was"],row["became"]) in exempt,row
    print("Query delivery sweep",refused,"refused",flush=True)
    return hashfile(path)

def main(mode):
    if mode in ("fast","full"):
        code=program(copy/"retained")
        if mode=="fast": wasm(code,False)
        else: arms(code)
        return
    code=program(source)
    digest=sweep(code,mode)
    if mode=="mutate": return
    evidence.update(wasm_vectors=wasm(code,True),three_arm_tests=arms(code),sweep_sha256=digest)
    print("Delivery",evidence["wasm_vectors"],"Wasm",evidence["three_arm_tests"],"three-arm",flush=True)
    (result/"packet.json").write_text(json.dumps(evidence,indent=2)+"\n")

if __name__=="__main__": main(sys.argv[1])
